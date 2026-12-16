use anyhow::Context;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use sui_pg_db::Connection;

use diesel::prelude::*;
use diesel::query_dsl::methods::FilterDsl;
use diesel::upsert::excluded;
use diesel_async::RunQueryDsl;

use crate::schema::system_table_registry;

#[derive(Queryable, Serialize, Insertable, Selectable, Clone, Debug)]
#[diesel(table_name = system_table_registry)]
pub struct StoredTableRecord {
    pub table_id: String,
    pub parent_id: String,
    pub package_id: String,
    pub module_name: String,
    pub struct_name: String,
    pub field_name: String,
    pub key_type: String,
    pub value_type: String,
    pub checkpoint_updated: i64,
}

pub struct TableRegistry {
    cache: RwLock<HashMap<String, Arc<StoredTableRecord>>>,
}

impl TableRegistry {
    pub fn empty() -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
        }
    }

    pub async fn load_from_db(conn: &mut Connection<'_>) -> anyhow::Result<Self> {
        use crate::schema::system_table_registry::dsl::*;

        let records = system_table_registry
            .load::<StoredTableRecord>(conn)
            .await
            .context("Failed to fetch records from table registry")?;

        let mut cache = HashMap::new();

        for record in records {
            cache.insert(record.table_id.clone(), Arc::new(record));
        }

        Ok(Self {
            cache: RwLock::new(cache),
        })
    }

    pub async fn upsert_table_in_tx(
        &self,
        conn: &mut Connection<'_>,
        record: &StoredTableRecord,
    ) -> QueryResult<()> {
        use crate::schema::system_table_registry::dsl::*;

        diesel::insert_into(system_table_registry)
            .values(record)
            .on_conflict(table_id)
            .do_update()
            .set((
                parent_id.eq(excluded(parent_id)),
                field_name.eq(excluded(field_name)),
                checkpoint_updated.eq(excluded(checkpoint_updated)),
            ))
            .filter(checkpoint_updated.le(excluded(checkpoint_updated)))
            .execute(conn)
            .await?;

        Ok(())
    }

    pub fn cache_table(&self, record: &StoredTableRecord) {
        let updated = Arc::new(record.clone());
        let mut cache = self.cache.write().unwrap();

        if let Some(current) = cache.get(&updated.table_id) {
            if updated.checkpoint_updated >= current.checkpoint_updated {
                cache.insert(updated.table_id.clone(), updated);
            }
        } else {
            cache.insert(updated.table_id.clone(), updated);
        }
    }

    pub fn get_record(&self, entry_owner_id: &str) -> Option<Arc<StoredTableRecord>> {
        let cache = self.cache.read().unwrap();
        cache.get(entry_owner_id).cloned()
    }

    pub fn contains(&self, entry_owner_id: &str) -> bool {
        let cache = self.cache.read().unwrap();
        cache.contains_key(entry_owner_id)
    }
}
