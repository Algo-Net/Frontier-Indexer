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
use crate::schema::events_module_priority_changed;

#[derive(Deserialize)]
pub struct MovePriorityChanged {
    pub entity_id: Address,
    pub module_id: u64,
    pub priority: u64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_module_priority_changed)]
pub struct StoredModulePriorityChanged {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub module_id: BigDecimal,
    pub priority: i64,
}

impl StoredModulePriorityChanged {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MovePriorityChanged = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MovePriorityChanged event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            module_id: BigDecimal::from(parsed.module_id),
            priority: parsed.priority as i64,
        })
    }
}
