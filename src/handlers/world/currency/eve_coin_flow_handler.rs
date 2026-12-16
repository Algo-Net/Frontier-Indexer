use anyhow::Context;
use async_trait::async_trait;
use bigdecimal::BigDecimal;
use chrono::DateTime;
use diesel_async::RunQueryDsl;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use sui_indexer_alt_framework::pipeline::Processor;
use sui_indexer_alt_framework::pipeline::sequential::Handler;
use sui_indexer_alt_framework::postgres::{Connection, Db};
use sui_indexer_alt_framework::types::full_checkpoint_content::Checkpoint;
use sui_types::effects::TransactionEffectsAPI;
use sui_types::storage::ObjectKey;
use sui_types::transaction::TransactionDataAPI;

use crate::AppContext;
use crate::handlers::Emitter;
use crate::models::world::core::shared::owner_address_and_kind;
use crate::models::world::{StoredEveCoin, StoredEveCoinFlow};
use crate::transports::Transport;

pub struct EveCoinFlowHandler {
    ctx: AppContext,
    emitter: Arc<Emitter<StoredEveCoinFlow>>,
}

impl EveCoinFlowHandler {
    pub fn new(ctx: &AppContext, transports: Vec<Arc<dyn Transport<StoredEveCoinFlow>>>) -> Self {
        let emitter = Emitter::new(transports);

        Self {
            ctx: ctx.clone(),
            emitter: Arc::new(emitter),
        }
    }
}

#[async_trait]
impl Processor for EveCoinFlowHandler {
    const NAME: &'static str = "eve_coin_flows";
    type Value = StoredEveCoinFlow;

    async fn process(&self, checkpoint: &Arc<Checkpoint>) -> anyhow::Result<Vec<Self::Value>> {
        let mut results = vec![];
        let checkpoint_seq = checkpoint.summary.sequence_number as i64;
        let occurred_at = DateTime::from_timestamp_millis(checkpoint.summary.timestamp_ms as i64)
            .context("Failed to convert checkpoint timestamp to DateTime")?;

        for tx in &checkpoint.transactions {
            if !self.ctx.is_indexed_tx(tx, &checkpoint.object_set) {
                continue;
            }

            let mut input_by_owner: BTreeMap<(String, String), u128> = BTreeMap::new();
            let mut output_by_owner: BTreeMap<(String, String), u128> = BTreeMap::new();

            for change in &tx.effects.object_changes() {
                if let Some(in_ver) = change.input_version {
                    if let Some(obj) = checkpoint.object_set.get(&ObjectKey(change.id, in_ver)) {
                        if self.ctx.is_world_coin(obj, "EVE", "EVE") {
                            let val = StoredEveCoin::balance_u64(obj)? as u128;
                            let key = owner_address_and_kind(&obj.owner);
                            *input_by_owner.entry(key).or_insert(0) += val;
                        }
                    }
                }

                if let Some(out_ver) = change.output_version {
                    if let Some(obj) = checkpoint.object_set.get(&ObjectKey(change.id, out_ver)) {
                        if self.ctx.is_world_coin(obj, "EVE", "EVE") {
                            let val = StoredEveCoin::balance_u64(obj)? as u128;
                            let key = owner_address_and_kind(&obj.owner);
                            *output_by_owner.entry(key).or_insert(0) += val;
                        }
                    }
                }
            }

            if input_by_owner.is_empty() && output_by_owner.is_empty() {
                continue;
            }

            let owners: BTreeSet<(String, String)> = input_by_owner
                .keys()
                .chain(output_by_owner.keys())
                .cloned()
                .collect();

            let tx_digest = tx.effects.transaction_digest().to_string();
            let sender = tx.transaction.sender().to_string();
            let mut flow_index = 0usize;

            for key in owners {
                let input_total = input_by_owner.get(&key).copied().unwrap_or(0);
                let output_total = output_by_owner.get(&key).copied().unwrap_or(0);

                if output_total == input_total {
                    continue;
                }

                let net_delta = (output_total as i128) - (input_total as i128);
                let (owner_address, owner_kind) = key;

                results.push(StoredEveCoinFlow {
                    flow_id: format!("{}:{}", tx_digest, flow_index),
                    occurred_at,
                    tx_digest: tx_digest.clone(),
                    sender: sender.clone(),
                    owner_address,
                    owner_kind,
                    amount_in: BigDecimal::from(output_total),
                    amount_out: BigDecimal::from(input_total),
                    net_delta: BigDecimal::from(net_delta),
                    checkpoint: checkpoint_seq,
                });

                flow_index += 1;
            }
        }

        Ok(results)
    }
}

#[async_trait]
impl Handler for EveCoinFlowHandler {
    type Store = Db;
    type Batch = Vec<Self::Value>;

    fn batch(&self, batch: &mut Self::Batch, values: std::vec::IntoIter<Self::Value>) {
        batch.extend(values);
    }

    async fn commit<'a>(
        &self,
        batch: &Self::Batch,
        conn: &mut Connection<'a>,
    ) -> anyhow::Result<usize> {
        use crate::schema::eve_coin_flows::dsl::*;

        if batch.is_empty() {
            return Ok(0);
        }

        diesel::insert_into(eve_coin_flows)
            .values(batch)
            .on_conflict((flow_id, occurred_at))
            .do_nothing()
            .execute(conn)
            .await?;

        Ok(batch.len())
    }

    async fn post_commit(&self, batch: &Self::Batch) {
        self.emitter.dispatch(Self::NAME, batch);
    }
}
