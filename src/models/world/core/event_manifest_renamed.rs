use anyhow::Context;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::event::Event;

use crate::handlers::EventMeta;
use crate::models::world::core::shared::timestamp_from_meta;
use crate::schema::events_manifest_renamed;

#[derive(Deserialize)]
pub struct MoveManifestRenamed {
    pub manifest_id: Address,
    pub name: String,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_manifest_renamed)]
pub struct StoredManifestRenamed {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub manifest_id: String,
    pub name: String,
}

impl StoredManifestRenamed {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveManifestRenamed = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveManifestRenamed event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            manifest_id: parsed.manifest_id.to_hex(),
            name: parsed.name,
        })
    }
}
