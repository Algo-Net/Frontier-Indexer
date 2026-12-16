use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::Serialize;
use sui_indexer_alt_framework::FieldCount;

use crate::schema::eve_coin_flows;

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = eve_coin_flows)]
pub struct StoredEveCoinFlow {
    pub flow_id: String,
    pub occurred_at: DateTime<Utc>,
    pub tx_digest: String,
    pub sender: String,
    pub owner_address: String,
    pub owner_kind: String,
    pub amount_in: BigDecimal,
    pub amount_out: BigDecimal,
    pub net_delta: BigDecimal,
    pub checkpoint: i64,
}
