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
use crate::schema::events_generator_toggled;

#[derive(Deserialize)]
pub struct MoveGeneratorToggled {
    pub entity_id: Address,
    pub generator_id: u64,
    pub online: bool,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_generator_toggled)]
pub struct StoredGeneratorToggled {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub generator_id: BigDecimal,
    pub online: bool,
}

impl StoredGeneratorToggled {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveGeneratorToggled = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveGeneratorToggled event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            generator_id: BigDecimal::from(parsed.generator_id),
            online: parsed.online,
        })
    }
}
