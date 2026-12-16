use crate::models::world::core::entity_policies::MovePolicyStatus;

use anyhow::Context;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::event::Event;

use crate::handlers::EventMeta;
use crate::models::world::core::shared::timestamp_from_meta;
use crate::schema::events_access_status_changed;

#[derive(Deserialize)]
pub struct MoveAccessStatusChanged {
    pub entity_id: Address,
    pub status: MovePolicyStatus,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_access_status_changed)]
pub struct StoredAccessStatusChanged {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub status: String,
}

impl StoredAccessStatusChanged {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveAccessStatusChanged = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveAccessStatusChanged event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            status: parsed.status.as_ref().to_string(),
        })
    }
}
