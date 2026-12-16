use async_trait::async_trait;
use bigdecimal::BigDecimal;
use diesel::prelude::*;
use diesel::query_dsl::methods::FilterDsl;
use diesel::upsert::excluded;
use diesel_async::{AsyncConnection, RunQueryDsl};
use serde::Serialize;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::Arc;

use sui_indexer_alt_framework::pipeline::Processor;
use sui_indexer_alt_framework::pipeline::sequential::Handler;
use sui_indexer_alt_framework::postgres::{Connection, Db};
use sui_indexer_alt_framework::types::full_checkpoint_content::Checkpoint;
use sui_pg_db::FieldCount;
use sui_types::effects::{IDOperation, TransactionEffectsAPI};
use sui_types::object::Object;
use sui_types::storage::ObjectKey;

use crate::AppContext;
use crate::handlers::Emitter;
use crate::handlers::world::is_newer;
use crate::models::world::StoredPowerGrid;
use crate::transports::Transport;

pub struct PowerGridHandler {
    ctx: AppContext,
    emitter: Arc<Emitter<PowerGridAction>>,
}

impl PowerGridHandler {
    pub fn new(ctx: &AppContext, transports: Vec<Arc<dyn Transport<PowerGridAction>>>) -> Self {
        let emitter = Emitter::new(transports);

        Self {
            ctx: ctx.clone(),
            emitter: Arc::new(emitter),
        }
    }

    fn is_power_grid(&self, obj: &Object) -> bool {
        self.ctx
            .is_world_component(obj, "power_grid", "PowerGrid")
    }
}

#[derive(Serialize, Clone, FieldCount)]
pub enum PowerGridAction {
    Upsert {
        data: StoredPowerGrid,
        object_version: u64,
    },
    Delete {
        id: String,
        checkpoint_updated: i64,
        object_version: u64,
    },
}

impl PowerGridAction {
    fn key(&self) -> &str {
        match self {
            Self::Upsert { data, .. } => &data.id,
            Self::Delete { id, .. } => id,
        }
    }

    fn version_tuple(&self) -> (i64, u64) {
        match self {
            Self::Upsert {
                data,
                object_version,
            } => (data.checkpoint_updated, *object_version),
            Self::Delete {
                checkpoint_updated,
                object_version,
                ..
            } => (*checkpoint_updated, *object_version),
        }
    }
}

#[async_trait]
impl Processor for PowerGridHandler {
    const NAME: &'static str = "power_grids";
    type Value = PowerGridAction;

    async fn process(&self, checkpoint: &Arc<Checkpoint>) -> anyhow::Result<Vec<Self::Value>> {
        let mut results = vec![];
        let checkpoint_updated = checkpoint.summary.sequence_number as i64;

        for tx in &checkpoint.transactions {
            if !self.ctx.is_indexed_tx(tx, &checkpoint.object_set) {
                continue;
            }

            for change in &tx.effects.object_changes() {
                let object_id = change.id;

                match change.id_operation {
                    IDOperation::Created | IDOperation::None => {
                        let Some(version) = change.output_version else {
                            continue;
                        };
                        let Some(obj) = checkpoint.object_set.get(&ObjectKey(object_id, version))
                        else {
                            continue;
                        };

                        if self.is_power_grid(obj) {
                            let data = StoredPowerGrid::from_object(obj, checkpoint_updated)?;
                            results.push(PowerGridAction::Upsert {
                                data,
                                object_version: version.value(),
                            });
                        }
                    }
                    IDOperation::Deleted => {
                        let Some(version) = change.input_version else {
                            continue;
                        };
                        let Some(obj) = checkpoint.object_set.get(&ObjectKey(object_id, version))
                        else {
                            continue;
                        };

                        if self.is_power_grid(obj) {
                            results.push(PowerGridAction::Delete {
                                id: object_id.to_canonical_string(true),
                                checkpoint_updated,
                                object_version: version.value(),
                            });
                        }
                    }
                }
            }
        }

        Ok(results)
    }
}

#[async_trait]
impl Handler for PowerGridHandler {
    type Store = Db;
    type Batch = HashMap<String, Self::Value>;

    fn batch(&self, batch: &mut Self::Batch, values: std::vec::IntoIter<Self::Value>) {
        for value in values {
            match batch.entry(value.key().to_string()) {
                Entry::Occupied(mut entry) => {
                    if is_newer(value.version_tuple(), entry.get().version_tuple()) {
                        entry.insert(value);
                    }
                }
                Entry::Vacant(entry) => {
                    entry.insert(value);
                }
            }
        }
    }

    async fn commit<'a>(
        &self,
        batch: &Self::Batch,
        conn: &mut Connection<'a>,
    ) -> anyhow::Result<usize> {
        use crate::schema::{
            power_grid_fuel_bays, power_grid_generators, power_grid_modules,
            power_grid_stashed_fuels, power_grids,
        };

        let mut to_upsert: Vec<&StoredPowerGrid> = vec![];
        let mut to_delete: Vec<String> = vec![];

        for action in batch.values() {
            match action {
                PowerGridAction::Upsert { data, .. } => to_upsert.push(data),
                PowerGridAction::Delete { id, .. } => to_delete.push(id.clone()),
            }
        }

        conn.transaction::<_, anyhow::Error, _>(async |conn| {
            if !to_upsert.is_empty() {
                diesel::insert_into(power_grids::table)
                    .values(to_upsert.clone())
                    .on_conflict(power_grids::id)
                    .do_update()
                    .set((
                        power_grids::entity_id.eq(excluded(power_grids::entity_id)),
                        power_grids::component_id.eq(excluded(power_grids::component_id)),
                        power_grids::version.eq(excluded(power_grids::version)),
                        power_grids::on_at_last_settled
                            .eq(excluded(power_grids::on_at_last_settled)),
                        power_grids::last_settled_ms.eq(excluded(power_grids::last_settled_ms)),
                        power_grids::checkpoint_updated
                            .eq(excluded(power_grids::checkpoint_updated)),
                    ))
                    .filter(
                        power_grids::checkpoint_updated
                            .le(excluded(power_grids::checkpoint_updated)),
                    )
                    .execute(conn)
                    .await?;

                for grid in &to_upsert {
                    let mod_keys: Vec<BigDecimal> =
                        grid.modules.iter().map(|m| m.module_id.clone()).collect();
                    if !grid.modules.is_empty() {
                        diesel::insert_into(power_grid_modules::table)
                            .values(&grid.modules)
                            .on_conflict((
                                power_grid_modules::grid_id,
                                power_grid_modules::module_id,
                            ))
                            .do_update()
                            .set((
                                power_grid_modules::entity_id
                                    .eq(excluded(power_grid_modules::entity_id)),
                                power_grid_modules::power_req
                                    .eq(excluded(power_grid_modules::power_req)),
                                power_grid_modules::draw_kind
                                    .eq(excluded(power_grid_modules::draw_kind)),
                                power_grid_modules::priority
                                    .eq(excluded(power_grid_modules::priority)),
                                power_grid_modules::line_loss
                                    .eq(excluded(power_grid_modules::line_loss)),
                                power_grid_modules::desired_online
                                    .eq(excluded(power_grid_modules::desired_online)),
                                power_grid_modules::active_draw_at_last_settled
                                    .eq(excluded(power_grid_modules::active_draw_at_last_settled)),
                                power_grid_modules::checkpoint_updated
                                    .eq(excluded(power_grid_modules::checkpoint_updated)),
                            ))
                            .filter(
                                power_grid_modules::checkpoint_updated
                                    .le(excluded(power_grid_modules::checkpoint_updated)),
                            )
                            .execute(conn)
                            .await?;
                    }
                    diesel::delete(power_grid_modules::table)
                        .filter(power_grid_modules::grid_id.eq(&grid.id))
                        .filter(power_grid_modules::module_id.ne_all(&mod_keys))
                        .filter(power_grid_modules::checkpoint_updated.le(grid.checkpoint_updated))
                        .execute(conn)
                        .await?;

                    let gen_keys: Vec<BigDecimal> = grid
                        .generators
                        .iter()
                        .map(|g| g.generator_id.clone())
                        .collect();
                    if !grid.generators.is_empty() {
                        diesel::insert_into(power_grid_generators::table)
                            .values(&grid.generators)
                            .on_conflict((
                                power_grid_generators::grid_id,
                                power_grid_generators::generator_id,
                            ))
                            .do_update()
                            .set((
                                power_grid_generators::entity_id
                                    .eq(excluded(power_grid_generators::entity_id)),
                                power_grid_generators::fuel_type
                                    .eq(excluded(power_grid_generators::fuel_type)),
                                power_grid_generators::selectable_fuel_types
                                    .eq(excluded(power_grid_generators::selectable_fuel_types)),
                                power_grid_generators::max_output_mw
                                    .eq(excluded(power_grid_generators::max_output_mw)),
                                power_grid_generators::impulse_limit
                                    .eq(excluded(power_grid_generators::impulse_limit)),
                                power_grid_generators::volatility_limit
                                    .eq(excluded(power_grid_generators::volatility_limit)),
                                power_grid_generators::online
                                    .eq(excluded(power_grid_generators::online)),
                                power_grid_generators::checkpoint_updated
                                    .eq(excluded(power_grid_generators::checkpoint_updated)),
                            ))
                            .filter(
                                power_grid_generators::checkpoint_updated
                                    .le(excluded(power_grid_generators::checkpoint_updated)),
                            )
                            .execute(conn)
                            .await?;
                    }
                    diesel::delete(power_grid_generators::table)
                        .filter(power_grid_generators::grid_id.eq(&grid.id))
                        .filter(power_grid_generators::generator_id.ne_all(&gen_keys))
                        .filter(
                            power_grid_generators::checkpoint_updated.le(grid.checkpoint_updated),
                        )
                        .execute(conn)
                        .await?;

                    let bay_keys: Vec<BigDecimal> = grid
                        .fuel_bays
                        .iter()
                        .map(|b| b.fuel_bay_id.clone())
                        .collect();
                    if !grid.fuel_bays.is_empty() {
                        diesel::insert_into(power_grid_fuel_bays::table)
                            .values(&grid.fuel_bays)
                            .on_conflict((
                                power_grid_fuel_bays::grid_id,
                                power_grid_fuel_bays::fuel_bay_id,
                            ))
                            .do_update()
                            .set((
                                power_grid_fuel_bays::entity_id
                                    .eq(excluded(power_grid_fuel_bays::entity_id)),
                                power_grid_fuel_bays::capacity
                                    .eq(excluded(power_grid_fuel_bays::capacity)),
                                power_grid_fuel_bays::containment_rating
                                    .eq(excluded(power_grid_fuel_bays::containment_rating)),
                                power_grid_fuel_bays::online
                                    .eq(excluded(power_grid_fuel_bays::online)),
                                power_grid_fuel_bays::fuel_type
                                    .eq(excluded(power_grid_fuel_bays::fuel_type)),
                                power_grid_fuel_bays::fuel_quantity
                                    .eq(excluded(power_grid_fuel_bays::fuel_quantity)),
                                power_grid_fuel_bays::fuel_impulse
                                    .eq(excluded(power_grid_fuel_bays::fuel_impulse)),
                                power_grid_fuel_bays::fuel_containment_burden
                                    .eq(excluded(power_grid_fuel_bays::fuel_containment_burden)),
                                power_grid_fuel_bays::fuel_volatility
                                    .eq(excluded(power_grid_fuel_bays::fuel_volatility)),
                                power_grid_fuel_bays::fuel_thermal_inefficiency
                                    .eq(excluded(power_grid_fuel_bays::fuel_thermal_inefficiency)),
                                power_grid_fuel_bays::fuel_unit_volume
                                    .eq(excluded(power_grid_fuel_bays::fuel_unit_volume)),
                                power_grid_fuel_bays::checkpoint_updated
                                    .eq(excluded(power_grid_fuel_bays::checkpoint_updated)),
                            ))
                            .filter(
                                power_grid_fuel_bays::checkpoint_updated
                                    .le(excluded(power_grid_fuel_bays::checkpoint_updated)),
                            )
                            .execute(conn)
                            .await?;
                    }
                    diesel::delete(power_grid_fuel_bays::table)
                        .filter(power_grid_fuel_bays::grid_id.eq(&grid.id))
                        .filter(power_grid_fuel_bays::fuel_bay_id.ne_all(&bay_keys))
                        .filter(
                            power_grid_fuel_bays::checkpoint_updated.le(grid.checkpoint_updated),
                        )
                        .execute(conn)
                        .await?;

                    let stash_keys: Vec<BigDecimal> = grid
                        .stashed_fuels
                        .iter()
                        .map(|s| s.fuel_bay_id.clone())
                        .collect();
                    if !grid.stashed_fuels.is_empty() {
                        diesel::insert_into(power_grid_stashed_fuels::table)
                            .values(&grid.stashed_fuels)
                            .on_conflict((
                                power_grid_stashed_fuels::grid_id,
                                power_grid_stashed_fuels::fuel_bay_id,
                            ))
                            .do_update()
                            .set((
                                power_grid_stashed_fuels::entity_id
                                    .eq(excluded(power_grid_stashed_fuels::entity_id)),
                                power_grid_stashed_fuels::fuel_type
                                    .eq(excluded(power_grid_stashed_fuels::fuel_type)),
                                power_grid_stashed_fuels::quantity
                                    .eq(excluded(power_grid_stashed_fuels::quantity)),
                                power_grid_stashed_fuels::impulse
                                    .eq(excluded(power_grid_stashed_fuels::impulse)),
                                power_grid_stashed_fuels::containment_burden
                                    .eq(excluded(power_grid_stashed_fuels::containment_burden)),
                                power_grid_stashed_fuels::volatility
                                    .eq(excluded(power_grid_stashed_fuels::volatility)),
                                power_grid_stashed_fuels::thermal_inefficiency
                                    .eq(excluded(power_grid_stashed_fuels::thermal_inefficiency)),
                                power_grid_stashed_fuels::unit_volume
                                    .eq(excluded(power_grid_stashed_fuels::unit_volume)),
                                power_grid_stashed_fuels::checkpoint_updated
                                    .eq(excluded(power_grid_stashed_fuels::checkpoint_updated)),
                            ))
                            .filter(
                                power_grid_stashed_fuels::checkpoint_updated
                                    .le(excluded(power_grid_stashed_fuels::checkpoint_updated)),
                            )
                            .execute(conn)
                            .await?;
                    }
                    diesel::delete(power_grid_stashed_fuels::table)
                        .filter(power_grid_stashed_fuels::grid_id.eq(&grid.id))
                        .filter(power_grid_stashed_fuels::fuel_bay_id.ne_all(&stash_keys))
                        .filter(
                            power_grid_stashed_fuels::checkpoint_updated
                                .le(grid.checkpoint_updated),
                        )
                        .execute(conn)
                        .await?;
                }
            }

            if !to_delete.is_empty() {
                diesel::delete(power_grid_modules::table)
                    .filter(power_grid_modules::grid_id.eq_any(&to_delete))
                    .execute(conn)
                    .await?;
                diesel::delete(power_grid_generators::table)
                    .filter(power_grid_generators::grid_id.eq_any(&to_delete))
                    .execute(conn)
                    .await?;
                diesel::delete(power_grid_fuel_bays::table)
                    .filter(power_grid_fuel_bays::grid_id.eq_any(&to_delete))
                    .execute(conn)
                    .await?;
                diesel::delete(power_grid_stashed_fuels::table)
                    .filter(power_grid_stashed_fuels::grid_id.eq_any(&to_delete))
                    .execute(conn)
                    .await?;
                diesel::delete(power_grids::table)
                    .filter(power_grids::id.eq_any(&to_delete))
                    .execute(conn)
                    .await?;
            }

            Ok(())
        })
        .await?;

        Ok(batch.len())
    }

    async fn post_commit(&self, batch: &Self::Batch) {
        self.emitter.dispatch(Self::NAME, batch);
    }
}
