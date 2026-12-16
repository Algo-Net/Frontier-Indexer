use anyhow::Context;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::event::Event;

use crate::handlers::EventMeta;
use crate::models::world::core::shared::timestamp_from_meta;
use crate::schema::events_access_cap_destroyed;

#[derive(Deserialize)]
pub struct MoveAccessCapDestroyed {
    pub cap_id: Address,
    pub entity: Address,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_access_cap_destroyed)]
pub struct StoredAccessCapDestroyed {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub cap_id: String,
    pub entity_id: String,
}

impl StoredAccessCapDestroyed {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveAccessCapDestroyed = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveAccessCapDestroyed event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            cap_id: parsed.cap_id.to_hex(),
            entity_id: parsed.entity.to_hex(),
        })
    }
}
