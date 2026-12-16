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
use crate::schema::events_metadata_changed;

#[derive(Deserialize)]
pub struct MoveMetadataChanged {
    pub entity_id: Address,
    pub entity_key: MoveEntityKey,
    pub name: String,
    pub description: String,
    pub url: String,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_metadata_changed)]
pub struct StoredMetadataChanged {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub item_id: String,
    pub tenant: String,
    pub name: String,
    pub description: String,
    pub url: String,
}

impl StoredMetadataChanged {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveMetadataChanged = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveMetadataChanged event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            item_id: parsed.entity_key.id.to_string(),
            tenant: parsed.entity_key.tenant,
            name: parsed.name,
            description: parsed.description,
            url: parsed.url,
        })
    }
}
