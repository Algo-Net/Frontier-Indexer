use anyhow::Context;
use bigdecimal::BigDecimal;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use strum_macros::{AsRefStr, Display, EnumString};
use sui_indexer_alt_framework::FieldCount;
use sui_types::collection_types::VecMap;
use sui_types::dynamic_field::Field;
use sui_types::object::Object;

use crate::models::world::core::shared::{object_owner_id, MoveComponent, MoveComponentKey};
use crate::schema::{
    power_grid_fuel_bays, power_grid_generators, power_grid_modules, power_grid_stashed_fuels,
    power_grids,
};

#[derive(Deserialize, Serialize, Debug, Clone, Copy, Display, EnumString, AsRefStr)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
#[repr(u8)]
pub enum MoveDrawKind {
    Firm = 0,
    Elastic = 1,
}

#[derive(Deserialize)]
pub struct MoveModulePowerSpec {
    pub power_req: u64,
    pub draw_kind: MoveDrawKind,
    pub priority: u64,
    pub line_loss: u64,
}

#[derive(Deserialize)]
pub struct MoveModuleState {
    pub module_spec: MoveModulePowerSpec,
    pub desired_online: bool,
    pub active_draw_at_last_settled: u64,
}

#[derive(Deserialize)]
pub struct MoveGeneratorState {
    pub fuel_type: u64,
    pub selectable_fuel_types: Vec<u64>,
    pub max_output_mw: u64,
    pub impulse_limit: u64,
    pub volatility_limit: u64,
    pub online: bool,
}

#[derive(Deserialize)]
pub struct MoveFuel {
    pub fuel_type: Option<u64>,
    pub quantity: u64,
    pub impulse: u64,
    pub containment_burden: u64,
    pub volatility: u64,
    pub thermal_inefficiency: u64,
    pub unit_volume: u64,
}

#[derive(Deserialize)]
pub struct MoveFuelBayState {
    pub capacity: u64,
    pub containment_rating: u64,
    pub online: bool,
    pub fuel: MoveFuel,
}

#[derive(Deserialize)]
pub struct MovePowerGrid {
    pub on_at_last_settled: bool,
    pub last_settled_ms: u64,
    pub modules: VecMap<u64, MoveModuleState>,
    pub generators: VecMap<u64, MoveGeneratorState>,
    pub bays: VecMap<u64, MoveFuelBayState>,
    pub stashed: VecMap<u64, MoveFuel>,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = power_grid_modules)]
pub struct StoredPowerGridModule {
    pub grid_id: String,
    pub entity_id: String,
    pub module_id: BigDecimal,
    pub power_req: i64,
    pub draw_kind: String,
    pub priority: i64,
    pub line_loss: i64,
    pub desired_online: bool,
    pub active_draw_at_last_settled: i64,
    pub checkpoint_updated: i64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = power_grid_generators)]
pub struct StoredPowerGridGenerator {
    pub grid_id: String,
    pub entity_id: String,
    pub generator_id: BigDecimal,
    pub fuel_type: i64,
    pub selectable_fuel_types: Vec<i64>,
    pub max_output_mw: i64,
    pub impulse_limit: i64,
    pub volatility_limit: i64,
    pub online: bool,
    pub checkpoint_updated: i64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = power_grid_fuel_bays)]
pub struct StoredPowerGridFuelBay {
    pub grid_id: String,
    pub entity_id: String,
    pub fuel_bay_id: BigDecimal,
    pub capacity: i64,
    pub containment_rating: i64,
    pub online: bool,
    pub fuel_type: Option<i64>,
    pub fuel_quantity: i64,
    pub fuel_impulse: i64,
    pub fuel_containment_burden: i64,
    pub fuel_volatility: i64,
    pub fuel_thermal_inefficiency: i64,
    pub fuel_unit_volume: i64,
    pub checkpoint_updated: i64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = power_grid_stashed_fuels)]
pub struct StoredPowerGridStashedFuel {
    pub grid_id: String,
    pub entity_id: String,
    pub fuel_bay_id: BigDecimal,
    pub fuel_type: Option<i64>,
    pub quantity: i64,
    pub impulse: i64,
    pub containment_burden: i64,
    pub volatility: i64,
    pub thermal_inefficiency: i64,
    pub unit_volume: i64,
    pub checkpoint_updated: i64,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = power_grids)]
pub struct StoredPowerGrid {
    pub id: String,
    pub entity_id: String,
    pub component_id: BigDecimal,
    pub version: i64,
    pub on_at_last_settled: bool,
    pub last_settled_ms: i64,
    pub checkpoint_updated: i64,
    #[diesel(skip_insertion)]
    pub modules: Vec<StoredPowerGridModule>,
    #[diesel(skip_insertion)]
    pub generators: Vec<StoredPowerGridGenerator>,
    #[diesel(skip_insertion)]
    pub fuel_bays: Vec<StoredPowerGridFuelBay>,
    #[diesel(skip_insertion)]
    pub stashed_fuels: Vec<StoredPowerGridStashedFuel>,
}

impl StoredPowerGrid {
    pub fn from_object(obj: &Object, checkpoint_updated: i64) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let field: Field<MoveComponentKey, MoveComponent<MovePowerGrid>> =
            bcs::from_bytes(move_obj.contents())
                .context("Failed to deserialize PowerGrid component")?;

        let grid_id = obj.id().to_canonical_string(true);
        let entity_id = object_owner_id(obj)?;
        let grid = field.value.inner;

        let modules = grid
            .modules
            .contents
            .into_iter()
            .map(|e| StoredPowerGridModule {
                grid_id: grid_id.clone(),
                entity_id: entity_id.clone(),
                module_id: BigDecimal::from(e.key),
                power_req: e.value.module_spec.power_req as i64,
                draw_kind: e.value.module_spec.draw_kind.as_ref().to_string(),
                priority: e.value.module_spec.priority as i64,
                line_loss: e.value.module_spec.line_loss as i64,
                desired_online: e.value.desired_online,
                active_draw_at_last_settled: e.value.active_draw_at_last_settled as i64,
                checkpoint_updated,
            })
            .collect();

        let generators = grid
            .generators
            .contents
            .into_iter()
            .map(|e| StoredPowerGridGenerator {
                grid_id: grid_id.clone(),
                entity_id: entity_id.clone(),
                generator_id: BigDecimal::from(e.key),
                fuel_type: e.value.fuel_type as i64,
                selectable_fuel_types: e
                    .value
                    .selectable_fuel_types
                    .into_iter()
                    .map(|v| v as i64)
                    .collect(),
                max_output_mw: e.value.max_output_mw as i64,
                impulse_limit: e.value.impulse_limit as i64,
                volatility_limit: e.value.volatility_limit as i64,
                online: e.value.online,
                checkpoint_updated,
            })
            .collect();

        let fuel_bays = grid
            .bays
            .contents
            .into_iter()
            .map(|e| StoredPowerGridFuelBay {
                grid_id: grid_id.clone(),
                entity_id: entity_id.clone(),
                fuel_bay_id: BigDecimal::from(e.key),
                capacity: e.value.capacity as i64,
                containment_rating: e.value.containment_rating as i64,
                online: e.value.online,
                fuel_type: e.value.fuel.fuel_type.map(|v| v as i64),
                fuel_quantity: e.value.fuel.quantity as i64,
                fuel_impulse: e.value.fuel.impulse as i64,
                fuel_containment_burden: e.value.fuel.containment_burden as i64,
                fuel_volatility: e.value.fuel.volatility as i64,
                fuel_thermal_inefficiency: e.value.fuel.thermal_inefficiency as i64,
                fuel_unit_volume: e.value.fuel.unit_volume as i64,
                checkpoint_updated,
            })
            .collect();

        let stashed_fuels = grid
            .stashed
            .contents
            .into_iter()
            .map(|e| StoredPowerGridStashedFuel {
                grid_id: grid_id.clone(),
                entity_id: entity_id.clone(),
                fuel_bay_id: BigDecimal::from(e.key),
                fuel_type: e.value.fuel_type.map(|v| v as i64),
                quantity: e.value.quantity as i64,
                impulse: e.value.impulse as i64,
                containment_burden: e.value.containment_burden as i64,
                volatility: e.value.volatility as i64,
                thermal_inefficiency: e.value.thermal_inefficiency as i64,
                unit_volume: e.value.unit_volume as i64,
                checkpoint_updated,
            })
            .collect();

        Ok(Self {
            id: grid_id,
            entity_id,
            component_id: BigDecimal::from(field.name.0),
            version: field.value.version as i64,
            on_at_last_settled: grid.on_at_last_settled,
            last_settled_ms: grid.last_settled_ms as i64,
            checkpoint_updated,
            modules,
            generators,
            fuel_bays,
            stashed_fuels,
        })
    }
}
