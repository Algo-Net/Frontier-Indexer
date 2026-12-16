use anyhow::Context;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::object::Object;

use crate::models::world::core::shared::owner_address_and_kind;
use crate::schema::manifest_caps;

#[derive(Deserialize)]
pub struct MoveManifestCap {
    pub id: Address,
    pub manifest_id: Address,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = manifest_caps)]
pub struct StoredManifestCap {
    pub id: String,
    pub manifest_id: String,
    pub owner_address: String,
    pub owner_kind: String,
    pub checkpoint_updated: i64,
}

impl StoredManifestCap {
    pub fn from_object(obj: &Object, checkpoint_updated: i64) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let cap: MoveManifestCap = bcs::from_bytes(move_obj.contents())
            .context("Failed to deserialize ManifestCap object")?;

        let (owner_address, owner_kind) = owner_address_and_kind(&obj.owner);

        Ok(Self {
            id: cap.id.to_hex(),
            manifest_id: cap.manifest_id.to_hex(),
            owner_address,
            owner_kind,
            checkpoint_updated,
        })
    }
}
