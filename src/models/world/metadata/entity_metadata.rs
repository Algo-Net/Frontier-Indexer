use anyhow::Context;
use bigdecimal::BigDecimal;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_types::dynamic_field::Field;
use sui_types::object::Object;

use crate::models::world::core::shared::{object_owner_id, MoveComponent, MoveComponentKey};
use crate::schema::entity_metadata;

#[derive(Deserialize)]
pub struct MoveMetadata {
    pub name: String,
    pub description: String,
    pub url: String,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = entity_metadata)]
pub struct StoredEntityMetadata {
    pub id: String,
    pub entity_id: String,
    pub component_id: BigDecimal,
    pub version: i64,
    pub name: String,
    pub description: String,
    pub url: String,
    pub checkpoint_updated: i64,
}

impl StoredEntityMetadata {
    pub fn from_object(obj: &Object, checkpoint_updated: i64) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let field: Field<MoveComponentKey, MoveComponent<MoveMetadata>> =
            bcs::from_bytes(move_obj.contents())
                .context("Failed to deserialize Metadata component")?;

        let entity_id = object_owner_id(obj)?;

        Ok(Self {
            id: obj.id().to_canonical_string(true),
            entity_id,
            component_id: BigDecimal::from(field.name.0),
            version: field.value.version as i64,
            name: field.value.inner.name,
            description: field.value.inner.description,
            url: field.value.inner.url,
            checkpoint_updated,
        })
    }
}
