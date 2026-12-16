use anyhow::Context;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::object::Object;

use crate::models::world::core::shared::owner_address_and_kind;
use crate::schema::access_caps;

#[derive(Deserialize)]
pub struct MoveAccessCap {
    pub id: Address,
    pub version: u64,
    pub entity: Address,
    pub transferable: bool,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = access_caps)]
pub struct StoredAccessCap {
    pub id: String,
    pub version: i64,
    pub entity_id: String,
    pub transferable: bool,
    pub owner_address: String,
    pub owner_kind: String,
    pub checkpoint_updated: i64,
}

impl StoredAccessCap {
    pub fn from_object(obj: &Object, checkpoint_updated: i64) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let cap: MoveAccessCap = bcs::from_bytes(move_obj.contents())
            .context("Failed to deserialize AccessCap object")?;

        let (owner_address, owner_kind) = owner_address_and_kind(&obj.owner);

        Ok(Self {
            id: cap.id.to_hex(),
            version: cap.version as i64,
            entity_id: cap.entity.to_hex(),
            transferable: cap.transferable,
            owner_address,
            owner_kind,
            checkpoint_updated,
        })
    }
}
