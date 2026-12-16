use anyhow::Context;
use bigdecimal::BigDecimal;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use sui_indexer_alt_framework::FieldCount;
use sui_types::collection_types::Table;
use sui_types::dynamic_field::Field;
use sui_types::object::Object;

use crate::models::world::core::shared::{
    object_owner_id, MoveComponent, MoveComponentKey, MoveVecSet,
};
use crate::schema::{creation_layout_modules, creation_layout_sections, creation_layouts};

#[derive(Deserialize)]
pub struct MoveLayout {
    pub section_ids: MoveVecSet<u64>,
    pub sections: Table,
    pub module_to_section: Table,
}

#[derive(Deserialize)]
pub struct MoveSection {
    pub module_ids: MoveVecSet<u64>,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = creation_layouts)]
pub struct StoredCreationLayout {
    pub id: String,
    pub entity_id: String,
    pub component_id: BigDecimal,
    pub version: i64,
    pub section_ids: Vec<BigDecimal>,
    pub sections_table_id: String,
    pub module_to_section_table_id: String,
    pub checkpoint_updated: i64,
}

impl StoredCreationLayout {
    pub fn from_field(
        obj: &Object,
        field: &Field<MoveComponentKey, MoveComponent<MoveLayout>>,
        checkpoint_updated: i64,
    ) -> anyhow::Result<Self> {
        let entity_id = object_owner_id(obj)?;

        Ok(Self {
            id: obj.id().to_canonical_string(true),
            entity_id,
            component_id: BigDecimal::from(field.name.0),
            version: field.value.version as i64,
            section_ids: field
                .value
                .inner
                .section_ids
                .contents
                .iter()
                .copied()
                .map(BigDecimal::from)
                .collect(),
            sections_table_id: field.value.inner.sections.id.to_canonical_string(true),
            module_to_section_table_id: field
                .value
                .inner
                .module_to_section
                .id
                .to_canonical_string(true),
            checkpoint_updated,
        })
    }
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = creation_layout_sections)]
pub struct StoredCreationLayoutSection {
    pub table_id: String,
    pub entity_id: String,
    pub section_id: BigDecimal,
    pub module_ids: Vec<BigDecimal>,
    pub entry_object_id: String,
    pub checkpoint_updated: i64,
}

impl StoredCreationLayoutSection {
    pub fn from_object(
        obj: &Object,
        table_id: String,
        entity_id: String,
        checkpoint_updated: i64,
    ) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let entry: Field<u64, MoveSection> = bcs::from_bytes(move_obj.contents())
            .context("Failed to deserialize Layout section table entry")?;

        Ok(Self {
            table_id,
            entity_id,
            section_id: BigDecimal::from(entry.name),
            module_ids: entry
                .value
                .module_ids
                .contents
                .into_iter()
                .map(BigDecimal::from)
                .collect(),
            entry_object_id: obj.id().to_canonical_string(true),
            checkpoint_updated,
        })
    }
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = creation_layout_modules)]
pub struct StoredCreationLayoutModule {
    pub table_id: String,
    pub entity_id: String,
    pub module_id: BigDecimal,
    pub section_id: BigDecimal,
    pub entry_object_id: String,
    pub checkpoint_updated: i64,
}

impl StoredCreationLayoutModule {
    pub fn from_object(
        obj: &Object,
        table_id: String,
        entity_id: String,
        checkpoint_updated: i64,
    ) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let entry: Field<u64, u64> = bcs::from_bytes(move_obj.contents())
            .context("Failed to deserialize Layout module_to_section table entry")?;

        Ok(Self {
            table_id,
            entity_id,
            module_id: BigDecimal::from(entry.name),
            section_id: BigDecimal::from(entry.value),
            entry_object_id: obj.id().to_canonical_string(true),
            checkpoint_updated,
        })
    }
}
