use crate::models::world::core::shared::MoveEntityKey;

use anyhow::Context;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::event::Event;

use crate::handlers::EventMeta;
use crate::models::world::core::shared::timestamp_from_meta;
use crate::schema::events_entity_deleted;

#[derive(Deserialize)]
pub struct MoveEntityDeleted {
    pub entity_id: Address,
    pub key: MoveEntityKey,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_entity_deleted)]
pub struct StoredEntityDeleted {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub item_id: String,
    pub tenant: String,
}

impl StoredEntityDeleted {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveEntityDeleted = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveEntityDeleted event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            item_id: parsed.key.id.to_string(),
            tenant: parsed.key.tenant,
        })
    }
}
