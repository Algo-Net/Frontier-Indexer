use anyhow::Context;
use bigdecimal::BigDecimal;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::object::Object;

use crate::models::world::core::shared::owner_address_and_kind;
use crate::models::world::currency::eve_treasury::MoveBalanceValue;
use crate::schema::eve_coins;

#[derive(Deserialize)]
pub struct MoveCoin {
    pub id: Address,
    pub balance: MoveBalanceValue,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = eve_coins)]
pub struct StoredEveCoin {
    pub id: String,
    pub balance: BigDecimal,
    pub owner_address: String,
    pub owner_kind: String,
    pub checkpoint_updated: i64,
}

impl StoredEveCoin {
    pub fn from_object(obj: &Object, checkpoint_updated: i64) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let coin: MoveCoin = bcs::from_bytes(move_obj.contents())
            .context("Failed to deserialize Coin<EVE> object")?;

        let (owner_address, owner_kind) = owner_address_and_kind(&obj.owner);

        Ok(Self {
            id: coin.id.to_hex(),
            balance: BigDecimal::from(coin.balance.value),
            owner_address,
            owner_kind,
            checkpoint_updated,
        })
    }

    pub fn balance_u64(obj: &Object) -> anyhow::Result<u64> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let coin: MoveCoin = bcs::from_bytes(move_obj.contents())
            .context("Failed to deserialize Coin<EVE> object")?;

        Ok(coin.balance.value)
    }
}
