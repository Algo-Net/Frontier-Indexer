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
use crate::schema::events_inventory_migrated;

#[derive(Deserialize)]
pub struct MoveInventoryMigrated {
    pub from_entity_id: Address,
    pub to_entity_id: Address,
    pub component_id: u64,
    pub inventory_type_id: u64,
    pub capacity: u64,
    pub used: u64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_inventory_migrated)]
pub struct StoredInventoryMigrated {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub from_entity_id: String,
    pub to_entity_id: String,
    pub component_id: BigDecimal,
    pub inventory_type_id: i64,
    pub capacity: i64,
    pub used: i64,
}

impl StoredInventoryMigrated {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveInventoryMigrated = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveInventoryMigrated event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            from_entity_id: parsed.from_entity_id.to_hex(),
            to_entity_id: parsed.to_entity_id.to_hex(),
            component_id: BigDecimal::from(parsed.component_id),
            inventory_type_id: parsed.inventory_type_id as i64,
            capacity: parsed.capacity as i64,
            used: parsed.used as i64,
        })
    }
}
