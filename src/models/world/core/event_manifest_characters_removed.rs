use anyhow::Context;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::event::Event;

use crate::handlers::EventMeta;
use crate::models::world::core::shared::timestamp_from_meta;
use crate::schema::events_manifest_characters_removed;

#[derive(Deserialize)]
pub struct MoveCharactersRemoved {
    pub manifest_id: Address,
    pub characters: Vec<Address>,
    pub roster_version: u64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_manifest_characters_removed)]
pub struct StoredManifestCharactersRemoved {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub manifest_id: String,
    pub characters: Vec<String>,
    pub roster_version: i64,
}

impl StoredManifestCharactersRemoved {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveCharactersRemoved = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveCharactersRemoved event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            manifest_id: parsed.manifest_id.to_hex(),
            characters: parsed.characters.into_iter().map(|a| a.to_hex()).collect(),
            roster_version: parsed.roster_version as i64,
        })
    }
}
