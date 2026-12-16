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
use crate::schema::events_fuel_bay_attached;

#[derive(Deserialize)]
pub struct MoveFuelBayAttached {
    pub entity_id: Address,
    pub fuel_bay_id: u64,
    pub capacity: u64,
    pub containment_rating: u64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_fuel_bay_attached)]
pub struct StoredFuelBayAttached {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub fuel_bay_id: BigDecimal,
    pub capacity: i64,
    pub containment_rating: i64,
}

impl StoredFuelBayAttached {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveFuelBayAttached = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveFuelBayAttached event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            fuel_bay_id: BigDecimal::from(parsed.fuel_bay_id),
            capacity: parsed.capacity as i64,
            containment_rating: parsed.containment_rating as i64,
        })
    }
}
