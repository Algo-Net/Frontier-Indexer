use anyhow::Context;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::event::Event;

use crate::handlers::EventMeta;
use crate::models::world::core::shared::timestamp_from_meta;
use crate::schema::events_manifest_characters_added;

#[derive(Deserialize)]
pub struct MoveCharactersAdded {
    pub manifest_id: Address,
    pub characters: Vec<Address>,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_manifest_characters_added)]
pub struct StoredManifestCharactersAdded {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub manifest_id: String,
    pub characters: Vec<String>,
}

impl StoredManifestCharactersAdded {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveCharactersAdded = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveCharactersAdded event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            manifest_id: parsed.manifest_id.to_hex(),
            characters: parsed.characters.into_iter().map(|a| a.to_hex()).collect(),
        })
    }
}
