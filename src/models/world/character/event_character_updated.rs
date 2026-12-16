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
use crate::schema::events_character_updated;

#[derive(Deserialize)]
pub struct MoveCharacterUpdated {
    pub character_id: Address,
    pub key: MoveEntityKey,
    pub tribe_id: u32,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_character_updated)]
pub struct StoredCharacterUpdated {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub character_id: String,
    pub item_id: String,
    pub tenant: String,
    pub tribe_id: String,
}

impl StoredCharacterUpdated {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveCharacterUpdated = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveCharacterUpdated event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            character_id: parsed.character_id.to_hex(),
            item_id: parsed.key.id.to_string(),
            tenant: parsed.key.tenant,
            tribe_id: parsed.tribe_id.to_string(),
        })
    }
}
