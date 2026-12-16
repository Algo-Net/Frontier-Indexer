use anyhow::Context;
use bigdecimal::BigDecimal;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use strum_macros::{AsRefStr, Display, EnumString};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::collection_types::VecMap;
use sui_types::dynamic_field::Field;
use sui_types::object::Object;

use crate::models::world::core::shared::{object_owner_id, MoveEmpty, MoveRequirement};
use crate::schema::{entity_policies, entity_policy_rules};

#[derive(Deserialize, Serialize, Debug, Clone, Copy, Display, EnumString, AsRefStr)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
#[repr(u8)]
pub enum MovePolicyStatus {
    Owned = 0,
    Released = 1,
    Abandoned = 2,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct MoveRuleKey {
    pub permission: String,
    pub action: Option<String>,
}

#[derive(Deserialize)]
pub struct MovePolicy {
    pub version: u64,
    pub open: bool,
    pub status: MovePolicyStatus,
    pub manifest: Option<Address>,
    pub rules: VecMap<MoveRuleKey, Vec<MoveRequirement>>,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = entity_policy_rules)]
pub struct StoredEntityPolicyRule {
    pub policy_id: String,
    pub entity_id: String,
    pub permission: String,
    pub action: String,
    pub requirement_index: i32,
    pub type_name: String,
    pub package_id: String,
    pub module_name: String,
    pub struct_name: String,
    pub component_id: Option<BigDecimal>,
    pub data: String,
    pub checkpoint_updated: i64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = entity_policies)]
pub struct StoredEntityPolicy {
    pub id: String,
    pub entity_id: String,
    pub version: i64,
    pub open: bool,
    pub status: String,
    pub manifest_id: Option<String>,
    pub checkpoint_updated: i64,
    #[diesel(skip_insertion)]
    pub rules: Vec<StoredEntityPolicyRule>,
}

impl StoredEntityPolicy {
    pub fn from_object(obj: &Object, checkpoint_updated: i64) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let field: Field<MoveEmpty, MovePolicy> = bcs::from_bytes(move_obj.contents())
            .context("Failed to deserialize Policy dynamic field")?;

        let policy_id = obj.id().to_canonical_string(true);
        let entity_id = object_owner_id(obj)?;
        let policy = field.value;

        let mut rules = Vec::new();
        for entry in policy.rules.contents {
            let permission = entry.key.permission;
            let action = entry.key.action.unwrap_or_default();
            for (req_idx, req) in entry.value.iter().enumerate() {
                let (package_id, module_name, struct_name) = req.type_name.to_components()?;
                rules.push(StoredEntityPolicyRule {
                    policy_id: policy_id.clone(),
                    entity_id: entity_id.clone(),
                    permission: permission.clone(),
                    action: action.clone(),
                    requirement_index: req_idx as i32,
                    type_name: req.type_name.name.clone(),
                    package_id,
                    module_name,
                    struct_name,
                    component_id: req.component_id.map(BigDecimal::from),
                    data: format!("0x{}", hex::encode(&req.data)),
                    checkpoint_updated,
                });
            }
        }

        Ok(Self {
            id: policy_id,
            entity_id,
            version: policy.version as i64,
            open: policy.open,
            status: policy.status.as_ref().to_string(),
            manifest_id: policy.manifest.map(|a| a.to_hex()),
            checkpoint_updated,
            rules,
        })
    }
}
