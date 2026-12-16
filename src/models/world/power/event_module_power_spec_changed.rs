use bigdecimal::BigDecimal;
use crate::models::world::core::shared::MoveEntityKey;
use crate::models::world::power::power_grids::MoveDrawKind;

use anyhow::Context;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::event::Event;

use crate::handlers::EventMeta;
use crate::models::world::core::shared::timestamp_from_meta;
use crate::schema::events_module_power_spec_changed;

#[derive(Deserialize)]
pub struct MovePowerSpecChanged {
    pub entity_id: Address,
    pub entity_key: MoveEntityKey,
    pub module_id: u64,
    pub power_req: u64,
    pub draw_kind: MoveDrawKind,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_module_power_spec_changed)]
pub struct StoredModulePowerSpecChanged {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub item_id: String,
    pub tenant: String,
    pub module_id: BigDecimal,
    pub power_req: i64,
    pub draw_kind: String,
}

impl StoredModulePowerSpecChanged {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MovePowerSpecChanged = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MovePowerSpecChanged event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            item_id: parsed.entity_key.id.to_string(),
            tenant: parsed.entity_key.tenant,
            module_id: BigDecimal::from(parsed.module_id),
            power_req: parsed.power_req as i64,
            draw_kind: parsed.draw_kind.as_ref().to_string(),
        })
    }
}
