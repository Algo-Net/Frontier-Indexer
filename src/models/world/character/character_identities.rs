use anyhow::Context;
use bigdecimal::BigDecimal;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::dynamic_field::Field;
use sui_types::object::Object;

use crate::models::world::core::shared::{object_owner_id, MoveComponent, MoveComponentKey};
use crate::schema::character_identities;

#[derive(Deserialize)]
pub struct MoveIdentity {
    pub tribe_id: u32,
    pub owner: Address,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = character_identities)]
pub struct StoredCharacterIdentity {
    pub id: String,
    pub entity_id: String,
    pub component_id: BigDecimal,
    pub version: i64,
    pub name: Option<String>,
    pub tribe_id: String,
    pub owner_address: String,
    pub checkpoint_updated: i64,
}

impl StoredCharacterIdentity {
    pub fn from_object(obj: &Object, checkpoint_updated: i64) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let field: Field<MoveComponentKey, MoveComponent<MoveIdentity>> =
            bcs::from_bytes(move_obj.contents())
                .context("Failed to deserialize Identity component")?;

        let entity_id = object_owner_id(obj)?;

        Ok(Self {
            id: obj.id().to_canonical_string(true),
            entity_id,
            component_id: BigDecimal::from(field.name.0),
            version: field.value.version as i64,
            name: field.value.name,
            tribe_id: field.value.inner.tribe_id.to_string(),
            owner_address: field.value.inner.owner.to_hex(),
            checkpoint_updated,
        })
    }
}
