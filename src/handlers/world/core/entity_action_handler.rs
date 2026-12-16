use async_trait::async_trait;
use diesel::prelude::*;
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
use crate::models::world::StoredEntityActionMap;
use crate::transports::Transport;

pub struct EntityActionHandler {
    ctx: AppContext,
    emitter: Arc<Emitter<EntityActionMapAction>>,
}

impl EntityActionHandler {
    pub fn new(
        ctx: &AppContext,
        transports: Vec<Arc<dyn Transport<EntityActionMapAction>>>,
    ) -> Self {
        let emitter = Emitter::new(transports);

        Self {
            ctx: ctx.clone(),
            emitter: Arc::new(emitter),
        }
    }

    fn action_scope(&self, obj: &Object) -> Option<&'static str> {
        if self.ctx.is_world_entity_df_key(obj, "OwnerActionsKey") {
            Some("OWNER")
        } else if self.ctx.is_world_entity_df_key(obj, "AdminActionsKey") {
            Some("ADMIN")
        } else {
            None
        }
    }
}

#[derive(Serialize, Clone, FieldCount)]
pub enum EntityActionMapAction {
    Upsert {
        data: StoredEntityActionMap,
        object_version: u64,
    },
    Delete {
        id: String,
        checkpoint_updated: i64,
        object_version: u64,
    },
}

impl EntityActionMapAction {
    fn key(&self) -> &str {
        match self {
            Self::Upsert { data, .. } => &data.df_object_id,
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
impl Processor for EntityActionHandler {
    const NAME: &'static str = "entity_actions";
    type Value = EntityActionMapAction;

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

                        if let Some(scope) = self.action_scope(obj) {
                            let data =
                                StoredEntityActionMap::from_object(obj, scope, checkpoint_updated)?;
                            results.push(EntityActionMapAction::Upsert {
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

                        if self.action_scope(obj).is_some() {
                            results.push(EntityActionMapAction::Delete {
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
impl Handler for EntityActionHandler {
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
        use crate::schema::entity_action_requirements;
        use crate::schema::entity_actions;

        let mut to_upsert: Vec<&StoredEntityActionMap> = vec![];
        let mut to_delete: Vec<String> = vec![];

        for action in batch.values() {
            match action {
                EntityActionMapAction::Upsert { data, .. } => to_upsert.push(data),
                EntityActionMapAction::Delete { id, .. } => to_delete.push(id.clone()),
            }
        }

        conn.transaction::<_, anyhow::Error, _>(async |conn| {
            for map in &to_upsert {
                diesel::delete(entity_action_requirements::table)
                    .filter(entity_action_requirements::entity_id.eq(&map.entity_id))
                    .filter(entity_action_requirements::scope.eq(&map.scope))
                    .filter(
                        entity_action_requirements::checkpoint_updated.le(map.checkpoint_updated),
                    )
                    .execute(conn)
                    .await?;

                diesel::delete(entity_actions::table)
                    .filter(entity_actions::entity_id.eq(&map.entity_id))
                    .filter(entity_actions::scope.eq(&map.scope))
                    .filter(entity_actions::checkpoint_updated.le(map.checkpoint_updated))
                    .execute(conn)
                    .await?;

                if !map.actions.is_empty() {
                    diesel::insert_into(entity_actions::table)
                        .values(&map.actions)
                        .on_conflict((
                            entity_actions::entity_id,
                            entity_actions::scope,
                            entity_actions::name,
                        ))
                        .do_nothing()
                        .execute(conn)
                        .await?;
                }

                if !map.requirements.is_empty() {
                    diesel::insert_into(entity_action_requirements::table)
                        .values(&map.requirements)
                        .on_conflict((
                            entity_action_requirements::entity_id,
                            entity_action_requirements::scope,
                            entity_action_requirements::action_name,
                            entity_action_requirements::requirement_index,
                        ))
                        .do_nothing()
                        .execute(conn)
                        .await?;
                }
            }

            if !to_delete.is_empty() {
                let df_entities: Vec<(String, String)> = entity_actions::table
                    .select((entity_actions::entity_id, entity_actions::scope))
                    .filter(entity_actions::df_object_id.eq_any(&to_delete))
                    .load(conn)
                    .await?;

                for (ent_id, sc) in df_entities {
                    diesel::delete(entity_action_requirements::table)
                        .filter(entity_action_requirements::entity_id.eq(&ent_id))
                        .filter(entity_action_requirements::scope.eq(&sc))
                        .execute(conn)
                        .await?;
                }

                diesel::delete(entity_actions::table)
                    .filter(entity_actions::df_object_id.eq_any(&to_delete))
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
