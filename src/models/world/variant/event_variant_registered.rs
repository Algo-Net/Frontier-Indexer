use bigdecimal::BigDecimal;
use crate::models::world::variant::variants::{MoveQuantityKind, MoveVariantKey};

use anyhow::Context;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::event::Event;

use crate::handlers::EventMeta;
use crate::models::world::core::shared::timestamp_from_meta;
use crate::schema::events_variant_registered;

#[derive(Deserialize)]
pub struct MoveVariantRegistered {
    pub key: MoveVariantKey,
    pub id: Address,
    pub kind: MoveQuantityKind,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_variant_registered)]
pub struct StoredVariantRegistered {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub variant_object_id: String,
    pub tenant: String,
    pub type_id: i64,
    pub variant_id: BigDecimal,
    pub quantity_kind: String,
}

impl StoredVariantRegistered {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveVariantRegistered = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveVariantRegistered event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            variant_object_id: parsed.id.to_hex(),
            tenant: parsed.key.tenant,
            type_id: parsed.key.type_id as i64,
            variant_id: BigDecimal::from(parsed.key.variant_id),
            quantity_kind: parsed.kind.as_ref().to_string(),
        })
    }
}
