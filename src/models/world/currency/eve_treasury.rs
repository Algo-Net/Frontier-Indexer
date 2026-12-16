use anyhow::Context;
use bigdecimal::BigDecimal;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::object::Object;

use crate::models::world::core::shared::owner_address_and_kind;
use crate::schema::eve_treasury;

#[derive(Deserialize)]
pub struct MoveBalanceValue {
    pub value: u64,
}

#[derive(Deserialize)]
pub struct MoveEveTreasury {
    pub id: Address,
    pub balance: MoveBalanceValue,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = eve_treasury)]
pub struct StoredEveTreasury {
    pub id: String,
    pub balance: BigDecimal,
    pub owner_address: String,
    pub checkpoint_updated: i64,
}

impl StoredEveTreasury {
    pub fn from_object(obj: &Object, checkpoint_updated: i64) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let treasury: MoveEveTreasury = bcs::from_bytes(move_obj.contents())
            .context("Failed to deserialize EveTreasury object")?;

        let (owner_address, _) = owner_address_and_kind(&obj.owner);

        Ok(Self {
            id: treasury.id.to_hex(),
            balance: BigDecimal::from(treasury.balance.value),
            owner_address,
            checkpoint_updated,
        })
    }
}
