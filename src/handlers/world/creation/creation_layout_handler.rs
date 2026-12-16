use anyhow::Context;
use async_trait::async_trait;
use diesel::prelude::*;
use diesel::query_dsl::methods::FilterDsl;
use diesel::upsert::excluded;
use diesel_async::{AsyncConnection, RunQueryDsl};
use move_core_types::account_address::AccountAddress;
use serde::Serialize;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::str::FromStr;
use std::sync::Arc;

use sui_indexer_alt_framework::pipeline::Processor;
use sui_indexer_alt_framework::pipeline::sequential::Handler;
use sui_indexer_alt_framework::postgres::{Connection, Db};
use sui_indexer_alt_framework::types::full_checkpoint_content::Checkpoint;
use sui_pg_db::FieldCount;
use sui_types::TypeTag;
use sui_types::dynamic_field::Field;
use sui_types::effects::{IDOperation, TransactionEffectsAPI};
use sui_types::object::{Object, Owner};
use sui_types::storage::ObjectKey;

use crate::AppContext;
use crate::handlers::Emitter;
use crate::handlers::world::is_newer;
use crate::models::system::StoredTableRecord;
use crate::models::world::core::shared::{MoveComponent, MoveComponentKey};
use crate::models::world::{
    MoveLayout, StoredCreationLayout, StoredCreationLayoutModule, StoredCreationLayoutSection,
};
use crate::transports::Transport;

pub struct CreationLayoutHandler {
    ctx: AppContext,
    emitter: Arc<Emitter<CreationLayoutAction>>,
}

impl CreationLayoutHandler {
    pub fn new(
        ctx: &AppContext,
        transports: Vec<Arc<dyn Transport<CreationLayoutAction>>>,
    ) -> Self {
        let emitter = Emitter::new(transports);

        Self {
            ctx: ctx.clone(),
            emitter: Arc::new(emitter),
        }
    }

    fn is_layout(&self, obj: &Object) -> bool {
        self.ctx.is_world_component(obj, "layout", "Layout")
    }

    fn match_section_entry(
        &self,
        obj: &Object,
        table_updates: &HashMap<String, Arc<StoredTableRecord>>,
    ) -> Option<Arc<StoredTableRecord>> {
        let move_type = obj.type_()?;
        if !move_type.is_dynamic_field() || move_type.type_params().len() != 2 {
            return None;
        }
        if !matches!(move_type.type_params()[0].as_ref(), TypeTag::U64) {
            return None;
        }
        if !self
            .ctx
            .is_world_struct(move_type.type_params()[1].as_ref(), "layout", "Section")
        {
            return None;
        }
        let Owner::ObjectOwner(owner_addr) = obj.owner else {
            return None;
        };
        let owner_id = owner_addr.to_string();

        let table = table_updates
            .get(&owner_id)
            .cloned()
            .or_else(|| self.ctx.tables.get_record(&owner_id))?;

        let package_id = AccountAddress::from_str(&table.package_id).ok()?;
        if table.module_name == "layout"
            && table.struct_name == "Layout"
            && table.field_name == "sections"
            && self.ctx.world_packages.contains(&package_id)
        {
            Some(table)
        } else {
            None
        }
    }

    fn match_module_entry(
        &self,
        obj: &Object,
        table_updates: &HashMap<String, Arc<StoredTableRecord>>,
    ) -> Option<Arc<StoredTableRecord>> {
        let move_type = obj.type_()?;
        if !move_type.is_dynamic_field() || move_type.type_params().len() != 2 {
            return None;
        }
        if !matches!(move_type.type_params()[0].as_ref(), TypeTag::U64)
            || !matches!(move_type.type_params()[1].as_ref(), TypeTag::U64)
        {
            return None;
        }
        let Owner::ObjectOwner(owner_addr) = obj.owner else {
            return None;
        };
        let owner_id = owner_addr.to_string();

        let table = table_updates
            .get(&owner_id)
            .cloned()
            .or_else(|| self.ctx.tables.get_record(&owner_id))?;

        let package_id = AccountAddress::from_str(&table.package_id).ok()?;
        if table.module_name == "layout"
            && table.struct_name == "Layout"
            && table.field_name == "module_to_section"
            && self.ctx.world_packages.contains(&package_id)
        {
            Some(table)
        } else {
            None
        }
    }
}

#[derive(Serialize, Clone, FieldCount)]
pub enum CreationLayoutAction {
    Register(StoredTableRecord),
    UpsertLayout {
        data: StoredCreationLayout,
        object_version: u64,
    },
    DeleteLayout {
        id: String,
        checkpoint_updated: i64,
        object_version: u64,
    },
    UpsertSection {
        data: StoredCreationLayoutSection,
        object_version: u64,
    },
    DeleteSection {
        id: String,
        checkpoint_updated: i64,
        object_version: u64,
    },
    UpsertModule {
        data: StoredCreationLayoutModule,
        object_version: u64,
    },
    DeleteModule {
        id: String,
        checkpoint_updated: i64,
        object_version: u64,
    },
}

impl CreationLayoutAction {
    fn key(&self) -> String {
        match self {
            Self::Register(table) => format!("reg:{}", table.table_id),
            Self::UpsertLayout { data, .. } => format!("lay:{}", data.id),
            Self::DeleteLayout { id, .. } => format!("lay:{}", id),
            Self::UpsertSection { data, .. } => format!("sec:{}", data.entry_object_id),
            Self::DeleteSection { id, .. } => format!("sec:{}", id),
            Self::UpsertModule { data, .. } => format!("mod:{}", data.entry_object_id),
            Self::DeleteModule { id, .. } => format!("mod:{}", id),
        }
    }

    fn version_tuple(&self) -> (i64, u64) {
        match self {
            Self::Register(table) => (table.checkpoint_updated, 0),
            Self::UpsertLayout {
                data,
                object_version,
            } => (data.checkpoint_updated, *object_version),
            Self::DeleteLayout {
                checkpoint_updated,
                object_version,
                ..
            } => (*checkpoint_updated, *object_version),
            Self::UpsertSection {
                data,
                object_version,
            } => (data.checkpoint_updated, *object_version),
            Self::DeleteSection {
                checkpoint_updated,
                object_version,
                ..
            } => (*checkpoint_updated, *object_version),
            Self::UpsertModule {
                data,
                object_version,
            } => (data.checkpoint_updated, *object_version),
            Self::DeleteModule {
                checkpoint_updated,
                object_version,
                ..
            } => (*checkpoint_updated, *object_version),
        }
    }
}

#[async_trait]
impl Processor for CreationLayoutHandler {
    const NAME: &'static str = "creation_layouts";
    type Value = CreationLayoutAction;

    async fn process(&self, checkpoint: &Arc<Checkpoint>) -> anyhow::Result<Vec<Self::Value>> {
        let mut results = vec![];
        let checkpoint_updated = checkpoint.summary.sequence_number as i64;
        let mut table_updates: HashMap<String, Arc<StoredTableRecord>> = HashMap::new();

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

                        if self.is_layout(obj) {
                            let move_obj = obj
                                .data
                                .try_as_move()
                                .context("Object is not a Move object")?;
                            let field: Field<MoveComponentKey, MoveComponent<MoveLayout>> =
                                bcs::from_bytes(move_obj.contents())
                                    .context("Failed to deserialize Layout component")?;

                            let layout =
                                StoredCreationLayout::from_field(obj, &field, checkpoint_updated)?;

                            let type_params = move_obj.type_().type_params();
                            let inner_tag = match type_params[1].as_ref() {
                                TypeTag::Struct(comp_tag) => match comp_tag.type_params.get(0) {
                                    Some(TypeTag::Struct(layout_tag)) => layout_tag,
                                    _ => anyhow::bail!("Missing inner Layout StructTag"),
                                },
                                _ => anyhow::bail!("Missing Component StructTag"),
                            };
                            let pkg_id = inner_tag.address.to_canonical_string(true);

                            let sections_rec = StoredTableRecord {
                                table_id: layout.sections_table_id.clone(),
                                parent_id: layout.entity_id.clone(),
                                package_id: pkg_id.clone(),
                                module_name: "layout".to_string(),
                                struct_name: "Layout".to_string(),
                                field_name: "sections".to_string(),
                                key_type: TypeTag::U64.to_string(),
                                value_type: format!("{}::layout::Section", pkg_id),
                                checkpoint_updated,
                            };
                            let modules_rec = StoredTableRecord {
                                table_id: layout.module_to_section_table_id.clone(),
                                parent_id: layout.entity_id.clone(),
                                package_id: pkg_id,
                                module_name: "layout".to_string(),
                                struct_name: "Layout".to_string(),
                                field_name: "module_to_section".to_string(),
                                key_type: TypeTag::U64.to_string(),
                                value_type: TypeTag::U64.to_string(),
                                checkpoint_updated,
                            };

                            table_updates.insert(
                                sections_rec.table_id.clone(),
                                Arc::new(sections_rec.clone()),
                            );
                            table_updates.insert(
                                modules_rec.table_id.clone(),
                                Arc::new(modules_rec.clone()),
                            );
                            results.push(CreationLayoutAction::Register(sections_rec));
                            results.push(CreationLayoutAction::Register(modules_rec));
                            results.push(CreationLayoutAction::UpsertLayout {
                                data: layout,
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

                        if self.is_layout(obj) {
                            results.push(CreationLayoutAction::DeleteLayout {
                                id: object_id.to_canonical_string(true),
                                checkpoint_updated,
                                object_version: version.value(),
                            });
                        }
                    }
                }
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

                        if let Some(table) = self.match_section_entry(obj, &table_updates) {
                            let data = StoredCreationLayoutSection::from_object(
                                obj,
                                table.table_id.clone(),
                                table.parent_id.clone(),
                                checkpoint_updated,
                            )?;
                            results.push(CreationLayoutAction::UpsertSection {
                                data,
                                object_version: version.value(),
                            });
                        } else if let Some(table) = self.match_module_entry(obj, &table_updates) {
                            let data = StoredCreationLayoutModule::from_object(
                                obj,
                                table.table_id.clone(),
                                table.parent_id.clone(),
                                checkpoint_updated,
                            )?;
                            results.push(CreationLayoutAction::UpsertModule {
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

                        if self.match_section_entry(obj, &table_updates).is_some() {
                            results.push(CreationLayoutAction::DeleteSection {
                                id: object_id.to_canonical_string(true),
                                checkpoint_updated,
                                object_version: version.value(),
                            });
                        } else if self.match_module_entry(obj, &table_updates).is_some() {
                            results.push(CreationLayoutAction::DeleteModule {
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
impl Handler for CreationLayoutHandler {
    type Store = Db;
    type Batch = HashMap<String, Self::Value>;

    fn batch(&self, batch: &mut Self::Batch, values: std::vec::IntoIter<Self::Value>) {
        for value in values {
            match batch.entry(value.key()) {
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
        use crate::schema::creation_layout_modules;
        use crate::schema::creation_layout_sections;
        use crate::schema::creation_layouts;

        let mut to_register: Vec<&StoredTableRecord> = vec![];
        let mut to_upsert_layouts: Vec<&StoredCreationLayout> = vec![];
        let mut to_delete_layouts: Vec<String> = vec![];
        let mut to_upsert_sections: Vec<&StoredCreationLayoutSection> = vec![];
        let mut to_delete_sections: Vec<String> = vec![];
        let mut to_upsert_modules: Vec<&StoredCreationLayoutModule> = vec![];
        let mut to_delete_modules: Vec<String> = vec![];

        for action in batch.values() {
            match action {
                CreationLayoutAction::Register(table) => to_register.push(table),
                CreationLayoutAction::UpsertLayout { data, .. } => to_upsert_layouts.push(data),
                CreationLayoutAction::DeleteLayout { id, .. } => to_delete_layouts.push(id.clone()),
                CreationLayoutAction::UpsertSection { data, .. } => to_upsert_sections.push(data),
                CreationLayoutAction::DeleteSection { id, .. } => {
                    to_delete_sections.push(id.clone())
                }
                CreationLayoutAction::UpsertModule { data, .. } => to_upsert_modules.push(data),
                CreationLayoutAction::DeleteModule { id, .. } => to_delete_modules.push(id.clone()),
            }
        }

        conn.transaction::<_, anyhow::Error, _>(async |conn| {
            for table in &to_register {
                self.ctx.tables.upsert_table_in_tx(conn, table).await?;
            }

            if !to_upsert_layouts.is_empty() {
                diesel::insert_into(creation_layouts::table)
                    .values(to_upsert_layouts)
                    .on_conflict(creation_layouts::id)
                    .do_update()
                    .set((
                        creation_layouts::entity_id.eq(excluded(creation_layouts::entity_id)),
                        creation_layouts::component_id.eq(excluded(creation_layouts::component_id)),
                        creation_layouts::version.eq(excluded(creation_layouts::version)),
                        creation_layouts::section_ids.eq(excluded(creation_layouts::section_ids)),
                        creation_layouts::sections_table_id
                            .eq(excluded(creation_layouts::sections_table_id)),
                        creation_layouts::module_to_section_table_id
                            .eq(excluded(creation_layouts::module_to_section_table_id)),
                        creation_layouts::checkpoint_updated
                            .eq(excluded(creation_layouts::checkpoint_updated)),
                    ))
                    .filter(
                        creation_layouts::checkpoint_updated
                            .le(excluded(creation_layouts::checkpoint_updated)),
                    )
                    .execute(conn)
                    .await?;
            }

            if !to_upsert_sections.is_empty() {
                diesel::insert_into(creation_layout_sections::table)
                    .values(to_upsert_sections)
                    .on_conflict((
                        creation_layout_sections::table_id,
                        creation_layout_sections::section_id,
                    ))
                    .do_update()
                    .set((
                        creation_layout_sections::entity_id
                            .eq(excluded(creation_layout_sections::entity_id)),
                        creation_layout_sections::module_ids
                            .eq(excluded(creation_layout_sections::module_ids)),
                        creation_layout_sections::entry_object_id
                            .eq(excluded(creation_layout_sections::entry_object_id)),
                        creation_layout_sections::checkpoint_updated
                            .eq(excluded(creation_layout_sections::checkpoint_updated)),
                    ))
                    .filter(
                        creation_layout_sections::checkpoint_updated
                            .le(excluded(creation_layout_sections::checkpoint_updated)),
                    )
                    .execute(conn)
                    .await?;
            }

            if !to_upsert_modules.is_empty() {
                diesel::insert_into(creation_layout_modules::table)
                    .values(to_upsert_modules)
                    .on_conflict((
                        creation_layout_modules::table_id,
                        creation_layout_modules::module_id,
                    ))
                    .do_update()
                    .set((
                        creation_layout_modules::entity_id
                            .eq(excluded(creation_layout_modules::entity_id)),
                        creation_layout_modules::section_id
                            .eq(excluded(creation_layout_modules::section_id)),
                        creation_layout_modules::entry_object_id
                            .eq(excluded(creation_layout_modules::entry_object_id)),
                        creation_layout_modules::checkpoint_updated
                            .eq(excluded(creation_layout_modules::checkpoint_updated)),
                    ))
                    .filter(
                        creation_layout_modules::checkpoint_updated
                            .le(excluded(creation_layout_modules::checkpoint_updated)),
                    )
                    .execute(conn)
                    .await?;
            }

            if !to_delete_sections.is_empty() {
                diesel::delete(creation_layout_sections::table)
                    .filter(creation_layout_sections::entry_object_id.eq_any(&to_delete_sections))
                    .execute(conn)
                    .await?;
            }

            if !to_delete_modules.is_empty() {
                diesel::delete(creation_layout_modules::table)
                    .filter(creation_layout_modules::entry_object_id.eq_any(&to_delete_modules))
                    .execute(conn)
                    .await?;
            }

            if !to_delete_layouts.is_empty() {
                diesel::delete(creation_layouts::table)
                    .filter(creation_layouts::id.eq_any(&to_delete_layouts))
                    .execute(conn)
                    .await?;
            }

            Ok(())
        })
        .await?;

        for table in to_register {
            self.ctx.tables.cache_table(table);
        }

        Ok(batch.len())
    }

    async fn post_commit(&self, batch: &Self::Batch) {
        self.emitter.dispatch(Self::NAME, batch);
    }
}
