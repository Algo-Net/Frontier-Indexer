use std::time::Duration;

use anyhow::Context;
use serde_json::json;

use sui_graphql::Bcs;
use sui_graphql::Client;
use sui_graphql_macros::Response;
use sui_pg_db::Db;
use sui_sdk_types::Address;

use crate::handlers::system::upsert_address_aliases;
use crate::models::system::AddressAliases;
use crate::models::system::MoveAddressAliases;

const MAX_PAGE_RETRIES: u32 = 3;
const INITIAL_RETRY_DELAY_MS: u64 = 1_000;

#[derive(Response)]
#[response(root_type = "Owner")]
enum OwnerData {
    ConsensusAddressOwner(ConsensusOwner),
}

#[derive(Response)]
#[response(root_type = "ConsensusAddressOwner")]
struct ConsensusOwner {
    #[field(path = "address.address")]
    address: String,
}

#[derive(Response)]
struct AliasPage {
    #[field(path = "objects.pageInfo.hasNextPage")]
    has_next_page: bool,

    #[field(path = "objects.pageInfo.endCursor?")]
    end_cursor: Option<String>,

    #[field(path = "objects.nodes[].address")]
    object_ids: Vec<String>,

    #[field(path = "objects.nodes[].owner?")]
    owners: Vec<Option<OwnerData>>,

    #[field(path = "objects.nodes[].asMoveObject?.contents?.bcs?")]
    aliases: Vec<Option<Bcs<MoveAddressAliases>>>,

    #[field(path = "objects.nodes[].previousTransaction?.effects?.checkpoint?.sequenceNumber?")]
    checkpoints: Vec<Option<u64>>,
}

impl AliasPage {
    fn to_models(&self) -> Vec<AddressAliases> {
        let mut result = Vec::with_capacity(self.object_ids.len());

        for (i, object_id) in self.object_ids.iter().enumerate() {
            let (Some(Some(OwnerData::ConsensusAddressOwner(owner))), Some(Some(Bcs(aliases))), Some(Some(cp))) = (
                self.owners.get(i),
                self.aliases.get(i),
                self.checkpoints.get(i),
            ) else {
                tracing::warn!(
                    object_id = %object_id,
                    "Skipping address alias entry with missing owner, aliases, or checkpoint"
                );
                continue;
            };

            let Ok(owner_addr) = owner.address.parse::<Address>() else {
                tracing::warn!(
                    object_id = %object_id,
                    owner = %owner.address,
                    "Skipping address alias entry with invalid owner address"
                );
                continue;
            };

            result.push(AddressAliases::from_parts(&owner_addr, aliases, *cp as i64));
        }

        result
    }
}

pub async fn upload_address_aliases(store: Db, graphql_url: &str) -> anyhow::Result<usize> {
    let client = Client::new(graphql_url).context("Could not initialize graphql client")?;

    let query = "query GetAddressAliases($type:String, $token:String) {
      objects(filter: {type: $type}, after: $token) {
        pageInfo { hasNextPage, endCursor }
        nodes {
          address
          previousTransaction {
            effects { checkpoint { sequenceNumber }}
          }
          owner {
            __typename
            ... on ConsensusAddressOwner {
              address { address }
            }
          }
          asMoveObject {
            contents { bcs }
          }
        }
      }
    }";

    let obj_type = "0x2::address_alias::AddressAliases";
    let mut token: Option<String> = None;
    let mut total_applied = 0usize;

    loop {
        let response = fetch_page_with_retry(&client, query, obj_type, token.as_deref()).await?;

        for err in response.errors() {
            tracing::warn!(error = %err.message(), "GraphQL error while fetching address aliases");
        }

        let Some(page) = response.data() else {
            break;
        };

        let models = page.to_models();
        if !models.is_empty() {
            let mut conn = store
                .connect()
                .await
                .context("Failed to acquire DB connection for address alias backfill")?;
            total_applied += upsert_address_aliases(&models, &mut conn).await?;
        }

        if !page.has_next_page {
            break;
        }

        let Some(next_cursor) = page.end_cursor.clone() else {
            tracing::warn!("GraphQL address alias pagination reported hasNextPage without endCursor");
            break;
        };

        token = Some(next_cursor);
    }

    Ok(total_applied)
}

async fn fetch_page_with_retry(
    client: &Client,
    query: &str,
    obj_type: &str,
    token: Option<&str>,
) -> anyhow::Result<sui_graphql::Response<AliasPage>> {
    let mut attempt = 0u32;

    loop {
        attempt += 1;
        match client
            .query::<AliasPage>(query, json!({ "type": obj_type, "token": token }))
            .await
        {
            Ok(response) => return Ok(response),
            Err(err) if attempt < MAX_PAGE_RETRIES => {
                let delay = Duration::from_millis(INITIAL_RETRY_DELAY_MS * u64::from(attempt));
                tracing::warn!(
                    attempt,
                    delay_ms = delay.as_millis() as u64,
                    error = ?err,
                    "GraphQL address alias page fetch failed, retrying"
                );
                tokio::time::sleep(delay).await;
            }
            Err(err) => {
                return Err(err).context("Failed to fetch address aliases page from GraphQL");
            }
        }
    }
}
