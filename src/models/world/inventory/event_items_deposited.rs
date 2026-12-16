use anyhow::Context;
use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::event::Event;

use crate::handlers::EventMeta;
use crate::models::world::core::shared::timestamp_from_meta;
use crate::models::world::variant::variants::MoveVariantKey;
use crate::schema::events_items_deposited;

#[derive(Deserialize)]
pub struct MoveMovedBalance {
    pub key: MoveVariantKey,
    pub quantity: u64,
    pub transit_id: Address,
    pub balance_after: u64,
    pub used_after: u64,
}

#[derive(Deserialize)]
pub struct MoveItemsDeposited {
    pub entity_id: Address,
    pub component_id: u64,
    pub batch_index: u64,
    pub batch_count: u64,
    pub items: Vec<MoveMovedBalance>,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_items_deposited)]
pub struct StoredItemsDeposited {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub component_id: BigDecimal,
    pub batch_index: i64,
    pub batch_count: i64,
    pub item_index: i32,
    pub tenant: String,
    pub type_id: i64,
    pub variant_id: BigDecimal,
    pub quantity: i64,
    pub transit_id: String,
    pub balance_after: i64,
    pub used_after: i64,
}

impl StoredItemsDeposited {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Vec<Self>> {
        let parsed: MoveItemsDeposited = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize ItemsDeposited event")?;

        let occurred_at = timestamp_from_meta(meta)?;
        let base_event_id = meta.event_digest();
        let entity_id = parsed.entity_id.to_hex();
        let component_id = BigDecimal::from(parsed.component_id);
        let batch_index = parsed.batch_index as i64;
        let batch_count = parsed.batch_count as i64;

        Ok(parsed
            .items
            .into_iter()
            .enumerate()
            .map(|(item_idx, item)| Self {
                event_id: format!("{}:{}", base_event_id, item_idx),
                occurred_at,
                entity_id: entity_id.clone(),
                component_id: component_id.clone(),
                batch_index,
                batch_count,
                item_index: item_idx as i32,
                tenant: item.key.tenant,
                type_id: item.key.type_id as i64,
                variant_id: BigDecimal::from(item.key.variant_id),
                quantity: item.quantity as i64,
                transit_id: item.transit_id.to_hex(),
                balance_after: item.balance_after as i64,
                used_after: item.used_after as i64,
            })
            .collect())
    }
}
