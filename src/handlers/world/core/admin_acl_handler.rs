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
use crate::models::world::{MoveAdminACL, StoredAdminAclEntry};
use crate::transports::Transport;

pub struct AdminAclHandler {
    ctx: AppContext,
    emitter: Arc<Emitter<AdminAclAction>>,
}

impl AdminAclHandler {
    pub fn new(ctx: &AppContext, transports: Vec<Arc<dyn Transport<AdminAclAction>>>) -> Self {
        let emitter = Emitter::new(transports);

        Self {
            ctx: ctx.clone(),
            emitter: Arc::new(emitter),
        }
    }

    fn is_admin_acl(&self, obj: &Object) -> bool {
        self.ctx.is_world_object(obj, "admin_service", "AdminACL")
    }

    fn match_acl_entry(
        &self,
        obj: &Object,
        table_updates: &HashMap<String, Arc<StoredTableRecord>>,
    ) -> Option<Arc<StoredTableRecord>> {
        let move_type = obj.type_()?;
        if !move_type.is_dynamic_field() || move_type.type_params().len() != 2 {
            return None;
        }
        if !matches!(move_type.type_params()[0].as_ref(), TypeTag::Address) {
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
        if table.module_name == "admin_service"
            && table.struct_name == "AdminACL"
            && (table.field_name == "admins" || table.field_name == "sponsors")
            && self.ctx.world_packages.contains(&package_id)
        {
            Some(table)
        } else {
            None
        }
    }
}

#[derive(Serialize, Clone, FieldCount)]
pub enum AdminAclAction {
    Register(StoredTableRecord),
    Upsert {
        data: StoredAdminAclEntry,
        object_version: u64,
    },
    Delete {
        id: String,
        checkpoint_updated: i64,
        object_version: u64,
    },
}

impl AdminAclAction {
    fn key(&self) -> String {
        match self {
            Self::Register(table) => format!("reg:{}", table.table_id),
            Self::Upsert { data, .. } => format!("acl:{}", data.entry_object_id),
            Self::Delete { id, .. } => format!("acl:{}", id),
        }
    }

    fn version_tuple(&self) -> (i64, u64) {
        match self {
            Self::Register(table) => (table.checkpoint_updated, 0),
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
impl Processor for AdminAclHandler {
    const NAME: &'static str = "admin_acl";
    type Value = AdminAclAction;

    async fn process(&self, checkpoint: &Arc<Checkpoint>) -> anyhow::Result<Vec<Self::Value>> {
        let mut results = vec![];
        let checkpoint_updated = checkpoint.summary.sequence_number as i64;
        let mut table_updates: HashMap<String, Arc<StoredTableRecord>> = HashMap::new();

        for tx in &checkpoint.transactions {
            if !self.ctx.is_indexed_tx(tx, &checkpoint.object_set) {
                continue;
            }

            for change in &tx.effects.object_changes() {
                if !matches!(change.id_operation, IDOperation::Created | IDOperation::None) {
                    continue;
                }
                let Some(version) = change.output_version else {
                    continue;
                };
                let Some(obj) = checkpoint.object_set.get(&ObjectKey(change.id, version)) else {
                    continue;
                };

                if self.is_admin_acl(obj) {
                    let move_obj = obj
                        .data
                        .try_as_move()
                        .context("Object is not a Move object")?;
                    let acl: MoveAdminACL = bcs::from_bytes(move_obj.contents())
                        .context("Failed to deserialize AdminACL object")?;
                    let tag = move_obj
                        .type_()
                        .other()
                        .context("Failed to get StructTag for AdminACL")?;

                    for (field_name, table_id) in [
                        ("admins", acl.admins.id.to_canonical_string(true)),
                        ("sponsors", acl.sponsors.id.to_canonical_string(true)),
                    ] {
                        let table_record = StoredTableRecord {
                            table_id: table_id.clone(),
                            parent_id: acl.id.to_hex(),
                            package_id: tag.address.to_canonical_string(true),
                            module_name: tag.module.to_string(),
                            struct_name: tag.name.to_string(),
                            field_name: field_name.to_string(),
                            key_type: TypeTag::Address.to_string(),
                            value_type: TypeTag::Bool.to_string(),
                            checkpoint_updated,
                        };
                        table_updates.insert(table_id, Arc::new(table_record.clone()));
                        results.push(AdminAclAction::Register(table_record));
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

                        if let Some(table) = self.match_acl_entry(obj, &table_updates) {
                            let role = if table.field_name == "admins" {
                                "ADMIN".to_string()
                            } else {
                                "SPONSOR".to_string()
                            };
                            let data = StoredAdminAclEntry::from_object(
                                obj,
                                table.table_id.clone(),
                                table.parent_id.clone(),
                                role,
                                checkpoint_updated,
                            )?;
                            results.push(AdminAclAction::Upsert {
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

                        if self.match_acl_entry(obj, &table_updates).is_some() {
                            results.push(AdminAclAction::Delete {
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
impl Handler for AdminAclHandler {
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
        use crate::schema::admin_acl_entries::dsl::*;

        let mut to_register: Vec<&StoredTableRecord> = vec![];
        let mut to_upsert: Vec<&StoredAdminAclEntry> = vec![];
        let mut to_delete: Vec<String> = vec![];

        for action in batch.values() {
            match action {
                AdminAclAction::Register(table) => to_register.push(table),
                AdminAclAction::Upsert { data, .. } => to_upsert.push(data),
                AdminAclAction::Delete { id, .. } => to_delete.push(id.clone()),
            }
        }

        conn.transaction::<_, anyhow::Error, _>(async |conn| {
            for table in &to_register {
                self.ctx.tables.upsert_table_in_tx(conn, table).await?;
            }

            if !to_upsert.is_empty() {
                diesel::insert_into(admin_acl_entries)
                    .values(to_upsert)
                    .on_conflict((table_id, address))
                    .do_update()
                    .set((
                        acl_id.eq(excluded(acl_id)),
                        role.eq(excluded(role)),
                        entry_object_id.eq(excluded(entry_object_id)),
                        checkpoint_updated.eq(excluded(checkpoint_updated)),
                    ))
                    .filter(checkpoint_updated.le(excluded(checkpoint_updated)))
                    .execute(conn)
                    .await?;
            }

            if !to_delete.is_empty() {
                diesel::delete(admin_acl_entries)
                    .filter(entry_object_id.eq_any(&to_delete))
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
