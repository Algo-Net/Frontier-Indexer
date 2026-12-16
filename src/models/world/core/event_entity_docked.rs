use anyhow::Context;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::event::Event;

use crate::handlers::EventMeta;
use crate::models::world::core::shared::timestamp_from_meta;
use crate::schema::events_entity_docked;

#[derive(Deserialize)]
pub struct MoveEntityDocked {
    pub target_id: Address,
    pub chaser_id: Address,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_entity_docked)]
pub struct StoredEntityDocked {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub target_id: String,
    pub chaser_id: String,
}

impl StoredEntityDocked {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveEntityDocked = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveEntityDocked event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            target_id: parsed.target_id.to_hex(),
            chaser_id: parsed.chaser_id.to_hex(),
        })
    }
}
