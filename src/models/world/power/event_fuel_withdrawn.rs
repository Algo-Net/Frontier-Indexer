use bigdecimal::BigDecimal;

use anyhow::Context;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::event::Event;

use crate::handlers::EventMeta;
use crate::models::world::core::shared::timestamp_from_meta;
use crate::schema::events_fuel_withdrawn;

#[derive(Deserialize)]
pub struct MoveFuelWithdrawn {
    pub entity_id: Address,
    pub fuel_type: u64,
    pub fuel_bay_id: Option<u64>,
    pub quantity: u64,
    pub remaining: u64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_fuel_withdrawn)]
pub struct StoredFuelWithdrawn {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub fuel_type: i64,
    pub fuel_bay_id: Option<BigDecimal>,
    pub quantity: i64,
    pub remaining: i64,
}

impl StoredFuelWithdrawn {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveFuelWithdrawn = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveFuelWithdrawn event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            fuel_type: parsed.fuel_type as i64,
            fuel_bay_id: parsed.fuel_bay_id.map(BigDecimal::from),
            quantity: parsed.quantity as i64,
            remaining: parsed.remaining as i64,
        })
    }
}
