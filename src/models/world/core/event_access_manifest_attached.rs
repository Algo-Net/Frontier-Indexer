use anyhow::Context;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::event::Event;

use crate::handlers::EventMeta;
use crate::models::world::core::shared::timestamp_from_meta;
use crate::schema::events_access_manifest_attached;

#[derive(Deserialize)]
pub struct MoveManifestAttached {
    pub entity_id: Address,
    pub manifest_id: Address,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_access_manifest_attached)]
pub struct StoredAccessManifestAttached {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub manifest_id: String,
}

impl StoredAccessManifestAttached {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveManifestAttached = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveManifestAttached event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            manifest_id: parsed.manifest_id.to_hex(),
        })
    }
}
