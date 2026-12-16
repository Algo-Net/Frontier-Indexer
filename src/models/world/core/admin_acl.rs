use anyhow::Context;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::collection_types::Table;
use sui_types::dynamic_field::Field;
use sui_types::object::Object;

use crate::schema::admin_acl_entries;

#[derive(Deserialize)]
pub struct MoveAdminACL {
    pub id: Address,
    pub admins: Table,
    pub sponsors: Table,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = admin_acl_entries)]
pub struct StoredAdminAclEntry {
    pub table_id: String,
    pub acl_id: String,
    pub role: String,
    pub address: String,
    pub entry_object_id: String,
    pub checkpoint_updated: i64,
}

impl StoredAdminAclEntry {
    pub fn from_object(
        obj: &Object,
        table_id: String,
        acl_id: String,
        role: String,
        checkpoint_updated: i64,
    ) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let entry: Field<Address, bool> = bcs::from_bytes(move_obj.contents())
            .context("Failed to deserialize AdminACL table entry")?;

        Ok(Self {
            table_id,
            acl_id,
            role,
            address: entry.name.to_hex(),
            entry_object_id: obj.id().to_canonical_string(true),
            checkpoint_updated,
        })
    }
}
