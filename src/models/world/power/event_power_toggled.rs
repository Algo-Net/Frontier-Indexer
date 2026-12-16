use anyhow::Context;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::event::Event;

use crate::handlers::EventMeta;
use crate::models::world::core::shared::timestamp_from_meta;
use crate::schema::events_power_toggled;

#[derive(Deserialize)]
pub struct MovePowerToggled {
    pub entity_id: Address,
    pub on: bool,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_power_toggled)]
pub struct StoredPowerToggled {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub is_on: bool,
}

impl StoredPowerToggled {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MovePowerToggled = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MovePowerToggled event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            is_on: parsed.on,
        })
    }
}
