use crate::models::world::core::entity_policies::MoveRuleKey;

use anyhow::Context;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::event::Event;

use crate::handlers::EventMeta;
use crate::models::world::core::shared::timestamp_from_meta;
use crate::schema::events_access_rule_changed;

#[derive(Deserialize)]
pub struct MoveRuleChanged {
    pub entity_id: Address,
    pub key: MoveRuleKey,
    pub set: bool,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_access_rule_changed)]
pub struct StoredAccessRuleChanged {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub entity_id: String,
    pub permission: String,
    pub action: Option<String>,
    pub is_set: bool,
}

impl StoredAccessRuleChanged {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveRuleChanged = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveRuleChanged event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            entity_id: parsed.entity_id.to_hex(),
            permission: parsed.key.permission,
            action: parsed.key.action,
            is_set: parsed.set,
        })
    }
}
