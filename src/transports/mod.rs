use async_trait::async_trait;
use serde::Serialize;

use crate::handlers::world::*;
use crate::models::system::*;
use crate::models::world::*;

pub mod amqp;
pub mod init;
pub mod nats;
pub mod redis;
pub mod socketio;

pub use amqp::*;
pub use init::*;
pub use nats::*;
pub use redis::*;
pub use socketio::*;

#[async_trait]
pub trait Routing<I>: Send + Sync + 'static
where
    I: Serialize + Send + Sync,
{
    async fn send(&self, _pipeline: &'static str, _item: &I) -> anyhow::Result<()> {
        Ok(())
    }
}

mod private {
    use super::*;

    pub trait Router: Send + Sync + 'static {}

    impl<T> Router for T where
        T: super::Routing<AddressAliases>
            + super::Routing<StoredTransactionDigest>
            
            + super::Routing<EntityAction>
            + super::Routing<EntityActionMapAction>
            + super::Routing<EntityDockingAction>
            + super::Routing<EntityPolicyAction>
            + super::Routing<AccessCapAction>
            + super::Routing<ManifestCapAction>
            + super::Routing<CharacterIdentityAction>
            + super::Routing<EntityMetadataAction>
            + super::Routing<PowerGridAction>
            + super::Routing<FuelBayAction>
            + super::Routing<GeneratorAction>
            + super::Routing<GenericModuleAction>
            + super::Routing<EveTreasuryAction>
            + super::Routing<EveCurrencyAction>
            + super::Routing<EveCoinAction>
            + super::Routing<ManifestAction>
            + super::Routing<AdminAclAction>
            + super::Routing<CreationLayoutAction>
            + super::Routing<InventoryAction>
            + super::Routing<StoredVariant>
            + super::Routing<StoredKillmail>
            + super::Routing<StoredEveCoinFlow>
            + super::Routing<StoredEntityCreated>
            + super::Routing<StoredEntityDeleted>
            + super::Routing<StoredEntityDocked>
            + super::Routing<StoredEntityUndocked>
            + super::Routing<StoredAccessCapCreated>
            + super::Routing<StoredAccessCapDestroyed>
            + super::Routing<StoredAccessOpenChanged>
            + super::Routing<StoredAccessManifestAttached>
            + super::Routing<StoredAccessManifestDetached>
            + super::Routing<StoredAccessStatusChanged>
            + super::Routing<StoredAccessRuleChanged>
            + super::Routing<StoredManifestCreated>
            + super::Routing<StoredManifestRenamed>
            + super::Routing<StoredManifestCharactersAdded>
            + super::Routing<StoredManifestCharactersRemoved>
            + super::Routing<StoredManifestDeleted>
            + super::Routing<StoredCharacterCreated>
            + super::Routing<StoredCharacterUpdated>
            + super::Routing<StoredMetadataChanged>
            + super::Routing<StoredLayoutSectionAdded>
            + super::Routing<StoredLayoutSectionRemoved>
            + super::Routing<StoredLayoutUninstalled>
            + super::Routing<StoredLayoutModuleAdded>
            + super::Routing<StoredLayoutModuleRemoved>
            + super::Routing<StoredLayoutModuleSectionMigrated>
            + super::Routing<StoredVariantRegistered>
            + super::Routing<StoredPowerGridInstalled>
            + super::Routing<StoredPowerGridUninstalled>
            + super::Routing<StoredPowerToggled>
            + super::Routing<StoredPowerDrawChanged>
            + super::Routing<StoredFuelBayInstalled>
            + super::Routing<StoredFuelBayUninstalled>
            + super::Routing<StoredGeneratorInstalled>
            + super::Routing<StoredGeneratorUninstalled>
            + super::Routing<StoredFuelBayAttached>
            + super::Routing<StoredFuelBayDetached>
            + super::Routing<StoredFuelLoadDestroyed>
            + super::Routing<StoredFuelBayToggled>
            + super::Routing<StoredFuelWithdrawn>
            + super::Routing<StoredFuelSiphoned>
            + super::Routing<StoredFuelAdded>
            + super::Routing<StoredGeneratorConnected>
            + super::Routing<StoredGeneratorDisconnected>
            + super::Routing<StoredGeneratorToggled>
            + super::Routing<StoredGeneratorOutputChanged>
            + super::Routing<StoredGeneratorFuelTypeChanged>
            + super::Routing<StoredModuleConnected>
            + super::Routing<StoredModuleDisconnected>
            + super::Routing<StoredModulePriorityChanged>
            + super::Routing<StoredModulePowerSpecChanged>
            + super::Routing<StoredModuleDesiredStateChanged>
            + super::Routing<StoredInventoryInstalled>
            + super::Routing<StoredInventoryUninstalled>
            + super::Routing<StoredFuelItemDeposited>
            + super::Routing<StoredItemMinted>
            + super::Routing<StoredItemBurned>
            + super::Routing<StoredItemDeposited>
            + super::Routing<StoredItemsDeposited>
            + super::Routing<StoredItemWithdrawn>
            + super::Routing<StoredItemsWithdrawn>
            + super::Routing<StoredItemsDestroyed>
            + super::Routing<StoredInventoryMigrated>
    {
    }
}

#[async_trait]
pub trait Transport<I>: private::Router {
    async fn send(&self, pipeline: &'static str, item: &I) -> anyhow::Result<()>;
}

#[async_trait]
impl<T, I> Transport<I> for T
where
    T: private::Router + Routing<I>,
    I: Serialize + Send + Sync + 'static,
{
    async fn send(&self, pipeline: &'static str, item: &I) -> anyhow::Result<()> {
        <Self as Routing<I>>::send(self, pipeline, item).await
    }
}

#[cfg(test)]
pub(crate) enum TestTransportBehavior {
    Record,
    Fail(String),
    Delay(std::time::Duration),
    Block(tokio::sync::watch::Receiver<bool>),
}

#[cfg(test)]
pub(crate) struct TestTransport {
    behavior: TestTransportBehavior,
    received: tokio::sync::Mutex<Vec<(&'static str, serde_json::Value)>>,
    notify: tokio::sync::Notify,
}

#[cfg(test)]
impl TestTransport {
    pub(crate) fn recording() -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self {
            behavior: TestTransportBehavior::Record,
            received: tokio::sync::Mutex::new(Vec::new()),
            notify: tokio::sync::Notify::new(),
        })
    }

    pub(crate) fn failing(message: impl Into<String>) -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self {
            behavior: TestTransportBehavior::Fail(message.into()),
            received: tokio::sync::Mutex::new(Vec::new()),
            notify: tokio::sync::Notify::new(),
        })
    }

    pub(crate) fn delayed(duration: std::time::Duration) -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self {
            behavior: TestTransportBehavior::Delay(duration),
            received: tokio::sync::Mutex::new(Vec::new()),
            notify: tokio::sync::Notify::new(),
        })
    }

    pub(crate) fn blocking(gate: tokio::sync::watch::Receiver<bool>) -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self {
            behavior: TestTransportBehavior::Block(gate),
            received: tokio::sync::Mutex::new(Vec::new()),
            notify: tokio::sync::Notify::new(),
        })
    }

    pub(crate) async fn wait_for_count(
        &self,
        expected: usize,
        timeout: std::time::Duration,
    ) -> Vec<(&'static str, serde_json::Value)> {
        let deadline = tokio::time::Instant::now() + timeout;

        loop {
            {
                let guard = self.received.lock().await;
                if guard.len() >= expected {
                    return guard.clone();
                }
            }

            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                return self.received.lock().await.clone();
            }

            let _ = tokio::time::timeout(remaining, self.notify.notified()).await;
        }
    }

    pub(crate) async fn received(&self) -> Vec<(&'static str, serde_json::Value)> {
        self.received.lock().await.clone()
    }
}

#[cfg(test)]
#[async_trait]
impl<I> Routing<I> for TestTransport
where
    I: Serialize + Send + Sync + 'static,
{
    async fn send(&self, pipeline: &'static str, item: &I) -> anyhow::Result<()> {
        match &self.behavior {
            TestTransportBehavior::Record => {}
            TestTransportBehavior::Fail(message) => {
                anyhow::bail!("{}", message);
            }
            TestTransportBehavior::Delay(duration) => {
                tokio::time::sleep(*duration).await;
            }
            TestTransportBehavior::Block(gate) => {
                let mut rx = gate.clone();
                let _ = rx.wait_for(|open| *open).await;
            }
        }

        let value = serde_json::to_value(item)?;
        self.received.lock().await.push((pipeline, value));
        self.notify.notify_waiters();
        Ok(())
    }
}
