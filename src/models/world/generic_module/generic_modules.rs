use anyhow::Context;
use bigdecimal::BigDecimal;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_types::dynamic_field::Field;
use sui_types::object::Object;

use crate::models::world::core::shared::{object_owner_id, MoveComponent, MoveComponentKey};
use crate::schema::generic_modules;

#[derive(Deserialize)]
pub struct MoveGenericModule {
    pub type_id: u64,
    pub data: Vec<u8>,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = generic_modules)]
pub struct StoredGenericModule {
    pub id: String,
    pub entity_id: String,
    pub component_id: BigDecimal,
    pub version: i64,
    pub name: Option<String>,
    pub type_id: i64,
    pub data: String,
    pub checkpoint_updated: i64,
}

impl StoredGenericModule {
    pub fn from_object(obj: &Object, checkpoint_updated: i64) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let field: Field<MoveComponentKey, MoveComponent<MoveGenericModule>> =
            bcs::from_bytes(move_obj.contents())
                .context("Failed to deserialize GenericModule component")?;

        let entity_id = object_owner_id(obj)?;

        Ok(Self {
            id: obj.id().to_canonical_string(true),
            entity_id,
            component_id: BigDecimal::from(field.name.0),
            version: field.value.version as i64,
            name: field.value.name,
            type_id: field.value.inner.type_id as i64,
            data: format!("0x{}", hex::encode(&field.value.inner.data)),
            checkpoint_updated,
        })
    }
}
