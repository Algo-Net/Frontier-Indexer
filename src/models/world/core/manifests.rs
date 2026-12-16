use anyhow::Context;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::collection_types::Table;
use sui_types::dynamic_field::Field;
use sui_types::object::Object;

use crate::schema::{manifest_characters, manifests};

#[derive(Deserialize)]
pub struct MoveManifest {
    pub id: Address,
    pub version: u64,
    pub cap_id: Address,
    pub name: String,
    pub characters: Table,
    pub roster_version: u64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = manifests)]
pub struct StoredManifest {
    pub id: String,
    pub version: i64,
    pub cap_id: String,
    pub name: String,
    pub characters_table_id: String,
    pub roster_version: i64,
    pub checkpoint_updated: i64,
}

impl StoredManifest {
    pub fn from_move(manifest: &MoveManifest, checkpoint_updated: i64) -> Self {
        Self {
            id: manifest.id.to_hex(),
            version: manifest.version as i64,
            cap_id: manifest.cap_id.to_hex(),
            name: manifest.name.clone(),
            characters_table_id: manifest.characters.id.to_canonical_string(true),
            roster_version: manifest.roster_version as i64,
            checkpoint_updated,
        }
    }
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = manifest_characters)]
pub struct StoredManifestCharacter {
    pub table_id: String,
    pub manifest_id: String,
    pub character_id: String,
    pub entry_object_id: String,
    pub checkpoint_updated: i64,
}

impl StoredManifestCharacter {
    pub fn from_object(
        obj: &Object,
        table_id: String,
        manifest_id: String,
        checkpoint_updated: i64,
    ) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let entry: Field<Address, bool> = bcs::from_bytes(move_obj.contents())
            .context("Failed to deserialize Manifest characters table entry")?;

        Ok(Self {
            table_id,
            manifest_id,
            character_id: entry.name.to_hex(),
            entry_object_id: obj.id().to_canonical_string(true),
            checkpoint_updated,
        })
    }
}
