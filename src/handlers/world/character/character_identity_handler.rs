use async_trait::async_trait;
use diesel::prelude::*;
use diesel::query_dsl::methods::FilterDsl;
use diesel::upsert::excluded;
use diesel_async::{AsyncConnection, RunQueryDsl};
use serde::Serialize;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::Arc;

use sui_indexer_alt_framework::pipeline::Processor;
use sui_indexer_alt_framework::pipeline::sequential::Handler;
use sui_indexer_alt_framework::postgres::{Connection, Db};
use sui_indexer_alt_framework::types::full_checkpoint_content::Checkpoint;
use sui_pg_db::FieldCount;
use sui_types::effects::{IDOperation, TransactionEffectsAPI};
use sui_types::object::Object;
use sui_types::storage::ObjectKey;

use crate::AppContext;
use crate::handlers::Emitter;
use crate::handlers::world::is_newer;
use crate::models::world::StoredCharacterIdentity;
use crate::transports::Transport;

pub struct CharacterIdentityHandler {
    ctx: AppContext,
    emitter: Arc<Emitter<CharacterIdentityAction>>,
}

impl CharacterIdentityHandler {
    pub fn new(
        ctx: &AppContext,
        transports: Vec<Arc<dyn Transport<CharacterIdentityAction>>>,
    ) -> Self {
        let emitter = Emitter::new(transports);

        Self {
            ctx: ctx.clone(),
            emitter: Arc::new(emitter),
        }
    }

    fn is_identity(&self, obj: &Object) -> bool {
        self.ctx.is_world_component(obj, "identity", "Identity")
    }
}

#[derive(Serialize, Clone, FieldCount)]
pub enum CharacterIdentityAction {
    Upsert {
        data: StoredCharacterIdentity,
        object_version: u64,
    },
    Delete {
        id: String,
        checkpoint_updated: i64,
        object_version: u64,
    },
}

impl CharacterIdentityAction {
    fn key(&self) -> &str {
        match self {
            Self::Upsert { data, .. } => &data.id,
            Self::Delete { id, .. } => id,
        }
    }

    fn version_tuple(&self) -> (i64, u64) {
        match self {
            Self::Upsert {
                data,
                object_version,
            } => (data.checkpoint_updated, *object_version),
            Self::Delete {
                checkpoint_updated,
                object_version,
                ..
            } => (*checkpoint_updated, *object_version),
        }
    }
}

#[async_trait]
impl Processor for CharacterIdentityHandler {
    const NAME: &'static str = "character_identities";
    type Value = CharacterIdentityAction;

    async fn process(&self, checkpoint: &Arc<Checkpoint>) -> anyhow::Result<Vec<Self::Value>> {
        let mut results = vec![];
        let checkpoint_updated = checkpoint.summary.sequence_number as i64;

        for tx in &checkpoint.transactions {
            if !self.ctx.is_indexed_tx(tx, &checkpoint.object_set) {
                continue;
            }

            for change in &tx.effects.object_changes() {
                let object_id = change.id;

                match change.id_operation {
                    IDOperation::Created | IDOperation::None => {
                        let Some(version) = change.output_version else {
                            continue;
                        };
                        let Some(obj) = checkpoint.object_set.get(&ObjectKey(object_id, version))
                        else {
                            continue;
                        };

                        if self.is_identity(obj) {
                            let data =
                                StoredCharacterIdentity::from_object(obj, checkpoint_updated)?;
                            results.push(CharacterIdentityAction::Upsert {
                                data,
                                object_version: version.value(),
                            });
                        }
                    }
                    IDOperation::Deleted => {
                        let Some(version) = change.input_version else {
                            continue;
                        };
                        let Some(obj) = checkpoint.object_set.get(&ObjectKey(object_id, version))
                        else {
                            continue;
                        };

                        if self.is_identity(obj) {
                            results.push(CharacterIdentityAction::Delete {
                                id: object_id.to_canonical_string(true),
                                checkpoint_updated,
                                object_version: version.value(),
                            });
                        }
                    }
                }
            }
        }

        Ok(results)
    }
}

#[async_trait]
impl Handler for CharacterIdentityHandler {
    type Store = Db;
    type Batch = HashMap<String, Self::Value>;

    fn batch(&self, batch: &mut Self::Batch, values: std::vec::IntoIter<Self::Value>) {
        for value in values {
            match batch.entry(value.key().to_string()) {
                Entry::Occupied(mut entry) => {
                    if is_newer(value.version_tuple(), entry.get().version_tuple()) {
                        entry.insert(value);
                    }
                }
                Entry::Vacant(entry) => {
                    entry.insert(value);
                }
            }
        }
    }

    async fn commit<'a>(
        &self,
        batch: &Self::Batch,
        conn: &mut Connection<'a>,
    ) -> anyhow::Result<usize> {
        use crate::schema::character_identities::dsl::*;

        let mut to_upsert: Vec<&StoredCharacterIdentity> = vec![];
        let mut to_delete: Vec<String> = vec![];

        for action in batch.values() {
            match action {
                CharacterIdentityAction::Upsert { data, .. } => to_upsert.push(data),
                CharacterIdentityAction::Delete { id: id_str, .. } => {
                    to_delete.push(id_str.clone())
                }
            }
        }

        conn.transaction::<_, anyhow::Error, _>(async |conn| {
            if !to_upsert.is_empty() {
                diesel::insert_into(character_identities)
                    .values(to_upsert)
                    .on_conflict(id)
                    .do_update()
                    .set((
                        entity_id.eq(excluded(entity_id)),
                        component_id.eq(excluded(component_id)),
                        version.eq(excluded(version)),
                        name.eq(excluded(name)),
                        tribe_id.eq(excluded(tribe_id)),
                        owner_address.eq(excluded(owner_address)),
                        checkpoint_updated.eq(excluded(checkpoint_updated)),
                    ))
                    .filter(checkpoint_updated.le(excluded(checkpoint_updated)))
                    .execute(conn)
                    .await?;
            }

            if !to_delete.is_empty() {
                diesel::delete(character_identities)
                    .filter(id.eq_any(&to_delete))
                    .execute(conn)
                    .await?;
            }

            Ok(())
        })
        .await?;

        Ok(batch.len())
    }

    async fn post_commit(&self, batch: &Self::Batch) {
        self.emitter.dispatch(Self::NAME, batch);
    }
}
