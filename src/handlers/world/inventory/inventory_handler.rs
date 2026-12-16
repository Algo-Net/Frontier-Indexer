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
use sui_types::dynamic_field::Field;
use sui_types::effects::{IDOperation, TransactionEffectsAPI};
use sui_types::object::{Object, Owner};
use sui_types::storage::ObjectKey;

use crate::AppContext;
use crate::handlers::Emitter;
use crate::handlers::world::is_newer;
use crate::models::system::StoredTableRecord;
use crate::models::world::core::shared::{MoveComponent, MoveComponentKey};
use crate::models::world::{MoveInventory, StoredInventory, StoredInventoryBalance};
use crate::transports::Transport;

pub struct InventoryHandler {
    ctx: AppContext,
    emitter: Arc<Emitter<InventoryAction>>,
}

impl InventoryHandler {
    pub fn new(ctx: &AppContext, transports: Vec<Arc<dyn Transport<InventoryAction>>>) -> Self {
        let emitter = Emitter::new(transports);

        Self {
            ctx: ctx.clone(),
            emitter: Arc::new(emitter),
        }
    }

    fn is_inventory(&self, obj: &Object) -> bool {
        self.ctx.is_world_component(obj, "inventory", "Inventory")
    }

    fn match_balance_entry(
        &self,
        obj: &Object,
        table_updates: &HashMap<String, Arc<StoredTableRecord>>,
    ) -> Option<Arc<StoredTableRecord>> {
        let move_type = obj.type_()?;
        if !move_type.is_dynamic_field() || move_type.type_params().len() != 2 {
            return None;
        }
        if !self
            .ctx
            .is_world_struct(move_type.type_params()[0].as_ref(), "variant", "VariantKey")
        {
            return None;
        }
        let params = move_type.type_params();
        let TypeTag::Struct(node_tag) = params[1].as_ref() else {
            return None;
        };
        if node_tag.module.as_str() != "linked_table"
            || node_tag.name.as_str() != "Node"
            || !self.ctx.sui_packages.contains(&node_tag.address)
            || node_tag.type_params.len() != 2
        {
            return None;
        }
        if !self
            .ctx
            .is_world_struct(&node_tag.type_params[0], "variant", "VariantKey")
            || !self
                .ctx
                .is_world_struct(&node_tag.type_params[1], "item", "Balance")
        {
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
        if table.module_name == "inventory"
            && table.struct_name == "Inventory"
            && table.field_name == "balances"
            && self.ctx.world_packages.contains(&package_id)
        {
            Some(table)
        } else {
            None
        }
    }
}

#[derive(Serialize, Clone, FieldCount)]
pub enum InventoryAction {
    Register(StoredTableRecord),
    UpsertInventory {
        data: StoredInventory,
        object_version: u64,
    },
    DeleteInventory {
        id: String,
        checkpoint_updated: i64,
        object_version: u64,
    },
    UpsertBalance {
        data: StoredInventoryBalance,
        object_version: u64,
    },
    DeleteBalance {
        id: String,
        checkpoint_updated: i64,
        object_version: u64,
    },
}

impl InventoryAction {
    fn key(&self) -> String {
        match self {
            Self::Register(table) => format!("reg:{}", table.table_id),
            Self::UpsertInventory { data, .. } => format!("inv:{}", data.id),
            Self::DeleteInventory { id, .. } => format!("inv:{}", id),
            Self::UpsertBalance { data, .. } => format!("bal:{}", data.entry_object_id),
            Self::DeleteBalance { id, .. } => format!("bal:{}", id),
        }
    }

    fn version_tuple(&self) -> (i64, u64) {
        match self {
            Self::Register(table) => (table.checkpoint_updated, 0),
            Self::UpsertInventory {
                data,
                object_version,
            } => (data.checkpoint_updated, *object_version),
            Self::DeleteInventory {
                checkpoint_updated,
                object_version,
                ..
            } => (*checkpoint_updated, *object_version),
            Self::UpsertBalance {
                data,
                object_version,
            } => (data.checkpoint_updated, *object_version),
            Self::DeleteBalance {
                checkpoint_updated,
                object_version,
                ..
            } => (*checkpoint_updated, *object_version),
        }
    }
}

#[async_trait]
impl Processor for InventoryHandler {
    const NAME: &'static str = "inventories";
    type Value = InventoryAction;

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

                        if self.is_inventory(obj) {
                            let move_obj = obj
                                .data
                                .try_as_move()
                                .context("Object is not a Move object")?;
                            let field: Field<MoveComponentKey, MoveComponent<MoveInventory>> =
                                bcs::from_bytes(move_obj.contents())
                                    .context("Failed to deserialize Inventory component")?;

                            let inventory =
                                StoredInventory::from_field(obj, &field, checkpoint_updated)?;

                            let type_params = move_obj.type_().type_params();
                            let inner_tag = match type_params[1].as_ref() {
                                TypeTag::Struct(comp_tag) => match comp_tag.type_params.get(0) {
                                    Some(TypeTag::Struct(inv_tag)) => inv_tag,
                                    _ => anyhow::bail!("Missing inner Inventory StructTag"),
                                },
                                _ => anyhow::bail!("Missing Component StructTag"),
                            };
                            let pkg_id = inner_tag.address.to_canonical_string(true);

                            let table_record = StoredTableRecord {
                                table_id: inventory.balances_table_id.clone(),
                                parent_id: inventory.entity_id.clone(),
                                package_id: pkg_id.clone(),
                                module_name: "inventory".to_string(),
                                struct_name: "Inventory".to_string(),
                                field_name: "balances".to_string(),
                                key_type: "variant::variant::VariantKey".to_string(),
                                value_type: format!("{}::item::Balance", pkg_id),
                                checkpoint_updated,
                            };

                            table_updates.insert(
                                table_record.table_id.clone(),
                                Arc::new(table_record.clone()),
                            );
                            results.push(InventoryAction::Register(table_record));
                            results.push(InventoryAction::UpsertInventory {
                                data: inventory,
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

                        if self.is_inventory(obj) {
                            results.push(InventoryAction::DeleteInventory {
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

                        if let Some(table) = self.match_balance_entry(obj, &table_updates) {
                            let data = StoredInventoryBalance::from_object(
                                obj,
                                table.table_id.clone(),
                                checkpoint_updated,
                            )?;
                            results.push(InventoryAction::UpsertBalance {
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

                        if self.match_balance_entry(obj, &table_updates).is_some() {
                            results.push(InventoryAction::DeleteBalance {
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
impl Handler for InventoryHandler {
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
        use crate::schema::inventories;
        use crate::schema::inventory_balances;

        let mut to_register: Vec<&StoredTableRecord> = vec![];
        let mut to_upsert_inv: Vec<&StoredInventory> = vec![];
        let mut to_delete_inv: Vec<String> = vec![];
        let mut to_upsert_bal: Vec<&StoredInventoryBalance> = vec![];
        let mut to_delete_bal: Vec<String> = vec![];

        for action in batch.values() {
            match action {
                InventoryAction::Register(table) => to_register.push(table),
                InventoryAction::UpsertInventory { data, .. } => to_upsert_inv.push(data),
                InventoryAction::DeleteInventory { id, .. } => to_delete_inv.push(id.clone()),
                InventoryAction::UpsertBalance { data, .. } => to_upsert_bal.push(data),
                InventoryAction::DeleteBalance { id, .. } => to_delete_bal.push(id.clone()),
            }
        }

        conn.transaction::<_, anyhow::Error, _>(async |conn| {
            for table in &to_register {
                self.ctx.tables.upsert_table_in_tx(conn, table).await?;
            }

            if !to_upsert_inv.is_empty() {
                diesel::insert_into(inventories::table)
                    .values(to_upsert_inv)
                    .on_conflict(inventories::id)
                    .do_update()
                    .set((
                        inventories::entity_id.eq(excluded(inventories::entity_id)),
                        inventories::component_id.eq(excluded(inventories::component_id)),
                        inventories::version.eq(excluded(inventories::version)),
                        inventories::name.eq(excluded(inventories::name)),
                        inventories::type_id.eq(excluded(inventories::type_id)),
                        inventories::capacity.eq(excluded(inventories::capacity)),
                        inventories::used.eq(excluded(inventories::used)),
                        inventories::balances_table_id.eq(excluded(inventories::balances_table_id)),
                        inventories::checkpoint_updated
                            .eq(excluded(inventories::checkpoint_updated)),
                    ))
                    .filter(
                        inventories::checkpoint_updated
                            .le(excluded(inventories::checkpoint_updated)),
                    )
                    .execute(conn)
                    .await?;
            }

            if !to_upsert_bal.is_empty() {
                diesel::insert_into(inventory_balances::table)
                    .values(to_upsert_bal)
                    .on_conflict((
                        inventory_balances::table_id,
                        inventory_balances::tenant,
                        inventory_balances::type_id,
                        inventory_balances::variant_id,
                    ))
                    .do_update()
                    .set((
                        inventory_balances::quantity.eq(excluded(inventory_balances::quantity)),
                        inventory_balances::unit_volume
                            .eq(excluded(inventory_balances::unit_volume)),
                        inventory_balances::decimals.eq(excluded(inventory_balances::decimals)),
                        inventory_balances::entry_object_id
                            .eq(excluded(inventory_balances::entry_object_id)),
                        inventory_balances::checkpoint_updated
                            .eq(excluded(inventory_balances::checkpoint_updated)),
                    ))
                    .filter(
                        inventory_balances::checkpoint_updated
                            .le(excluded(inventory_balances::checkpoint_updated)),
                    )
                    .execute(conn)
                    .await?;
            }

            if !to_delete_bal.is_empty() {
                diesel::delete(inventory_balances::table)
                    .filter(inventory_balances::entry_object_id.eq_any(&to_delete_bal))
                    .execute(conn)
                    .await?;
            }

            if !to_delete_inv.is_empty() {
                diesel::delete(inventories::table)
                    .filter(inventories::id.eq_any(&to_delete_inv))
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
