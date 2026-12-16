use async_trait::async_trait;
use serde::Serialize;
use socketioxide::SocketIo;

use crate::handlers::world::*;
use crate::models::system::*;
use crate::models::world::*;
use crate::transports::Routing;

pub struct SocketIoTransport {
    io: SocketIo,
}

impl SocketIoTransport {
    pub fn new(io: SocketIo) -> Self {
        Self { io }
    }

    async fn send<I: Serialize + Send + Sync + 'static>(
        &self,
        room: String,
        event: String,
        item: &I,
    ) -> anyhow::Result<()> {
        let _ = self.io.to(room.clone()).emit(&event.clone(), item);
        let _ = self.io.to("*").emit(format!("{}:{}", room, event), item);
        Ok(())
    }
}

#[async_trait]
impl Routing<AddressAliases> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &AddressAliases) -> anyhow::Result<()> {
        let room = item.id.clone();
        let event = format!("{}:updated", pipeline);
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredTransactionDigest> for SocketIoTransport {
    async fn send(
        &self,
        _pipeline: &'static str,
        item: &StoredTransactionDigest,
    ) -> anyhow::Result<()> {
        self.send("transactions".to_string(), "digest".to_string(), item)
            .await
    }
}

#[async_trait]
impl Routing<EntityAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &EntityAction) -> anyhow::Result<()> {
        match action {
            EntityAction::Upsert { data, .. } => {
                let room = data.id.clone();
                let event = format!("{}:updated", pipeline);
                self.send(room, event, data).await
            }
            EntityAction::Delete { id, .. } => {
                let room = id.clone();
                let event = format!("{}:deleted", pipeline);
                self.send(room, event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<EntityActionMapAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &EntityActionMapAction) -> anyhow::Result<()> {
        match action {
            EntityActionMapAction::Upsert { data, .. } => {
                let room = data.entity_id.clone();
                let event = format!("{}:updated", pipeline);
                self.send(room, event, data).await
            }
            EntityActionMapAction::Delete { id, .. } => {
                let room = id.clone();
                let event = format!("{}:deleted", pipeline);
                self.send(room, event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<EntityDockingAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &EntityDockingAction) -> anyhow::Result<()> {
        match action {
            EntityDockingAction::Upsert { data, .. } => {
                let room = data.entity_id.clone();
                let event = format!("{}:updated", pipeline);
                self.send(room, event, data).await
            }
            EntityDockingAction::Delete { id, .. } => {
                let room = id.clone();
                let event = format!("{}:deleted", pipeline);
                self.send(room, event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<EntityPolicyAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &EntityPolicyAction) -> anyhow::Result<()> {
        match action {
            EntityPolicyAction::Upsert { data, .. } => {
                let room = data.entity_id.clone();
                let event = format!("{}:updated", pipeline);
                self.send(room, event, data).await
            }
            EntityPolicyAction::Delete { id, .. } => {
                let room = id.clone();
                let event = format!("{}:deleted", pipeline);
                self.send(room, event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<AccessCapAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &AccessCapAction) -> anyhow::Result<()> {
        match action {
            AccessCapAction::Upsert { data, .. } => {
                let room = data.id.clone();
                let event = format!("{}:updated", pipeline);
                self.send(room, event, data).await
            }
            AccessCapAction::Delete { id, .. } => {
                let room = id.clone();
                let event = format!("{}:deleted", pipeline);
                self.send(room, event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<ManifestCapAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &ManifestCapAction) -> anyhow::Result<()> {
        match action {
            ManifestCapAction::Upsert { data, .. } => {
                let room = data.id.clone();
                let event = format!("{}:updated", pipeline);
                self.send(room, event, data).await
            }
            ManifestCapAction::Delete { id, .. } => {
                let room = id.clone();
                let event = format!("{}:deleted", pipeline);
                self.send(room, event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<CharacterIdentityAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &CharacterIdentityAction) -> anyhow::Result<()> {
        match action {
            CharacterIdentityAction::Upsert { data, .. } => {
                let room = data.entity_id.clone();
                let event = format!("{}:updated", pipeline);
                self.send(room, event, data).await
            }
            CharacterIdentityAction::Delete { id, .. } => {
                let room = id.clone();
                let event = format!("{}:deleted", pipeline);
                self.send(room, event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<EntityMetadataAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &EntityMetadataAction) -> anyhow::Result<()> {
        match action {
            EntityMetadataAction::Upsert { data, .. } => {
                let room = data.entity_id.clone();
                let event = format!("{}:updated", pipeline);
                self.send(room, event, data).await
            }
            EntityMetadataAction::Delete { id, .. } => {
                let room = id.clone();
                let event = format!("{}:deleted", pipeline);
                self.send(room, event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<PowerGridAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &PowerGridAction) -> anyhow::Result<()> {
        match action {
            PowerGridAction::Upsert { data, .. } => {
                let room = data.entity_id.clone();
                let event = format!("{}:updated", pipeline);
                self.send(room, event, data).await
            }
            PowerGridAction::Delete { id, .. } => {
                let room = id.clone();
                let event = format!("{}:deleted", pipeline);
                self.send(room, event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<FuelBayAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &FuelBayAction) -> anyhow::Result<()> {
        match action {
            FuelBayAction::Upsert { data, .. } => {
                let room = data.entity_id.clone();
                let event = format!("{}:updated", pipeline);
                self.send(room, event, data).await
            }
            FuelBayAction::Delete { id, .. } => {
                let room = id.clone();
                let event = format!("{}:deleted", pipeline);
                self.send(room, event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<GeneratorAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &GeneratorAction) -> anyhow::Result<()> {
        match action {
            GeneratorAction::Upsert { data, .. } => {
                let room = data.entity_id.clone();
                let event = format!("{}:updated", pipeline);
                self.send(room, event, data).await
            }
            GeneratorAction::Delete { id, .. } => {
                let room = id.clone();
                let event = format!("{}:deleted", pipeline);
                self.send(room, event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<GenericModuleAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &GenericModuleAction) -> anyhow::Result<()> {
        match action {
            GenericModuleAction::Upsert { data, .. } => {
                let room = data.entity_id.clone();
                let event = format!("{}:updated", pipeline);
                self.send(room, event, data).await
            }
            GenericModuleAction::Delete { id, .. } => {
                let room = id.clone();
                let event = format!("{}:deleted", pipeline);
                self.send(room, event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<EveTreasuryAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &EveTreasuryAction) -> anyhow::Result<()> {
        match action {
            EveTreasuryAction::Upsert { data, .. } => {
                let room = pipeline.to_string();
                let event = format!("{}:updated", pipeline);
                self.send(room, event, data).await
            }
            EveTreasuryAction::Delete { id, .. } => {
                let room = pipeline.to_string();
                let event = format!("{}:deleted", pipeline);
                self.send(room, event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<EveCurrencyAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &EveCurrencyAction) -> anyhow::Result<()> {
        match action {
            EveCurrencyAction::Upsert { data, .. } => {
                let room = pipeline.to_string();
                let event = format!("{}:updated", pipeline);
                self.send(room, event, data).await
            }
            EveCurrencyAction::Delete { id, .. } => {
                let room = pipeline.to_string();
                let event = format!("{}:deleted", pipeline);
                self.send(room, event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<EveCoinAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &EveCoinAction) -> anyhow::Result<()> {
        match action {
            EveCoinAction::Upsert { data, .. } => {
                let room = data.owner_address.clone();
                let event = format!("{}:updated", pipeline);
                self.send(room, event, data).await
            }
            EveCoinAction::Delete { id, .. } => {
                let room = id.clone();
                let event = format!("{}:deleted", pipeline);
                self.send(room, event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<ManifestAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &ManifestAction) -> anyhow::Result<()> {
        match action {
            ManifestAction::Register(_) => Ok(()),
            ManifestAction::UpsertManifest { data, .. } => {
                let event = format!("{}:updated", pipeline);
                self.send(data.id.clone(), event, data).await
            }
            ManifestAction::DeleteManifest { id, .. } => {
                let event = format!("{}:deleted", pipeline);
                self.send(id.clone(), event, id).await
            }
            ManifestAction::UpsertCharacter { data, .. } => {
                let event = format!("{}:character_added", pipeline);
                self.send(data.manifest_id.clone(), event, data).await
            }
            ManifestAction::DeleteCharacter { id, .. } => {
                let event = format!("{}:character_deleted", pipeline);
                self.send(id.clone(), event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<AdminAclAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &AdminAclAction) -> anyhow::Result<()> {
        match action {
            AdminAclAction::Register(_) => Ok(()),
            AdminAclAction::Upsert { data, .. } => {
                let event = format!("{}:updated", pipeline);
                self.send(pipeline.to_string(), event, data).await
            }
            AdminAclAction::Delete { id, .. } => {
                let event = format!("{}:deleted", pipeline);
                self.send(pipeline.to_string(), event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<CreationLayoutAction> for SocketIoTransport {
    async fn send(
        &self,
        pipeline: &'static str,
        action: &CreationLayoutAction,
    ) -> anyhow::Result<()> {
        match action {
            CreationLayoutAction::Register(_) => Ok(()),
            CreationLayoutAction::UpsertLayout { data, .. } => {
                let event = format!("{}:updated", pipeline);
                self.send(data.entity_id.clone(), event, data).await
            }
            CreationLayoutAction::DeleteLayout { id, .. } => {
                let event = format!("{}:deleted", pipeline);
                self.send(id.clone(), event, id).await
            }
            CreationLayoutAction::UpsertSection { data, .. } => {
                let event = format!("{}:section_updated", pipeline);
                self.send(data.entity_id.clone(), event, data).await
            }
            CreationLayoutAction::DeleteSection { id, .. } => {
                let event = format!("{}:section_deleted", pipeline);
                self.send(id.clone(), event, id).await
            }
            CreationLayoutAction::UpsertModule { data, .. } => {
                let event = format!("{}:module_updated", pipeline);
                self.send(data.entity_id.clone(), event, data).await
            }
            CreationLayoutAction::DeleteModule { id, .. } => {
                let event = format!("{}:module_deleted", pipeline);
                self.send(id.clone(), event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<InventoryAction> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, action: &InventoryAction) -> anyhow::Result<()> {
        match action {
            InventoryAction::Register(_) => Ok(()),
            InventoryAction::UpsertInventory { data, .. } => {
                let event = format!("{}:updated", pipeline);
                self.send(data.entity_id.clone(), event, data).await
            }
            InventoryAction::DeleteInventory { id, .. } => {
                let event = format!("{}:deleted", pipeline);
                self.send(id.clone(), event, id).await
            }
            InventoryAction::UpsertBalance { data, .. } => {
                let event = format!("{}:balance_updated", pipeline);
                self.send(data.table_id.clone(), event, data).await
            }
            InventoryAction::DeleteBalance { id, .. } => {
                let event = format!("{}:balance_deleted", pipeline);
                self.send(id.clone(), event, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<StoredVariant> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredVariant) -> anyhow::Result<()> {
        let room = pipeline.to_string();
        let event = format!("{}:{}", pipeline, "updated");
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredKillmail> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredKillmail) -> anyhow::Result<()> {
        let room = pipeline.to_string();
        let event = format!("{}:{}", pipeline, "updated");
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredEveCoinFlow> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredEveCoinFlow) -> anyhow::Result<()> {
        let room = item.owner_address.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredEntityCreated> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredEntityCreated) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredEntityDeleted> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredEntityDeleted) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredEntityDocked> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredEntityDocked) -> anyhow::Result<()> {
        let _ = self
            .send(item.target_id.clone(), pipeline.to_string(), item)
            .await;

        self.send(item.chaser_id.clone(), pipeline.to_string(), item)
            .await
    }
}

#[async_trait]
impl Routing<StoredEntityUndocked> for SocketIoTransport {
    async fn send(
        &self,
        pipeline: &'static str,
        item: &StoredEntityUndocked,
    ) -> anyhow::Result<()> {
        let _ = self
            .send(item.target_id.clone(), pipeline.to_string(), item)
            .await;

        self.send(item.chaser_id.clone(), pipeline.to_string(), item)
            .await
    }
}

#[async_trait]
impl Routing<StoredAccessCapCreated> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredAccessCapCreated) -> anyhow::Result<()> {
        let room = item.cap_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredAccessCapDestroyed> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredAccessCapDestroyed) -> anyhow::Result<()> {
        let room = item.cap_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredAccessOpenChanged> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredAccessOpenChanged) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredAccessManifestAttached> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredAccessManifestAttached) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredAccessManifestDetached> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredAccessManifestDetached) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredAccessStatusChanged> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredAccessStatusChanged) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredAccessRuleChanged> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredAccessRuleChanged) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredManifestCreated> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredManifestCreated) -> anyhow::Result<()> {
        let room = item.manifest_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredManifestRenamed> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredManifestRenamed) -> anyhow::Result<()> {
        let room = item.manifest_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredManifestCharactersAdded> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredManifestCharactersAdded) -> anyhow::Result<()> {
        let room = item.manifest_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredManifestCharactersRemoved> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredManifestCharactersRemoved) -> anyhow::Result<()> {
        let room = item.manifest_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredManifestDeleted> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredManifestDeleted) -> anyhow::Result<()> {
        let room = item.manifest_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredCharacterCreated> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredCharacterCreated) -> anyhow::Result<()> {
        let room = item.owner_address.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredCharacterUpdated> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredCharacterUpdated) -> anyhow::Result<()> {
        let room = item.character_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredMetadataChanged> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredMetadataChanged) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredLayoutSectionAdded> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredLayoutSectionAdded) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredLayoutSectionRemoved> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredLayoutSectionRemoved) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredLayoutUninstalled> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredLayoutUninstalled) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredLayoutModuleAdded> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredLayoutModuleAdded) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredLayoutModuleRemoved> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredLayoutModuleRemoved) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredLayoutModuleSectionMigrated> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredLayoutModuleSectionMigrated) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredVariantRegistered> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredVariantRegistered) -> anyhow::Result<()> {
        let room = "variants".to_string();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredPowerGridInstalled> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredPowerGridInstalled) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredPowerGridUninstalled> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredPowerGridUninstalled) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredPowerToggled> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredPowerToggled) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredPowerDrawChanged> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredPowerDrawChanged) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelBayInstalled> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredFuelBayInstalled) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelBayUninstalled> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredFuelBayUninstalled) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredGeneratorInstalled> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredGeneratorInstalled) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredGeneratorUninstalled> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredGeneratorUninstalled) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelBayAttached> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredFuelBayAttached) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelBayDetached> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredFuelBayDetached) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelLoadDestroyed> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredFuelLoadDestroyed) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelBayToggled> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredFuelBayToggled) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelWithdrawn> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredFuelWithdrawn) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelSiphoned> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredFuelSiphoned) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelAdded> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredFuelAdded) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredGeneratorConnected> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredGeneratorConnected) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredGeneratorDisconnected> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredGeneratorDisconnected) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredGeneratorToggled> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredGeneratorToggled) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredGeneratorOutputChanged> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredGeneratorOutputChanged) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredGeneratorFuelTypeChanged> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredGeneratorFuelTypeChanged) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredModuleConnected> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredModuleConnected) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredModuleDisconnected> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredModuleDisconnected) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredModulePriorityChanged> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredModulePriorityChanged) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredModulePowerSpecChanged> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredModulePowerSpecChanged) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredModuleDesiredStateChanged> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredModuleDesiredStateChanged) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredInventoryInstalled> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredInventoryInstalled) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredInventoryUninstalled> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredInventoryUninstalled) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelItemDeposited> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredFuelItemDeposited) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredItemMinted> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredItemMinted) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredItemBurned> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredItemBurned) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredItemDeposited> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredItemDeposited) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredItemsDeposited> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredItemsDeposited) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredItemWithdrawn> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredItemWithdrawn) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredItemsWithdrawn> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredItemsWithdrawn) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredItemsDestroyed> for SocketIoTransport {
    async fn send(&self, pipeline: &'static str, item: &StoredItemsDestroyed) -> anyhow::Result<()> {
        let room = item.entity_id.clone();
        let event = pipeline.to_string();
        self.send(room, event, item).await
    }
}

#[async_trait]
impl Routing<StoredInventoryMigrated> for SocketIoTransport {
    async fn send(
        &self,
        pipeline: &'static str,
        item: &StoredInventoryMigrated,
    ) -> anyhow::Result<()> {
        let _ = self
            .send(item.from_entity_id.clone(), pipeline.to_string(), item)
            .await;

        self.send(item.to_entity_id.clone(), pipeline.to_string(), item)
            .await
    }
}
