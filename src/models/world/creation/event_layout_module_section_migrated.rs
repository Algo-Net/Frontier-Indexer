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
use crate::schema::events_layout_module_section_migrated;

#[derive(Deserialize)]
pub struct MoveModuleSectionMigrated {
    pub entity_id: Address,
    pub from_section_id: u64,
    pub to_section_id: u64,
    pub module_id: u64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_layout_module_section_migrated)]
pub struct StoredLayoutModuleSectionMigrated {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub from_section_id: BigDecimal,
    pub to_section_id: BigDecimal,
    pub module_id: BigDecimal,
}

impl StoredLayoutModuleSectionMigrated {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveModuleSectionMigrated = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveModuleSectionMigrated event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            from_section_id: BigDecimal::from(parsed.from_section_id),
            to_section_id: BigDecimal::from(parsed.to_section_id),
            module_id: BigDecimal::from(parsed.module_id),
        })
    }
}
