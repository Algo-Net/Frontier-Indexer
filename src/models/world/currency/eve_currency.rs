use anyhow::Context;
use bigdecimal::BigDecimal;
use diesel::prelude::*;
use serde::Serialize;
use sui_indexer_alt_framework::FieldCount;
use sui_types::coin_registry::{Currency, SupplyState};
use sui_types::object::Object;

use crate::schema::eve_currency;

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = eve_currency)]
pub struct StoredEveCurrency {
    pub id: String,
    pub decimals: i16,
    pub name: String,
    pub symbol: String,
    pub description: String,
    pub icon_url: String,
    pub total_supply: Option<BigDecimal>,
    pub checkpoint_updated: i64,
}

impl StoredEveCurrency {
    pub fn from_object(obj: &Object, checkpoint_updated: i64) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let currency: Currency = bcs::from_bytes(move_obj.contents())
            .context("Failed to deserialize Currency<EVE> object")?;

        let total_supply = match currency.supply {
            Some(SupplyState::Fixed(v)) | Some(SupplyState::BurnOnly(v)) => {
                Some(BigDecimal::from(v))
            }
            _ => None,
        };

        Ok(Self {
            id: currency.id.to_canonical_string(true),
            decimals: currency.decimals as i16,
            name: currency.name,
            symbol: currency.symbol,
            description: currency.description,
            icon_url: currency.icon_url,
            total_supply,
            checkpoint_updated,
        })
    }
}
