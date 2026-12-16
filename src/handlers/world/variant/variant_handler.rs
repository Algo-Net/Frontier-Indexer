use async_trait::async_trait;
use diesel_async::{AsyncConnection, RunQueryDsl};
use std::sync::Arc;

use sui_indexer_alt_framework::pipeline::Processor;
use sui_indexer_alt_framework::pipeline::sequential::Handler;
use sui_indexer_alt_framework::postgres::{Connection, Db};
use sui_indexer_alt_framework::types::full_checkpoint_content::Checkpoint;
use sui_types::effects::{IDOperation, TransactionEffectsAPI};
use sui_types::object::Object;
use sui_types::storage::ObjectKey;

use crate::AppContext;
use crate::handlers::Emitter;
use crate::models::world::{StoredVariant, StoredVariantProperty};
use crate::transports::Transport;

pub struct VariantHandler {
    ctx: AppContext,
    emitter: Arc<Emitter<StoredVariant>>,
}

impl VariantHandler {
    pub fn new(ctx: &AppContext, transports: Vec<Arc<dyn Transport<StoredVariant>>>) -> Self {
        let emitter = Emitter::new(transports);

        Self {
            ctx: ctx.clone(),
            emitter: Arc::new(emitter),
        }
    }

    fn is_variant(&self, obj: &Object) -> bool {
        self.ctx.is_world_object(obj, "variant", "Variant")
    }
}

#[async_trait]
impl Processor for VariantHandler {
    const NAME: &'static str = "variants";
    type Value = StoredVariant;

    async fn process(&self, checkpoint: &Arc<Checkpoint>) -> anyhow::Result<Vec<Self::Value>> {
        let mut results = vec![];

        for tx in &checkpoint.transactions {
            if !self.ctx.is_indexed_tx(tx, &checkpoint.object_set) {
                continue;
            }

            for change in &tx.effects.object_changes() {
                if !matches!(change.id_operation, IDOperation::Created) {
                    continue;
                }
                let Some(version) = change.output_version else {
                    continue;
                };
                let Some(obj) = checkpoint.object_set.get(&ObjectKey(change.id, version)) else {
                    continue;
                };

                if self.is_variant(obj) {
                    results.push(StoredVariant::from_object(obj)?);
                }
            }
        }

        Ok(results)
    }
}

#[async_trait]
impl Handler for VariantHandler {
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
        use crate::schema::variant_properties;
        use crate::schema::variants;

        if batch.is_empty() {
            return Ok(0);
        }

        let all_props: Vec<&StoredVariantProperty> =
            batch.iter().flat_map(|v| v.properties.iter()).collect();

        conn.transaction::<_, anyhow::Error, _>(async |conn| {
            diesel::insert_into(variants::table)
                .values(batch)
                .on_conflict(variants::id)
                .do_nothing()
                .execute(conn)
                .await?;

            if !all_props.is_empty() {
                diesel::insert_into(variant_properties::table)
                    .values(all_props)
                    .on_conflict((
                        variant_properties::variant_object_id,
                        variant_properties::property_id,
                    ))
                    .do_nothing()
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
