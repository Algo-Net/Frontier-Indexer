use anyhow::Context;
use async_trait::async_trait;
use diesel::prelude::*;
use diesel::query_dsl::methods::FilterDsl;
use diesel::upsert::excluded;
use diesel_async::{AsyncConnection, RunQueryDsl};
use move_core_types::account_address::AccountAddress;
use serde::Serialize;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::str::FromStr;
use std::sync::Arc;

use sui_indexer_alt_framework::pipeline::Processor;
use sui_indexer_alt_framework::pipeline::sequential::Handler;
use sui_indexer_alt_framework::postgres::{Connection, Db};
use sui_indexer_alt_framework::types::full_checkpoint_content::Checkpoint;
use sui_pg_db::FieldCount;
use sui_types::TypeTag;
use sui_types::effects::{IDOperation, TransactionEffectsAPI};
use sui_types::object::{Object, Owner};
use sui_types::storage::ObjectKey;

use crate::AppContext;
use crate::handlers::Emitter;
use crate::handlers::world::is_newer;
use crate::models::system::StoredTableRecord;
use crate::models::world::{MoveManifest, StoredManifest, StoredManifestCharacter};
use crate::transports::Transport;

pub struct ManifestHandler {
    ctx: AppContext,
    emitter: Arc<Emitter<ManifestAction>>,
}

impl ManifestHandler {
    pub fn new(ctx: &AppContext, transports: Vec<Arc<dyn Transport<ManifestAction>>>) -> Self {
        let emitter = Emitter::new(transports);

        Self {
            ctx: ctx.clone(),
            emitter: Arc::new(emitter),
        }
    }

    fn is_manifest(&self, obj: &Object) -> bool {
        self.ctx.is_world_object(obj, "manifest", "Manifest")
    }

    fn match_characters_entry(
        &self,
        obj: &Object,
        table_updates: &HashMap<String, Arc<StoredTableRecord>>,
    ) -> Option<Arc<StoredTableRecord>> {
        let move_type = obj.type_()?;
        if !move_type.is_dynamic_field() || move_type.type_params().len() != 2 {
            return None;
        }
        if !self.ctx.is_sui_struct(move_type.type_params()[0].as_ref(), "object", "ID") {
            return None;
        }
        if !matches!(move_type.type_params()[1].as_ref(), TypeTag::Bool) {
            return None;
        }
        let Owner::ObjectOwner(owner_addr) = obj.owner else {
            return None;
        };
        let owner_id = owner_addr.to_string();

        let table = table_updates
            .get(&owner_id)
            .cloned()
            .or_else(|| self.ctx.tables.get_record(&owner_id))?;

        let package_id = AccountAddress::from_str(&table.package_id).ok()?;
        if table.module_name == "manifest"
            && table.struct_name == "Manifest"
            && table.field_name == "characters"
            && self.ctx.world_packages.contains(&package_id)
        {
            Some(table)
        } else {
            None
        }
    }
}

#[derive(Serialize, Clone, FieldCount)]
pub enum ManifestAction {
    Register(StoredTableRecord),
    UpsertManifest {
        data: StoredManifest,
        object_version: u64,
    },
    DeleteManifest {
        id: String,
        checkpoint_updated: i64,
        object_version: u64,
    },
    UpsertCharacter {
        data: StoredManifestCharacter,
        object_version: u64,
    },
    DeleteCharacter {
        id: String,
        checkpoint_updated: i64,
        object_version: u64,
    },
}

impl ManifestAction {
    fn key(&self) -> String {
        match self {
            Self::Register(table) => format!("reg:{}", table.table_id),
            Self::UpsertManifest { data, .. } => format!("man:{}", data.id),
            Self::DeleteManifest { id, .. } => format!("man:{}", id),
            Self::UpsertCharacter { data, .. } => format!("chr:{}", data.entry_object_id),
            Self::DeleteCharacter { id, .. } => format!("chr:{}", id),
        }
    }

    fn version_tuple(&self) -> (i64, u64) {
        match self {
            Self::Register(table) => (table.checkpoint_updated, 0),
            Self::UpsertManifest {
                data,
                object_version,
            } => (data.checkpoint_updated, *object_version),
            Self::DeleteManifest {
                checkpoint_updated,
                object_version,
                ..
            } => (*checkpoint_updated, *object_version),
            Self::UpsertCharacter {
                data,
                object_version,
            } => (data.checkpoint_updated, *object_version),
            Self::DeleteCharacter {
                checkpoint_updated,
                object_version,
                ..
            } => (*checkpoint_updated, *object_version),
        }
    }
}

#[async_trait]
impl Processor for ManifestHandler {
    const NAME: &'static str = "manifests";
    type Value = ManifestAction;

    async fn process(&self, checkpoint: &Arc<Checkpoint>) -> anyhow::Result<Vec<Self::Value>> {
        let mut results = vec![];
        let checkpoint_updated = checkpoint.summary.sequence_number as i64;
        let mut table_updates: HashMap<String, Arc<StoredTableRecord>> = HashMap::new();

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

                        if self.is_manifest(obj) {
                            let move_obj = obj
                                .data
                                .try_as_move()
                                .context("Object is not a Move object")?;
                            let manifest: MoveManifest = bcs::from_bytes(move_obj.contents())
                                .context("Failed to deserialize Manifest object")?;
                            let tag = move_obj
                                .type_()
                                .other()
                                .context("Failed to get StructTag for Manifest")?;

                            let table_id = manifest.characters.id.to_canonical_string(true);
                            let table_record = StoredTableRecord {
                                table_id: table_id.clone(),
                                parent_id: manifest.id.to_hex(),
                                package_id: tag.address.to_canonical_string(true),
                                module_name: tag.module.to_string(),
                                struct_name: tag.name.to_string(),
                                field_name: "characters".to_string(),
                                key_type: "0x2::object::ID".to_string(),
                                value_type: TypeTag::Bool.to_string(),
                                checkpoint_updated,
                            };

                            table_updates.insert(table_id, Arc::new(table_record.clone()));
                            results.push(ManifestAction::Register(table_record));
                            results.push(ManifestAction::UpsertManifest {
                                data: StoredManifest::from_move(&manifest, checkpoint_updated),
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

                        if self.is_manifest(obj) {
                            results.push(ManifestAction::DeleteManifest {
                                id: object_id.to_canonical_string(true),
                                checkpoint_updated,
                                object_version: version.value(),
                            });
                        }
                    }
                }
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

                        if let Some(table) = self.match_characters_entry(obj, &table_updates) {
                            let data = StoredManifestCharacter::from_object(
                                obj,
                                table.table_id.clone(),
                                table.parent_id.clone(),
                                checkpoint_updated,
                            )?;
                            results.push(ManifestAction::UpsertCharacter {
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

                        if self.match_characters_entry(obj, &table_updates).is_some() {
                            results.push(ManifestAction::DeleteCharacter {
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
impl Handler for ManifestHandler {
    type Store = Db;
    type Batch = HashMap<String, Self::Value>;

    fn batch(&self, batch: &mut Self::Batch, values: std::vec::IntoIter<Self::Value>) {
        for value in values {
            match batch.entry(value.key()) {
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
        use crate::schema::manifest_characters;
        use crate::schema::manifests;

        let mut to_register: Vec<&StoredTableRecord> = vec![];
        let mut to_upsert_manifests: Vec<&StoredManifest> = vec![];
        let mut to_delete_manifests: Vec<String> = vec![];
        let mut to_upsert_chars: Vec<&StoredManifestCharacter> = vec![];
        let mut to_delete_chars: Vec<String> = vec![];

        for action in batch.values() {
            match action {
                ManifestAction::Register(table) => to_register.push(table),
                ManifestAction::UpsertManifest { data, .. } => to_upsert_manifests.push(data),
                ManifestAction::DeleteManifest { id, .. } => to_delete_manifests.push(id.clone()),
                ManifestAction::UpsertCharacter { data, .. } => to_upsert_chars.push(data),
                ManifestAction::DeleteCharacter { id, .. } => to_delete_chars.push(id.clone()),
            }
        }

        conn.transaction::<_, anyhow::Error, _>(async |conn| {
            for table in &to_register {
                self.ctx.tables.upsert_table_in_tx(conn, table).await?;
            }

            if !to_upsert_manifests.is_empty() {
                diesel::insert_into(manifests::table)
                    .values(to_upsert_manifests)
                    .on_conflict(manifests::id)
                    .do_update()
                    .set((
                        manifests::version.eq(excluded(manifests::version)),
                        manifests::cap_id.eq(excluded(manifests::cap_id)),
                        manifests::name.eq(excluded(manifests::name)),
                        manifests::characters_table_id.eq(excluded(manifests::characters_table_id)),
                        manifests::roster_version.eq(excluded(manifests::roster_version)),
                        manifests::checkpoint_updated.eq(excluded(manifests::checkpoint_updated)),
                    ))
                    .filter(
                        manifests::checkpoint_updated.le(excluded(manifests::checkpoint_updated)),
                    )
                    .execute(conn)
                    .await?;
            }

            if !to_upsert_chars.is_empty() {
                diesel::insert_into(manifest_characters::table)
                    .values(to_upsert_chars)
                    .on_conflict((
                        manifest_characters::table_id,
                        manifest_characters::character_id,
                    ))
                    .do_update()
                    .set((
                        manifest_characters::manifest_id
                            .eq(excluded(manifest_characters::manifest_id)),
                        manifest_characters::entry_object_id
                            .eq(excluded(manifest_characters::entry_object_id)),
                        manifest_characters::checkpoint_updated
                            .eq(excluded(manifest_characters::checkpoint_updated)),
                    ))
                    .filter(
                        manifest_characters::checkpoint_updated
                            .le(excluded(manifest_characters::checkpoint_updated)),
                    )
                    .execute(conn)
                    .await?;
            }

            if !to_delete_chars.is_empty() {
                diesel::delete(manifest_characters::table)
                    .filter(manifest_characters::entry_object_id.eq_any(&to_delete_chars))
                    .execute(conn)
                    .await?;
            }

            if !to_delete_manifests.is_empty() {
                diesel::delete(manifest_characters::table)
                    .filter(manifest_characters::manifest_id.eq_any(&to_delete_manifests))
                    .execute(conn)
                    .await?;

                diesel::delete(manifests::table)
                    .filter(manifests::id.eq_any(&to_delete_manifests))
                    .execute(conn)
                    .await?;
            }

            Ok(())
        })
        .await?;

        for table in to_register {
            self.ctx.tables.cache_table(table);
        }

        Ok(batch.len())
    }

    async fn post_commit(&self, batch: &Self::Batch) {
        self.emitter.dispatch(Self::NAME, batch);
    }
}
