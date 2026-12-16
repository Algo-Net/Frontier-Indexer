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
use crate::schema::events_layout_section_added;

#[derive(Deserialize)]
pub struct MoveSectionAdded {
    pub entity_id: Address,
    pub section_id: u64,
    pub module_ids: Vec<u64>,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_layout_section_added)]
pub struct StoredLayoutSectionAdded {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub section_id: BigDecimal,
    pub module_ids: Vec<BigDecimal>,
}

impl StoredLayoutSectionAdded {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveSectionAdded = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveSectionAdded event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            section_id: BigDecimal::from(parsed.section_id),
            module_ids: parsed.module_ids.into_iter().map(BigDecimal::from).collect(),
        })
    }
}
