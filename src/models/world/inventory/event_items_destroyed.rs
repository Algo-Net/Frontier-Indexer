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
use crate::schema::events_items_destroyed;

#[derive(Deserialize)]
pub struct MoveDestroyedBalance {
    pub key: MoveVariantKey,
    pub quantity: u64,
    pub volume: u64,
}

#[derive(Deserialize)]
pub struct MoveItemsDestroyed {
    pub entity_id: Address,
    pub component_id: u64,
    pub batch_index: u64,
    pub balances: Vec<MoveDestroyedBalance>,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_items_destroyed)]
pub struct StoredItemsDestroyed {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub component_id: BigDecimal,
    pub batch_index: i64,
    pub item_index: i32,
    pub tenant: String,
    pub type_id: i64,
    pub variant_id: BigDecimal,
    pub quantity: i64,
    pub volume: i64,
}

impl StoredItemsDestroyed {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Vec<Self>> {
        let parsed: MoveItemsDestroyed = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize ItemsDestroyed event")?;

        let occurred_at = timestamp_from_meta(meta)?;
        let base_event_id = meta.event_digest();
        let entity_id = parsed.entity_id.to_hex();
        let component_id = BigDecimal::from(parsed.component_id);
        let batch_index = parsed.batch_index as i64;

        Ok(parsed
            .balances
            .into_iter()
            .enumerate()
            .map(|(item_idx, bal)| Self {
                event_id: format!("{}:{}", base_event_id, item_idx),
                occurred_at,
                entity_id: entity_id.clone(),
                component_id: component_id.clone(),
                batch_index,
                item_index: item_idx as i32,
                tenant: bal.key.tenant,
                type_id: bal.key.type_id as i64,
                variant_id: BigDecimal::from(bal.key.variant_id),
                quantity: bal.quantity as i64,
                volume: bal.volume as i64,
            })
            .collect())
    }
}
