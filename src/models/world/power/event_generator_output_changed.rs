use bigdecimal::BigDecimal;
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
use crate::schema::events_generator_output_changed;

#[derive(Deserialize)]
pub struct MoveGeneratorOutputChanged {
    pub entity_id: Address,
    pub entity_key: MoveEntityKey,
    pub generator_id: u64,
    pub max_output_mw: u64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_generator_output_changed)]
pub struct StoredGeneratorOutputChanged {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub item_id: String,
    pub tenant: String,
    pub generator_id: BigDecimal,
    pub max_output_mw: i64,
}

impl StoredGeneratorOutputChanged {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveGeneratorOutputChanged = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveGeneratorOutputChanged event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            item_id: parsed.entity_key.id.to_string(),
            tenant: parsed.entity_key.tenant,
            generator_id: BigDecimal::from(parsed.generator_id),
            max_output_mw: parsed.max_output_mw as i64,
        })
    }
}
