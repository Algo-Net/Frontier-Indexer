use tokio::sync::RwLock;

use async_trait::async_trait;
use serde::Serialize;

use crate::handlers::world::*;
use crate::models::system::*;
use crate::models::world::*;
use crate::transports::Routing;

pub struct AmqpTransport {
    pool: deadpool_lapin::Pool,
    channel: RwLock<Option<lapin::Channel>>,
    exchange: String,
}

impl AmqpTransport {
    pub async fn connect(
        addr: &str,
        exchange: impl Into<String>,
        pool_size: usize,
    ) -> anyhow::Result<Self> {
        let exchange = exchange.into();
        let mut cfg = deadpool_lapin::Config::default();

        cfg.url = Some(addr.to_string());
        cfg.pool = Some(deadpool_lapin::PoolConfig {
            max_size: pool_size,
            ..Default::default()
        });

        let pool = cfg.create_pool(Some(deadpool_lapin::Runtime::Tokio1))?;

        let transport = Self {
            pool,
            channel: RwLock::new(None),
            exchange,
        };

        transport.get_channel().await?;

        Ok(transport)
    }

    async fn get_channel(&self) -> anyhow::Result<lapin::Channel> {
        {
            let guard = self.channel.read().await;
            if let Some(channel) = guard.as_ref() {
                if channel.status().connected() {
                    return Ok(channel.clone());
                }
            }
        }

        let mut guard = self.channel.write().await;
        if let Some(channel) = guard.as_ref() {
            if channel.status().connected() {
                return Ok(channel.clone());
            }
        }

        let connection = self.pool.get().await?;
        let channel = connection.create_channel().await?;

        channel
            .exchange_declare(
                &self.exchange,
                lapin::ExchangeKind::Topic,
                lapin::options::ExchangeDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                lapin::types::FieldTable::default(),
            )
            .await?;

        *guard = Some(channel.clone());
        Ok(channel)
    }

    async fn send<I: Serialize + Send + Sync + 'static>(
        &self,
        routing: String,
        item: &I,
    ) -> anyhow::Result<()> {
        let amqp_key = format!("indexer.{}", routing);
        let payload = serde_json::to_vec(item)?;
        let channel = self.get_channel().await?;

        channel
            .basic_publish(
                &self.exchange,
                &amqp_key,
                lapin::options::BasicPublishOptions::default(),
                &payload,
                lapin::BasicProperties::default()
                    .with_content_type("application/json".into())
                    .with_delivery_mode(2),
            )
            .await?
            .await?;

        Ok(())
    }
}

#[async_trait]
impl Routing<AddressAliases> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &AddressAliases) -> anyhow::Result<()> {
        let routing = format!("address_aliases.{}.updated", item.id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredTransactionDigest> for AmqpTransport {
    async fn send(
        &self,
        _pipeline: &'static str,
        item: &StoredTransactionDigest,
    ) -> anyhow::Result<()> {
        self.send("transactions.digest".to_string(), item).await
    }
}

#[async_trait]
impl Routing<EntityAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &EntityAction) -> anyhow::Result<()> {
        match action {
            EntityAction::Upsert { data, .. } => {
                let routing = format!("entity.{}.updated", data.id);
                self.send(routing, data).await
            }
            EntityAction::Delete { id, .. } => {
                let routing = format!("entity.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<EntityActionMapAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &EntityActionMapAction) -> anyhow::Result<()> {
        match action {
            EntityActionMapAction::Upsert { data, .. } => {
                let routing = format!("entity_actions.{}.updated", data.entity_id);
                self.send(routing, data).await
            }
            EntityActionMapAction::Delete { id, .. } => {
                let routing = format!("entity_actions.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<EntityDockingAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &EntityDockingAction) -> anyhow::Result<()> {
        match action {
            EntityDockingAction::Upsert { data, .. } => {
                let routing = format!("entity_docking.{}.updated", data.entity_id);
                self.send(routing, data).await
            }
            EntityDockingAction::Delete { id, .. } => {
                let routing = format!("entity_docking.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<EntityPolicyAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &EntityPolicyAction) -> anyhow::Result<()> {
        match action {
            EntityPolicyAction::Upsert { data, .. } => {
                let routing = format!("entity_policy.{}.updated", data.entity_id);
                self.send(routing, data).await
            }
            EntityPolicyAction::Delete { id, .. } => {
                let routing = format!("entity_policy.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<AccessCapAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &AccessCapAction) -> anyhow::Result<()> {
        match action {
            AccessCapAction::Upsert { data, .. } => {
                let routing = format!("access_cap.{}.updated", data.id);
                self.send(routing, data).await
            }
            AccessCapAction::Delete { id, .. } => {
                let routing = format!("access_cap.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<ManifestCapAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &ManifestCapAction) -> anyhow::Result<()> {
        match action {
            ManifestCapAction::Upsert { data, .. } => {
                let routing = format!("manifest_cap.{}.updated", data.id);
                self.send(routing, data).await
            }
            ManifestCapAction::Delete { id, .. } => {
                let routing = format!("manifest_cap.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<CharacterIdentityAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &CharacterIdentityAction) -> anyhow::Result<()> {
        match action {
            CharacterIdentityAction::Upsert { data, .. } => {
                let routing = format!("character.{}.updated", data.entity_id);
                self.send(routing, data).await
            }
            CharacterIdentityAction::Delete { id, .. } => {
                let routing = format!("character.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<EntityMetadataAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &EntityMetadataAction) -> anyhow::Result<()> {
        match action {
            EntityMetadataAction::Upsert { data, .. } => {
                let routing = format!("metadata.{}.updated", data.entity_id);
                self.send(routing, data).await
            }
            EntityMetadataAction::Delete { id, .. } => {
                let routing = format!("metadata.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<PowerGridAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &PowerGridAction) -> anyhow::Result<()> {
        match action {
            PowerGridAction::Upsert { data, .. } => {
                let routing = format!("power_grid.{}.updated", data.entity_id);
                self.send(routing, data).await
            }
            PowerGridAction::Delete { id, .. } => {
                let routing = format!("power_grid.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<FuelBayAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &FuelBayAction) -> anyhow::Result<()> {
        match action {
            FuelBayAction::Upsert { data, .. } => {
                let routing = format!("fuel_bay.{}.updated", data.entity_id);
                self.send(routing, data).await
            }
            FuelBayAction::Delete { id, .. } => {
                let routing = format!("fuel_bay.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<GeneratorAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &GeneratorAction) -> anyhow::Result<()> {
        match action {
            GeneratorAction::Upsert { data, .. } => {
                let routing = format!("generator.{}.updated", data.entity_id);
                self.send(routing, data).await
            }
            GeneratorAction::Delete { id, .. } => {
                let routing = format!("generator.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<GenericModuleAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &GenericModuleAction) -> anyhow::Result<()> {
        match action {
            GenericModuleAction::Upsert { data, .. } => {
                let routing = format!("generic_module.{}.updated", data.entity_id);
                self.send(routing, data).await
            }
            GenericModuleAction::Delete { id, .. } => {
                let routing = format!("generic_module.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<EveTreasuryAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &EveTreasuryAction) -> anyhow::Result<()> {
        match action {
            EveTreasuryAction::Upsert { data, .. } => {
                let routing = format!("currency.{}.treasury_updated", data.id);
                self.send(routing, data).await
            }
            EveTreasuryAction::Delete { id, .. } => {
                let routing = format!("currency.{}.treasury_deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<EveCurrencyAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &EveCurrencyAction) -> anyhow::Result<()> {
        match action {
            EveCurrencyAction::Upsert { data, .. } => {
                let routing = format!("currency.{}.updated", data.id);
                self.send(routing, data).await
            }
            EveCurrencyAction::Delete { id, .. } => {
                let routing = format!("currency.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<EveCoinAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &EveCoinAction) -> anyhow::Result<()> {
        match action {
            EveCoinAction::Upsert { data, .. } => {
                let routing = format!("eve_coin.{}.updated", data.owner_address);
                self.send(routing, data).await
            }
            EveCoinAction::Delete { id, .. } => {
                let routing = format!("eve_coin.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<ManifestAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &ManifestAction) -> anyhow::Result<()> {
        match action {
            ManifestAction::Register(_) => Ok(()),
            ManifestAction::UpsertManifest { data, .. } => {
                let routing = format!("manifest.{}.updated", data.id);
                self.send(routing, data).await
            }
            ManifestAction::DeleteManifest { id, .. } => {
                let routing = format!("manifest.{}.deleted", id);
                self.send(routing, id).await
            }
            ManifestAction::UpsertCharacter { data, .. } => {
                let routing = format!("manifest.{}.character_added", data.manifest_id);
                self.send(routing, data).await
            }
            ManifestAction::DeleteCharacter { id, .. } => {
                let routing = format!("manifest_character.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<AdminAclAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &AdminAclAction) -> anyhow::Result<()> {
        match action {
            AdminAclAction::Register(_) => Ok(()),
            AdminAclAction::Upsert { data, .. } => {
                let routing = format!("admin_acl.{}.updated", data.acl_id);
                self.send(routing, data).await
            }
            AdminAclAction::Delete { id, .. } => {
                let routing = format!("admin_acl.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<CreationLayoutAction> for AmqpTransport {
    async fn send(
        &self,
        _pipeline: &'static str,
        action: &CreationLayoutAction,
    ) -> anyhow::Result<()> {
        match action {
            CreationLayoutAction::Register(_) => Ok(()),
            CreationLayoutAction::UpsertLayout { data, .. } => {
                let routing = format!("layout.{}.updated", data.entity_id);
                self.send(routing, data).await
            }
            CreationLayoutAction::DeleteLayout { id, .. } => {
                let routing = format!("layout.{}.deleted", id);
                self.send(routing, id).await
            }
            CreationLayoutAction::UpsertSection { data, .. } => {
                let routing = format!("layout.{}.section_updated", data.entity_id);
                self.send(routing, data).await
            }
            CreationLayoutAction::DeleteSection { id, .. } => {
                let routing = format!("layout_section.{}.deleted", id);
                self.send(routing, id).await
            }
            CreationLayoutAction::UpsertModule { data, .. } => {
                let routing = format!("layout.{}.module_updated", data.entity_id);
                self.send(routing, data).await
            }
            CreationLayoutAction::DeleteModule { id, .. } => {
                let routing = format!("layout_module.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<InventoryAction> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, action: &InventoryAction) -> anyhow::Result<()> {
        match action {
            InventoryAction::Register(_) => Ok(()),
            InventoryAction::UpsertInventory { data, .. } => {
                let routing = format!("inventory.{}.updated", data.entity_id);
                self.send(routing, data).await
            }
            InventoryAction::DeleteInventory { id, .. } => {
                let routing = format!("inventory.{}.deleted", id);
                self.send(routing, id).await
            }
            InventoryAction::UpsertBalance { data, .. } => {
                let routing = format!("inventory_balance.{}.updated", data.table_id);
                self.send(routing, data).await
            }
            InventoryAction::DeleteBalance { id, .. } => {
                let routing = format!("inventory_balance.{}.deleted", id);
                self.send(routing, id).await
            }
        }
    }
}

#[async_trait]
impl Routing<StoredVariant> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredVariant) -> anyhow::Result<()> {
        let routing = format!("variant.{}.created", item.id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredKillmail> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredKillmail) -> anyhow::Result<()> {
        let routing = format!("killmail.{}.created", item.id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredEveCoinFlow> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredEveCoinFlow) -> anyhow::Result<()> {
        let routing = format!("eve_coin.{}.flow", item.owner_address);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredEntityCreated> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredEntityCreated) -> anyhow::Result<()> {
        let routing = format!("entity.{}.created", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredEntityDeleted> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredEntityDeleted) -> anyhow::Result<()> {
        let routing = format!("entity.{}.deleted", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredEntityDocked> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredEntityDocked) -> anyhow::Result<()> {
        let target_routing = format!("entity.{}.docked", item.target_id);
        let _ = self.send(target_routing, item).await;

        let chaser_routing = format!("entity.{}.docked", item.chaser_id);
        self.send(chaser_routing, item).await
    }
}

#[async_trait]
impl Routing<StoredEntityUndocked> for AmqpTransport {
    async fn send(
        &self,
        _pipeline: &'static str,
        item: &StoredEntityUndocked,
    ) -> anyhow::Result<()> {
        let target_routing = format!("entity.{}.undocked", item.target_id);
        let _ = self.send(target_routing, item).await;

        let chaser_routing = format!("entity.{}.undocked", item.chaser_id);
        self.send(chaser_routing, item).await
    }
}

#[async_trait]
impl Routing<StoredAccessCapCreated> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredAccessCapCreated) -> anyhow::Result<()> {
        let routing = format!("access_cap.{}.created", item.cap_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredAccessCapDestroyed> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredAccessCapDestroyed) -> anyhow::Result<()> {
        let routing = format!("access_cap.{}.destroyed", item.cap_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredAccessOpenChanged> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredAccessOpenChanged) -> anyhow::Result<()> {
        let routing = format!("access.{}.open_changed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredAccessManifestAttached> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredAccessManifestAttached) -> anyhow::Result<()> {
        let routing = format!("access.{}.manifest_attached", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredAccessManifestDetached> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredAccessManifestDetached) -> anyhow::Result<()> {
        let routing = format!("access.{}.manifest_detached", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredAccessStatusChanged> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredAccessStatusChanged) -> anyhow::Result<()> {
        let routing = format!("access.{}.status_changed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredAccessRuleChanged> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredAccessRuleChanged) -> anyhow::Result<()> {
        let routing = format!("access.{}.rule_changed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredManifestCreated> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredManifestCreated) -> anyhow::Result<()> {
        let routing = format!("manifest.{}.created", item.manifest_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredManifestRenamed> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredManifestRenamed) -> anyhow::Result<()> {
        let routing = format!("manifest.{}.renamed", item.manifest_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredManifestCharactersAdded> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredManifestCharactersAdded) -> anyhow::Result<()> {
        let routing = format!("manifest.{}.characters_added", item.manifest_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredManifestCharactersRemoved> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredManifestCharactersRemoved) -> anyhow::Result<()> {
        let routing = format!("manifest.{}.characters_removed", item.manifest_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredManifestDeleted> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredManifestDeleted) -> anyhow::Result<()> {
        let routing = format!("manifest.{}.deleted", item.manifest_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredCharacterCreated> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredCharacterCreated) -> anyhow::Result<()> {
        let routing = format!("character.{}.created", item.character_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredCharacterUpdated> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredCharacterUpdated) -> anyhow::Result<()> {
        let routing = format!("character.{}.updated", item.character_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredMetadataChanged> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredMetadataChanged) -> anyhow::Result<()> {
        let routing = format!("metadata.{}.changed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredLayoutSectionAdded> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredLayoutSectionAdded) -> anyhow::Result<()> {
        let routing = format!("layout.{}.section_added", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredLayoutSectionRemoved> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredLayoutSectionRemoved) -> anyhow::Result<()> {
        let routing = format!("layout.{}.section_removed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredLayoutUninstalled> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredLayoutUninstalled) -> anyhow::Result<()> {
        let routing = format!("layout.{}.uninstalled", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredLayoutModuleAdded> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredLayoutModuleAdded) -> anyhow::Result<()> {
        let routing = format!("layout.{}.module_added", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredLayoutModuleRemoved> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredLayoutModuleRemoved) -> anyhow::Result<()> {
        let routing = format!("layout.{}.module_removed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredLayoutModuleSectionMigrated> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredLayoutModuleSectionMigrated) -> anyhow::Result<()> {
        let routing = format!("layout.{}.module_section_migrated", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredVariantRegistered> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredVariantRegistered) -> anyhow::Result<()> {
        let routing = format!("variant.{}.registered", item.variant_object_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredPowerGridInstalled> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredPowerGridInstalled) -> anyhow::Result<()> {
        let routing = format!("power_grid.{}.installed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredPowerGridUninstalled> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredPowerGridUninstalled) -> anyhow::Result<()> {
        let routing = format!("power_grid.{}.uninstalled", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredPowerToggled> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredPowerToggled) -> anyhow::Result<()> {
        let routing = format!("power_grid.{}.toggled", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredPowerDrawChanged> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredPowerDrawChanged) -> anyhow::Result<()> {
        let routing = format!("power_grid.{}.draw_changed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelBayInstalled> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredFuelBayInstalled) -> anyhow::Result<()> {
        let routing = format!("fuel_bay.{}.installed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelBayUninstalled> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredFuelBayUninstalled) -> anyhow::Result<()> {
        let routing = format!("fuel_bay.{}.uninstalled", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredGeneratorInstalled> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredGeneratorInstalled) -> anyhow::Result<()> {
        let routing = format!("generator.{}.installed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredGeneratorUninstalled> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredGeneratorUninstalled) -> anyhow::Result<()> {
        let routing = format!("generator.{}.uninstalled", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelBayAttached> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredFuelBayAttached) -> anyhow::Result<()> {
        let routing = format!("fuel_bay.{}.attached", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelBayDetached> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredFuelBayDetached) -> anyhow::Result<()> {
        let routing = format!("fuel_bay.{}.detached", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelLoadDestroyed> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredFuelLoadDestroyed) -> anyhow::Result<()> {
        let routing = format!("fuel.{}.load_destroyed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelBayToggled> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredFuelBayToggled) -> anyhow::Result<()> {
        let routing = format!("fuel_bay.{}.toggled", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelWithdrawn> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredFuelWithdrawn) -> anyhow::Result<()> {
        let routing = format!("fuel.{}.withdrawn", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelSiphoned> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredFuelSiphoned) -> anyhow::Result<()> {
        let routing = format!("fuel.{}.siphoned", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelAdded> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredFuelAdded) -> anyhow::Result<()> {
        let routing = format!("fuel.{}.added", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredGeneratorConnected> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredGeneratorConnected) -> anyhow::Result<()> {
        let routing = format!("generator.{}.connected", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredGeneratorDisconnected> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredGeneratorDisconnected) -> anyhow::Result<()> {
        let routing = format!("generator.{}.disconnected", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredGeneratorToggled> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredGeneratorToggled) -> anyhow::Result<()> {
        let routing = format!("generator.{}.toggled", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredGeneratorOutputChanged> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredGeneratorOutputChanged) -> anyhow::Result<()> {
        let routing = format!("generator.{}.output_changed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredGeneratorFuelTypeChanged> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredGeneratorFuelTypeChanged) -> anyhow::Result<()> {
        let routing = format!("generator.{}.fuel_type_changed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredModuleConnected> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredModuleConnected) -> anyhow::Result<()> {
        let routing = format!("power_module.{}.connected", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredModuleDisconnected> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredModuleDisconnected) -> anyhow::Result<()> {
        let routing = format!("power_module.{}.disconnected", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredModulePriorityChanged> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredModulePriorityChanged) -> anyhow::Result<()> {
        let routing = format!("power_module.{}.priority_changed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredModulePowerSpecChanged> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredModulePowerSpecChanged) -> anyhow::Result<()> {
        let routing = format!("power_module.{}.power_spec_changed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredModuleDesiredStateChanged> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredModuleDesiredStateChanged) -> anyhow::Result<()> {
        let routing = format!("power_module.{}.desired_state_changed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredInventoryInstalled> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredInventoryInstalled) -> anyhow::Result<()> {
        let routing = format!("inventory.{}.installed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredInventoryUninstalled> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredInventoryUninstalled) -> anyhow::Result<()> {
        let routing = format!("inventory.{}.uninstalled", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredFuelItemDeposited> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredFuelItemDeposited) -> anyhow::Result<()> {
        let routing = format!("fuel.{}.item_deposited", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredItemMinted> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredItemMinted) -> anyhow::Result<()> {
        let routing = format!("item.{}.minted", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredItemBurned> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredItemBurned) -> anyhow::Result<()> {
        let routing = format!("item.{}.burned", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredItemDeposited> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredItemDeposited) -> anyhow::Result<()> {
        let routing = format!("item.{}.deposited", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredItemsDeposited> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredItemsDeposited) -> anyhow::Result<()> {
        let routing = format!("items.{}.deposited", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredItemWithdrawn> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredItemWithdrawn) -> anyhow::Result<()> {
        let routing = format!("item.{}.withdrawn", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredItemsWithdrawn> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredItemsWithdrawn) -> anyhow::Result<()> {
        let routing = format!("items.{}.withdrawn", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredItemsDestroyed> for AmqpTransport {
    async fn send(&self, _pipeline: &'static str, item: &StoredItemsDestroyed) -> anyhow::Result<()> {
        let routing = format!("items.{}.destroyed", item.entity_id);
        self.send(routing, item).await
    }
}

#[async_trait]
impl Routing<StoredInventoryMigrated> for AmqpTransport {
    async fn send(
        &self,
        _pipeline: &'static str,
        item: &StoredInventoryMigrated,
    ) -> anyhow::Result<()> {
        let from_routing = format!("inventory.{}.migrated", item.from_entity_id);
        let _ = self.send(from_routing, item).await;

        let to_routing = format!("inventory.{}.migrated", item.to_entity_id);
        self.send(to_routing, item).await
    }
}
