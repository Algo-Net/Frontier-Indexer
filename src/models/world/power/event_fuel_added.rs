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
use crate::schema::events_fuel_added;

#[derive(Deserialize)]
pub struct MoveFuelAdded {
    pub entity_id: Address,
    pub fuel_bay_id: u64,
    pub fuel_type: u64,
    pub amount: u64,
    pub resulting_amount: u64,
    pub resulting_impulse: u64,
    pub resulting_containment_burden: u64,
    pub resulting_volatility: u64,
    pub resulting_thermal_inefficiency: u64,
    pub resulting_unit_volume: u64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_fuel_added)]
pub struct StoredFuelAdded {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub fuel_bay_id: BigDecimal,
    pub fuel_type: i64,
    pub amount: i64,
    pub resulting_amount: i64,
    pub resulting_impulse: i64,
    pub resulting_containment_burden: i64,
    pub resulting_volatility: i64,
    pub resulting_thermal_inefficiency: i64,
    pub resulting_unit_volume: i64,
}

impl StoredFuelAdded {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveFuelAdded = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveFuelAdded event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            fuel_bay_id: BigDecimal::from(parsed.fuel_bay_id),
            fuel_type: parsed.fuel_type as i64,
            amount: parsed.amount as i64,
            resulting_amount: parsed.resulting_amount as i64,
            resulting_impulse: parsed.resulting_impulse as i64,
            resulting_containment_burden: parsed.resulting_containment_burden as i64,
            resulting_volatility: parsed.resulting_volatility as i64,
            resulting_thermal_inefficiency: parsed.resulting_thermal_inefficiency as i64,
            resulting_unit_volume: parsed.resulting_unit_volume as i64,
        })
    }
}
