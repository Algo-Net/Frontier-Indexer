use async_trait::async_trait;
use diesel_async::RunQueryDsl;
use std::sync::Arc;

use sui_indexer_alt_framework::pipeline::Processor;
use sui_indexer_alt_framework::pipeline::sequential::Handler;
use sui_indexer_alt_framework::postgres::{Connection, Db};
use sui_indexer_alt_framework::types::full_checkpoint_content::Checkpoint;
use sui_types::event::Event;

use crate::AppContext;
use crate::handlers::{Emitter, EventMeta};
use crate::models::world::StoredLayoutModuleSectionMigrated;
use crate::transports::Transport;

pub struct LayoutModuleSectionMigratedHandler {
    ctx: AppContext,
    emitter: Arc<Emitter<StoredLayoutModuleSectionMigrated>>,
}

impl LayoutModuleSectionMigratedHandler {
    pub fn new(ctx: &AppContext, transports: Vec<Arc<dyn Transport<StoredLayoutModuleSectionMigrated>>>) -> Self {
        let emitter = Emitter::new(transports);

        Self {
            ctx: ctx.clone(),
            emitter: Arc::new(emitter),
        }
    }

    fn matches_event(&self, event: &Event) -> bool {
        self.ctx.is_world_event(event, "layout", "ModuleSectionMigrated")
    }
}

#[async_trait]
impl Processor for LayoutModuleSectionMigratedHandler {
    const NAME: &'static str = "layout_module_section_migrated";
    type Value = StoredLayoutModuleSectionMigrated;

    async fn process(&self, checkpoint: &Arc<Checkpoint>) -> anyhow::Result<Vec<Self::Value>> {
        let mut results = vec![];

        for tx in &checkpoint.transactions {
            if !self.ctx.is_indexed_tx(tx, &checkpoint.object_set) {
                continue;
            }

            let Some(events) = &tx.events else {
                continue;
            };

            let base_meta = EventMeta::from_checkpoint_tx(checkpoint, tx);

            for (index, ev) in events.data.iter().enumerate() {
                if self.matches_event(ev) {
                    let meta = base_meta.with_index(index);
                    results.push(StoredLayoutModuleSectionMigrated::from_event(ev, &meta)?);
                }
            }
        }

        Ok(results)
    }
}

#[async_trait]
impl Handler for LayoutModuleSectionMigratedHandler {
    type Store = Db;
    type Batch = Vec<Self::Value>;

    fn batch(&self, batch: &mut Self::Batch, values: std::vec::IntoIter<Self::Value>) {
        batch.extend(values);
    }

    async fn commit<'a>(
        &self,
        batch: &Self::Batch,
        conn: &mut Connection<'a>,
    ) -> anyhow::Result<usize> {
        use crate::schema::events_layout_module_section_migrated::dsl::*;

        if batch.is_empty() {
            return Ok(0);
        }

        diesel::insert_into(events_layout_module_section_migrated)
            .values(batch)
            .on_conflict((event_id, occurred_at))
            .do_nothing()
            .execute(conn)
            .await?;

        Ok(batch.len())
    }

    async fn post_commit(&self, batch: &Self::Batch) {
        self.emitter.dispatch(Self::NAME, batch);
    }
}
