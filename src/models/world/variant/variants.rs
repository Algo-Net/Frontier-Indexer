use anyhow::Context;
use bigdecimal::BigDecimal;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use strum_macros::{AsRefStr, Display, EnumString};
use sui_indexer_alt_framework::FieldCount;
use sui_sdk_types::Address;
use sui_types::collection_types::VecMap;
use sui_types::object::Object;

use crate::schema::{variant_properties, variants};

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct MoveVariantKey {
    pub tenant: String,
    pub type_id: u64,
    pub variant_id: u64,
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, Display, EnumString, AsRefStr)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
#[repr(u8)]
pub enum MoveQuantityKind {
    Units = 0,
    Mass = 1,
}

#[derive(Deserialize, Debug, Clone)]
pub struct MoveValue {
    pub magnitude: u128,
    pub negative: bool,
}

#[derive(Deserialize)]
pub struct MoveVariant {
    pub id: Address,
    pub key: MoveVariantKey,
    pub decimals: u8,
    pub unit_volume: u64,
    pub values: VecMap<u32, MoveValue>,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = variant_properties)]
pub struct StoredVariantProperty {
    pub variant_object_id: String,
    pub property_id: i32,
    pub magnitude: BigDecimal,
    pub negative: bool,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = variants)]
pub struct StoredVariant {
    pub id: String,
    pub tenant: String,
    pub type_id: i64,
    pub variant_id: BigDecimal,
    pub decimals: i16,
    pub quantity_kind: String,
    pub unit_volume: i64,
    #[diesel(skip_insertion)]
    pub properties: Vec<StoredVariantProperty>,
}

impl StoredVariant {
    pub fn from_object(obj: &Object) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let variant: MoveVariant = bcs::from_bytes(move_obj.contents())
            .context("Failed to deserialize Variant object")?;

        let id = variant.id.to_hex();
        let quantity_kind = if variant.decimals == 9 {
            MoveQuantityKind::Mass.as_ref().to_string()
        } else {
            MoveQuantityKind::Units.as_ref().to_string()
        };

        let properties = variant
            .values
            .contents
            .into_iter()
            .map(|entry| StoredVariantProperty {
                variant_object_id: id.clone(),
                property_id: entry.key as i32,
                magnitude: BigDecimal::from(entry.value.magnitude),
                negative: entry.value.negative,
            })
            .collect();

        Ok(Self {
            id,
            tenant: variant.key.tenant,
            type_id: variant.key.type_id as i64,
            variant_id: BigDecimal::from(variant.key.variant_id),
            decimals: variant.decimals as i16,
            quantity_kind,
            unit_volume: variant.unit_volume as i64,
            properties,
        })
    }
}
