use async_trait::async_trait;
use move_core_types::account_address::AccountAddress;
use prometheus::{IntGaugeVec, Opts, Registry};
use std::sync::Arc;

use sui_indexer_alt_framework::FieldCount;
use sui_indexer_alt_framework::pipeline::Processor;
use sui_indexer_alt_framework::pipeline::sequential::Handler;
use sui_indexer_alt_framework::postgres::{Connection, Db};
use sui_indexer_alt_framework::types::full_checkpoint_content::Checkpoint;
use sui_types::effects::{IDOperation, TransactionEffectsAPI};
use sui_types::move_package::MovePackage;
use sui_types::storage::ObjectKey;

use crate::AppContext;

#[derive(Debug, Clone, PartialEq, Eq, FieldCount)]
pub struct UntrackedWorldPackageUpgrade {
    pub original_package_id: String,
    pub new_package_id: String,
    pub version: u64,
    pub checkpoint: i64,
}

pub struct WorldPackageUpgradeHandler {
    ctx: AppContext,
    upgrade_gauge: IntGaugeVec,
}

impl WorldPackageUpgradeHandler {
    pub fn new(ctx: &AppContext, registry: &Registry) -> anyhow::Result<Self> {
        let upgrade_gauge = IntGaugeVec::new(
            Opts::new(
                "untracked_world_package_upgrade",
                "Checkpoint sequence number at which an untracked upgrade of a known world package was published",
            ),
            &["original_package_id", "new_package_id", "version"],
        )?;

        registry.register(Box::new(upgrade_gauge.clone()))?;

        Ok(Self {
            ctx: ctx.clone(),
            upgrade_gauge,
        })
    }

    pub fn is_untracked_world_upgrade(
        &self,
        original_id: AccountAddress,
        new_id: AccountAddress,
        version: u64,
    ) -> bool {
        version > 1
            && !self.ctx.world_packages.contains(&new_id)
            && self.ctx.world_packages.contains(&original_id)
    }

    pub fn detect_untracked_upgrade(
        &self,
        pkg: &MovePackage,
        checkpoint_seq: i64,
    ) -> Option<UntrackedWorldPackageUpgrade> {
        let version = pkg.version().value();
        if version <= 1 {
            return None;
        }

        let new_id = AccountAddress::from(pkg.id());
        if self.ctx.world_packages.contains(&new_id) {
            return None;
        }

        let original_id = AccountAddress::from(pkg.original_package_id());
        if !self.is_untracked_world_upgrade(original_id, new_id, version) {
            return None;
        }

        Some(UntrackedWorldPackageUpgrade {
            original_package_id: pkg.original_package_id().to_canonical_string(true),
            new_package_id: pkg.id().to_canonical_string(true),
            version,
            checkpoint: checkpoint_seq,
        })
    }

    pub fn record_upgrade(&self, upgrade: &UntrackedWorldPackageUpgrade) {
        let version_label = upgrade.version.to_string();

        tracing::warn!(
            original_package_id = %upgrade.original_package_id,
            new_package_id = %upgrade.new_package_id,
            version = upgrade.version,
            checkpoint = upgrade.checkpoint,
            "Detected untracked world package upgrade"
        );

        self.upgrade_gauge
            .with_label_values(&[
                upgrade.original_package_id.as_str(),
                upgrade.new_package_id.as_str(),
                version_label.as_str(),
            ])
            .set(upgrade.checkpoint);
    }
}

#[async_trait]
impl Processor for WorldPackageUpgradeHandler {
    const NAME: &'static str = "world_package_upgrades";
    type Value = UntrackedWorldPackageUpgrade;

    async fn process(&self, checkpoint: &Arc<Checkpoint>) -> anyhow::Result<Vec<Self::Value>> {
        let checkpoint_seq = checkpoint.summary.sequence_number as i64;
        let mut results = vec![];

        for tx in &checkpoint.transactions {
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

                let Some(pkg) = obj.data.try_as_package() else {
                    continue;
                };

                if let Some(upgrade) = self.detect_untracked_upgrade(pkg, checkpoint_seq) {
                    results.push(upgrade);
                }
            }
        }

        Ok(results)
    }
}

#[async_trait]
impl Handler for WorldPackageUpgradeHandler {
    type Store = Db;
    type Batch = Vec<Self::Value>;

    fn batch(&self, batch: &mut Self::Batch, values: std::vec::IntoIter<Self::Value>) {
        batch.extend(values);
    }

    async fn commit<'a>(
        &self,
        batch: &Self::Batch,
        _conn: &mut Connection<'a>,
    ) -> anyhow::Result<usize> {
        Ok(batch.len())
    }

    async fn post_commit(&self, batch: &Self::Batch) {
        for upgrade in batch {
            self.record_upgrade(upgrade);
        }
    }
}
