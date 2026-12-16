use anyhow::Context;
use bigdecimal::BigDecimal;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_types::dynamic_field::Field;
use sui_types::object::Object;

use crate::models::world::core::shared::{
    object_owner_id, MoveComponent, MoveComponentKey, MoveLinkedTable, MoveLinkedTableNode,
};
use crate::models::world::variant::variants::MoveVariantKey;
use crate::schema::{inventories, inventory_balances};

#[derive(Deserialize)]
pub struct MoveBalance {
    pub quantity: u64,
    pub unit_volume: u64,
    pub decimals: u8,
}

#[derive(Deserialize)]
pub struct MoveItemBag {
    pub balances: MoveLinkedTable<MoveVariantKey>,
}

#[derive(Deserialize)]
pub struct MoveInventory {
    pub type_id: u64,
    pub capacity: u64,
    pub used: u64,
    pub items: MoveItemBag,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = inventories)]
pub struct StoredInventory {
    pub id: String,
    pub entity_id: String,
    pub component_id: BigDecimal,
    pub version: i64,
    pub name: Option<String>,
    pub type_id: i64,
    pub capacity: i64,
    pub used: i64,
    pub balances_table_id: String,
    pub checkpoint_updated: i64,
}

impl StoredInventory {
    pub fn from_field(
        obj: &Object,
        field: &Field<MoveComponentKey, MoveComponent<MoveInventory>>,
        checkpoint_updated: i64,
    ) -> anyhow::Result<Self> {
        let entity_id = object_owner_id(obj)?;

        Ok(Self {
            id: obj.id().to_canonical_string(true),
            entity_id,
            component_id: BigDecimal::from(field.name.0),
            version: field.value.version as i64,
            name: field.value.name.clone(),
            type_id: field.value.inner.type_id as i64,
            capacity: field.value.inner.capacity as i64,
            used: field.value.inner.used as i64,
            balances_table_id: field.value.inner.items.balances.id.to_hex(),
            checkpoint_updated,
        })
    }
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = inventory_balances)]
pub struct StoredInventoryBalance {
    pub table_id: String,
    pub tenant: String,
    pub type_id: i64,
    pub variant_id: BigDecimal,
    pub quantity: i64,
    pub unit_volume: i64,
    pub decimals: i16,
    pub entry_object_id: String,
    pub checkpoint_updated: i64,
}

impl StoredInventoryBalance {
    pub fn from_object(
        obj: &Object,
        table_id: String,
        checkpoint_updated: i64,
    ) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let entry: Field<MoveVariantKey, MoveLinkedTableNode<MoveVariantKey, MoveBalance>> =
            bcs::from_bytes(move_obj.contents())
                .context("Failed to deserialize Inventory LinkedTable balance entry")?;

        Ok(Self {
            table_id,
            tenant: entry.name.tenant,
            type_id: entry.name.type_id as i64,
            variant_id: BigDecimal::from(entry.name.variant_id),
            quantity: entry.value.value.quantity as i64,
            unit_volume: entry.value.value.unit_volume as i64,
            decimals: entry.value.value.decimals as i16,
            entry_object_id: obj.id().to_canonical_string(true),
            checkpoint_updated,
        })
    }
}
