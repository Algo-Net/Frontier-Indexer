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
use crate::schema::events_generator_fuel_type_changed;

#[derive(Deserialize)]
pub struct MoveGeneratorFuelTypeChanged {
    pub entity_id: Address,
    pub generator_id: u64,
    pub fuel_type: u64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_generator_fuel_type_changed)]
pub struct StoredGeneratorFuelTypeChanged {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub generator_id: BigDecimal,
    pub fuel_type: i64,
}

impl StoredGeneratorFuelTypeChanged {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveGeneratorFuelTypeChanged = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveGeneratorFuelTypeChanged event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            generator_id: BigDecimal::from(parsed.generator_id),
            fuel_type: parsed.fuel_type as i64,
        })
    }
}
