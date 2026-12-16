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
use crate::models::world::StoredEntityPolicy;
use crate::transports::Transport;

pub struct EntityPolicyHandler {
    ctx: AppContext,
    emitter: Arc<Emitter<EntityPolicyAction>>,
}

impl EntityPolicyHandler {
    pub fn new(ctx: &AppContext, transports: Vec<Arc<dyn Transport<EntityPolicyAction>>>) -> Self {
        let emitter = Emitter::new(transports);

        Self {
            ctx: ctx.clone(),
            emitter: Arc::new(emitter),
        }
    }

    fn is_policy(&self, obj: &Object) -> bool {
        self.ctx
            .is_world_dynamic_field(obj, "entity", "PolicyKey", "policy", "Policy")
    }
}

#[derive(Serialize, Clone, FieldCount)]
pub enum EntityPolicyAction {
    Upsert {
        data: StoredEntityPolicy,
        object_version: u64,
    },
    Delete {
        id: String,
        checkpoint_updated: i64,
        object_version: u64,
    },
}

impl EntityPolicyAction {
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
impl Processor for EntityPolicyHandler {
    const NAME: &'static str = "entity_policies";
    type Value = EntityPolicyAction;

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

                        if self.is_policy(obj) {
                            let data = StoredEntityPolicy::from_object(obj, checkpoint_updated)?;
                            results.push(EntityPolicyAction::Upsert {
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

                        if self.is_policy(obj) {
                            results.push(EntityPolicyAction::Delete {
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
impl Handler for EntityPolicyHandler {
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
        use crate::schema::entity_policies;
        use crate::schema::entity_policy_rules;

        let mut to_upsert: Vec<&StoredEntityPolicy> = vec![];
        let mut to_delete: Vec<String> = vec![];

        for action in batch.values() {
            match action {
                EntityPolicyAction::Upsert { data, .. } => to_upsert.push(data),
                EntityPolicyAction::Delete { id, .. } => to_delete.push(id.clone()),
            }
        }

        conn.transaction::<_, anyhow::Error, _>(async |conn| {
            if !to_upsert.is_empty() {
                diesel::insert_into(entity_policies::table)
                    .values(to_upsert.clone())
                    .on_conflict(entity_policies::id)
                    .do_update()
                    .set((
                        entity_policies::entity_id.eq(excluded(entity_policies::entity_id)),
                        entity_policies::version.eq(excluded(entity_policies::version)),
                        entity_policies::open.eq(excluded(entity_policies::open)),
                        entity_policies::status.eq(excluded(entity_policies::status)),
                        entity_policies::manifest_id.eq(excluded(entity_policies::manifest_id)),
                        entity_policies::checkpoint_updated
                            .eq(excluded(entity_policies::checkpoint_updated)),
                    ))
                    .filter(
                        entity_policies::checkpoint_updated
                            .le(excluded(entity_policies::checkpoint_updated)),
                    )
                    .execute(conn)
                    .await?;

                for policy in &to_upsert {
                    diesel::delete(entity_policy_rules::table)
                        .filter(entity_policy_rules::policy_id.eq(&policy.id))
                        .filter(
                            entity_policy_rules::checkpoint_updated.le(policy.checkpoint_updated),
                        )
                        .execute(conn)
                        .await?;

                    if !policy.rules.is_empty() {
                        diesel::insert_into(entity_policy_rules::table)
                            .values(&policy.rules)
                            .on_conflict((
                                entity_policy_rules::policy_id,
                                entity_policy_rules::permission,
                                entity_policy_rules::action,
                                entity_policy_rules::requirement_index,
                            ))
                            .do_nothing()
                            .execute(conn)
                            .await?;
                    }
                }
            }

            if !to_delete.is_empty() {
                diesel::delete(entity_policy_rules::table)
                    .filter(entity_policy_rules::policy_id.eq_any(&to_delete))
                    .execute(conn)
                    .await?;

                diesel::delete(entity_policies::table)
                    .filter(entity_policies::id.eq_any(&to_delete))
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
