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
use crate::schema::events_generator_connected;

#[derive(Deserialize)]
pub struct MoveGeneratorConnected {
    pub entity_id: Address,
    pub generator_id: u64,
    pub fuel_type: u64,
    pub selectable_fuel_types: Vec<u64>,
    pub max_output_mw: u64,
    pub impulse_limit: u64,
    pub volatility_limit: u64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_generator_connected)]
pub struct StoredGeneratorConnected {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub generator_id: BigDecimal,
    pub fuel_type: i64,
    pub selectable_fuel_types: Vec<i64>,
    pub max_output_mw: i64,
    pub impulse_limit: i64,
    pub volatility_limit: i64,
}

impl StoredGeneratorConnected {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveGeneratorConnected = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveGeneratorConnected event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            generator_id: BigDecimal::from(parsed.generator_id),
            fuel_type: parsed.fuel_type as i64,
            selectable_fuel_types: parsed.selectable_fuel_types.into_iter().map(|v| v as i64).collect(),
            max_output_mw: parsed.max_output_mw as i64,
            impulse_limit: parsed.impulse_limit as i64,
            volatility_limit: parsed.volatility_limit as i64,
        })
    }
}
