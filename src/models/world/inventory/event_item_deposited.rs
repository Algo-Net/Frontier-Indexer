use bigdecimal::BigDecimal;
use crate::models::world::variant::variants::MoveVariantKey;

use anyhow::Context;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::event::Event;

use crate::handlers::EventMeta;
use crate::models::world::core::shared::timestamp_from_meta;
use crate::schema::events_item_deposited;

#[derive(Deserialize)]
pub struct MoveItemDeposited {
    pub key: MoveVariantKey,
    pub quantity: u64,
    pub entity_id: Address,
    pub component_id: u64,
    pub transit_id: Address,
    pub balance_after: u64,
    pub used_after: u64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_item_deposited)]
pub struct StoredItemDeposited {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub tenant: String,
    pub type_id: i64,
    pub variant_id: BigDecimal,
    pub quantity: i64,
    pub entity_id: String,
    pub component_id: BigDecimal,
    pub transit_id: String,
    pub balance_after: i64,
    pub used_after: i64,
}

impl StoredItemDeposited {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveItemDeposited = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveItemDeposited event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            tenant: parsed.key.tenant,
            type_id: parsed.key.type_id as i64,
            variant_id: BigDecimal::from(parsed.key.variant_id),
            quantity: parsed.quantity as i64,
            entity_id: parsed.entity_id.to_hex(),
            component_id: BigDecimal::from(parsed.component_id),
            transit_id: parsed.transit_id.to_hex(),
            balance_after: parsed.balance_after as i64,
            used_after: parsed.used_after as i64,
        })
    }
}
