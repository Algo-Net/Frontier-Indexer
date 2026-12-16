use anyhow::Context;
use bigdecimal::BigDecimal;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::object::Object;

use crate::models::world::core::shared::{MoveEntityKey, MoveVecSet};
use crate::schema::entities;

#[derive(Deserialize)]
pub struct MoveEntity {
    pub id: Address,
    pub version: u64,
    pub key: MoveEntityKey,
    pub access_cap_id: Option<Address>,
    pub component_ids: MoveVecSet<u64>,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = entities)]
pub struct StoredEntity {
    pub id: String,
    pub version: i64,
    pub item_id: String,
    pub tenant: String,
    pub access_cap_id: Option<String>,
    pub component_ids: Vec<BigDecimal>,
    pub checkpoint_updated: i64,
}

impl StoredEntity {
    pub fn from_object(obj: &Object, checkpoint_updated: i64) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let entity: MoveEntity = bcs::from_bytes(move_obj.contents())
            .context("Failed to deserialize Entity object")?;

        Ok(Self {
            id: entity.id.to_hex(),
            version: entity.version as i64,
            item_id: entity.key.id.to_string(),
            tenant: entity.key.tenant,
            access_cap_id: entity.access_cap_id.map(|a| a.to_hex()),
            component_ids: entity
                .component_ids
                .contents
                .into_iter()
                .map(BigDecimal::from)
                .collect(),
            checkpoint_updated,
        })
    }
}
