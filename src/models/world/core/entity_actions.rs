use anyhow::Context;
use bigdecimal::BigDecimal;
use diesel::prelude::*;
use serde::Serialize;
use sui_indexer_alt_framework::FieldCount;
use sui_types::collection_types::VecMap;
use sui_types::dynamic_field::Field;
use sui_types::object::Object;

use crate::models::world::core::shared::{object_owner_id, MoveAction, MoveEmpty};
use crate::schema::{entity_action_requirements, entity_actions};

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = entity_actions)]
pub struct StoredEntityAction {
    pub entity_id: String,
    pub scope: String,
    pub name: String,
    pub version: i64,
    pub df_object_id: String,
    pub checkpoint_updated: i64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = entity_action_requirements)]
pub struct StoredEntityActionRequirement {
    pub entity_id: String,
    pub scope: String,
    pub action_name: String,
    pub requirement_index: i32,
    pub type_name: String,
    pub package_id: String,
    pub module_name: String,
    pub struct_name: String,
    pub component_id: Option<BigDecimal>,
    pub data: String,
    pub checkpoint_updated: i64,
}

#[derive(Serialize, Debug, Clone, FieldCount)]
pub struct StoredEntityActionMap {
    pub df_object_id: String,
    pub entity_id: String,
    pub scope: String,
    pub actions: Vec<StoredEntityAction>,
    pub requirements: Vec<StoredEntityActionRequirement>,
    pub checkpoint_updated: i64,
}

impl StoredEntityActionMap {
    pub fn from_object(
        obj: &Object,
        scope: &str,
        checkpoint_updated: i64,
    ) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let field: Field<MoveEmpty, VecMap<String, MoveAction>> =
            bcs::from_bytes(move_obj.contents())
                .context("Failed to deserialize Entity actions dynamic field")?;

        let df_object_id = obj.id().to_canonical_string(true);
        let entity_id = object_owner_id(obj)?;
        let scope_str = scope.to_string();

        let mut actions = Vec::with_capacity(field.value.contents.len());
        let mut requirements = Vec::new();

        for entry in field.value.contents {
            let action_name = entry.key;
            let action = entry.value;

            actions.push(StoredEntityAction {
                entity_id: entity_id.clone(),
                scope: scope_str.clone(),
                name: action_name.clone(),
                version: action.version as i64,
                df_object_id: df_object_id.clone(),
                checkpoint_updated,
            });

            for (req_idx, req) in action.requirements.iter().rev().enumerate() {
                let (package_id, module_name, struct_name) = req.type_name.to_components()?;
                requirements.push(StoredEntityActionRequirement {
                    entity_id: entity_id.clone(),
                    scope: scope_str.clone(),
                    action_name: action_name.clone(),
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
            df_object_id,
            entity_id,
            scope: scope_str,
            actions,
            requirements,
            checkpoint_updated,
        })
    }
}
