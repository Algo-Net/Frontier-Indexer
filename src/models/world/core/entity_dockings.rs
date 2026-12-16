use anyhow::Context;
use diesel::prelude::*;
use serde::Serialize;
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::dynamic_field::Field;
use sui_types::object::Object;

use crate::models::world::core::shared::{object_owner_id, MoveEmpty, MoveVecSet};
use crate::schema::entity_dockings;

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = entity_dockings)]
pub struct StoredEntityDocking {
    pub entity_id: String,
    pub docked_entity_id: String,
    pub df_object_id: String,
    pub checkpoint_updated: i64,
}

#[derive(Serialize, Debug, Clone, FieldCount)]
pub struct StoredEntityDockings {
    pub df_object_id: String,
    pub entity_id: String,
    pub docked_entity_ids: Vec<String>,
    pub checkpoint_updated: i64,
}

impl StoredEntityDockings {
    pub fn from_object(obj: &Object, checkpoint_updated: i64) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let field: Field<MoveEmpty, MoveVecSet<Address>> =
            bcs::from_bytes(move_obj.contents())
                .context("Failed to deserialize DockedEntitiesKey dynamic field")?;

        let df_object_id = obj.id().to_canonical_string(true);
        let entity_id = object_owner_id(obj)?;

        let docked_entity_ids = field
            .value
            .contents
            .into_iter()
            .map(|a| a.to_hex())
            .collect();

        Ok(Self {
            df_object_id,
            entity_id,
            docked_entity_ids,
            checkpoint_updated,
        })
    }

    pub fn to_rows(&self) -> Vec<StoredEntityDocking> {
        self.docked_entity_ids
            .iter()
            .map(|docked| StoredEntityDocking {
                entity_id: self.entity_id.clone(),
                docked_entity_id: docked.clone(),
                df_object_id: self.df_object_id.clone(),
                checkpoint_updated: self.checkpoint_updated,
            })
            .collect()
    }
}
