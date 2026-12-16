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
use crate::schema::events_fuel_siphoned;

#[derive(Deserialize)]
pub struct MoveFuelSiphoned {
    pub tenant: String,
    pub entity_id: Address,
    pub fuel_bay_id: u64,
    pub fuel_type: u64,
    pub quantity: u64,
    pub impulse: u64,
    pub volatility: u64,
    pub containment_burden: u64,
    pub thermal_inefficiency: u64,
    pub unit_volume: u64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_fuel_siphoned)]
pub struct StoredFuelSiphoned {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub tenant: String,
    pub entity_id: String,
    pub fuel_bay_id: BigDecimal,
    pub fuel_type: i64,
    pub quantity: i64,
    pub impulse: i64,
    pub volatility: i64,
    pub containment_burden: i64,
    pub thermal_inefficiency: i64,
    pub unit_volume: i64,
}

impl StoredFuelSiphoned {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveFuelSiphoned = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveFuelSiphoned event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            tenant: parsed.tenant,
            entity_id: parsed.entity_id.to_hex(),
            fuel_bay_id: BigDecimal::from(parsed.fuel_bay_id),
            fuel_type: parsed.fuel_type as i64,
            quantity: parsed.quantity as i64,
            impulse: parsed.impulse as i64,
            volatility: parsed.volatility as i64,
            containment_burden: parsed.containment_burden as i64,
            thermal_inefficiency: parsed.thermal_inefficiency as i64,
            unit_volume: parsed.unit_volume as i64,
        })
    }
}
