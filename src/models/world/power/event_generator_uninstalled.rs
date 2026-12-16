use bigdecimal::BigDecimal;

use anyhow::Context;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::event::Event;

use crate::handlers::EventMeta;
use crate::models::world::core::shared::timestamp_from_meta;
use crate::schema::events_generator_uninstalled;

#[derive(Deserialize)]
pub struct MoveGeneratorUninstalled {
    pub entity_id: Address,
    pub component_id: u64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_generator_uninstalled)]
pub struct StoredGeneratorUninstalled {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub component_id: BigDecimal,
}

impl StoredGeneratorUninstalled {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveGeneratorUninstalled = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveGeneratorUninstalled event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            component_id: BigDecimal::from(parsed.component_id),
        })
    }
}
