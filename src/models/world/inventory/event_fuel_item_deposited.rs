use bigdecimal::BigDecimal;
use crate::models::world::variant::variants::MoveVariantKey;

use anyhow::Context;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::event::Event;

use crate::handlers::EventMeta;
use crate::models::world::core::shared::timestamp_from_meta;
use crate::schema::events_fuel_item_deposited;

#[derive(Deserialize)]
pub struct MoveFuelItemDeposited {
    pub item_id: Address,
    pub key: MoveVariantKey,
    pub quantity: u64,
    pub entity_id: Address,
    pub fuel_bay_id: u64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_fuel_item_deposited)]
pub struct StoredFuelItemDeposited {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub item_id: String,
    pub tenant: String,
    pub type_id: i64,
    pub variant_id: BigDecimal,
    pub quantity: i64,
    pub entity_id: String,
    pub fuel_bay_id: BigDecimal,
}

impl StoredFuelItemDeposited {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveFuelItemDeposited = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveFuelItemDeposited event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            item_id: parsed.item_id.to_hex(),
            tenant: parsed.key.tenant,
            type_id: parsed.key.type_id as i64,
            variant_id: BigDecimal::from(parsed.key.variant_id),
            quantity: parsed.quantity as i64,
            entity_id: parsed.entity_id.to_hex(),
            fuel_bay_id: BigDecimal::from(parsed.fuel_bay_id),
        })
    }
}
