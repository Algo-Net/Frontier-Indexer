use http::Uri;
use std::collections::HashSet;
use std::str::FromStr;
use std::sync::Arc;
use sui_types::TypeTag;
use url::Url;

use move_core_types::account_address::AccountAddress;

use sui_indexer_alt_framework::types::full_checkpoint_content::ExecutedTransaction;
use sui_indexer_alt_framework::types::full_checkpoint_content::ObjectSet;

use sui_types::base_types::MoveObjectType;
use sui_types::coin_registry::Currency;
use sui_types::event::Event;
use sui_types::object::Object;
use sui_types::transaction::Command;
use sui_types::transaction::TransactionDataAPI;

use crate::models::system::TableRegistry;

pub mod config;
pub mod handlers;
pub mod models;
pub mod pipelines;
pub mod sandbox;
pub mod schema;
pub mod transports;

#[cfg(test)]
mod tests;

pub const NOT_MAINNET_PACKAGE: &str = "<not on mainnet>";

pub const MAINNET_REMOTE_STORE_URL: &str = "https://checkpoints.mainnet.sui.io";
pub const MAINNET_RPC_URL: &str = "https://fullnode.mainnet.sui.io:443";

pub const TESTNET_REMOTE_STORE_URL: &str = "https://checkpoints.testnet.sui.io";
pub const TESTNET_RPC_URL: &str = "https://fullnode.testnet.sui.io:443";

const MAINNET_PACKAGES: &[&str] = &[];

const MAINNET_WORLD_PACKAGES: &[&str] = &[];

const TESTNET_PACKAGES: &[&str] = &[];

const TESTNET_WORLD_PACKAGES: &[&str] = &[
    "0x69391a9f041505d76bca1377f013a71c3330512925a2ba8b66585cd459a63c68", // Core v1
    "0xb7e1d0005ca7a53bb38ed60070738dd03372440c4e0a09d43987e7dc46349c12", // Character v1
    "0x2feb4f4e7ddadb053c445426e5104d2482b64f2f8b3803c914cf4974da3b0254", // Metadata v1
    "0xb62f90d0907fc4a76d94b8ff3446ef17f44a203663c6d85945ed54d628042281", // Creation v1
    "0x36c569fed82d786c3fe6edc31e85252df8d6ac585da471f86c2a2b04aeaafc4f", // Variant v1
    "0x83d87ac49045b7a439fb03ea9453bbfa75b783a733a13ae90145fed943e2c72f", // Power v1
    "0x08f6ccd3c9759f6982d9275d4300315f4d3daf58db106435efb344498b5da53d", // Inventory v1
    "0xb97572a176f61aee470d4bd663b90ff5e81e1c3992a36d62f0aca70597661837", // Module v1
    "0x28b3e4df4b981306ca71d4553987ec59fa528c24061ceb53bcaeb86ac4efc6a6", // Killmail v1
    "0x6650288590f434ffcd4d12b00486980cfd686d70da31c72e115847b199dea363", // Currency v1
];

const SUI_PACKAGES: &[&str] = &["0x2"];

pub const SUI_MODULES: &[&str] = &["address_alias"];

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum AppEnv {
    Mainnet,
    Testnet,
}

impl AppEnv {
    pub fn remote_store_url(&self) -> Url {
        let url = match self {
            AppEnv::Mainnet => MAINNET_REMOTE_STORE_URL,
            AppEnv::Testnet => TESTNET_REMOTE_STORE_URL,
        };
        Url::parse(url).expect("Could not parse remote_store_url")
    }

    pub fn fullnode_url(&self) -> Url {
        let url = match self {
            AppEnv::Mainnet => MAINNET_RPC_URL,
            AppEnv::Testnet => TESTNET_RPC_URL,
        };
        Url::parse(url).expect("Could not parse remote_store_url")
    }

    pub fn streaming_url(&self) -> Uri {
        let url = match self {
            AppEnv::Mainnet => MAINNET_RPC_URL,
            AppEnv::Testnet => TESTNET_RPC_URL,
        };
        url.parse::<Uri>().expect("Could not parse streaming_url")
    }
}

#[derive(Clone)]
pub struct AppContext {
    pub env: AppEnv,
    pub tables: Arc<TableRegistry>,

    pub app_packages: Arc<HashSet<AccountAddress>>,
    pub world_packages: Arc<HashSet<AccountAddress>>,
    pub sui_packages: Arc<HashSet<AccountAddress>>,
}

impl AppContext {
    pub fn new(env: AppEnv, tables: TableRegistry) -> Self {
        let app_packages = Self::get_app_package_strings(env)
            .iter()
            .filter_map(|s| AccountAddress::from_str(s).ok())
            .collect();

        let world_packages = Self::get_world_package_strings(env)
            .iter()
            .filter_map(|s| AccountAddress::from_str(s).ok())
            .collect();

        let sui_packages = Self::get_sui_package_strings()
            .iter()
            .filter_map(|s| AccountAddress::from_str(s).ok())
            .collect();

        Self {
            env,
            tables: Arc::new(tables),
            app_packages: Arc::new(app_packages),
            world_packages: Arc::new(world_packages),
            sui_packages: Arc::new(sui_packages),
        }
    }

    fn matches_indexed_move_type(
        t: &MoveObjectType,
        app_addresses: &[AccountAddress],
    ) -> bool {
        if app_addresses.iter().any(|addr| t.address() == *addr) {
            return true;
        }

        if let Some(TypeTag::Struct(coin_tag)) = t.coin_type_maybe() {
            if app_addresses.iter().any(|addr| coin_tag.address == *addr) {
                return true;
            }
        }

        if let Some(tag) = t.other() {
            if Currency::is_currency(tag) {
                if let Some(TypeTag::Struct(inner_tag)) = tag.type_params.first() {
                    if app_addresses.iter().any(|addr| inner_tag.address == *addr) {
                        return true;
                    }
                }
            }
        }

        false
    }

    pub fn is_indexed_tx(&self, tx: &ExecutedTransaction, checkpoint_objects: &ObjectSet) -> bool {
        let app_addresses = self.package_addresses();
        let app_packages = self.package_ids();

        let has_app_input = tx.input_objects(checkpoint_objects).any(|obj| {
            obj.data
                .type_()
                .map(|t| Self::matches_indexed_move_type(t, &app_addresses))
                .unwrap_or_default()
        });

        if has_app_input {
            return true;
        }

        let has_app_output = tx.output_objects(checkpoint_objects).any(|obj| {
            obj.data
                .type_()
                .map(|t| Self::matches_indexed_move_type(t, &app_addresses))
                .unwrap_or_default()
        });

        if has_app_output {
            return true;
        }

        let touches_registered_table =
            tx.effects
                .all_changed_objects()
                .iter()
                .any(|(entry, _, _)| self.tables.contains(&entry.0.to_canonical_string(true)));

        if touches_registered_table {
            return true;
        }

        if let Some(events) = &tx.events {
            let has_app_event = events.data.iter().any(|event| {
                app_addresses
                    .iter()
                    .any(|addr| event.type_.address == *addr)
            });

            if has_app_event {
                return true;
            }
        }

        let txn_kind = tx.transaction.kind();

        txn_kind.iter_commands().any(|cmd| {
            if let Command::MoveCall(move_call) = cmd {
                let is_app_call = app_packages.iter().any(|pkg| *pkg == move_call.package);
                let is_sui_call = self.is_sui_module_call(move_call);
                is_app_call || is_sui_call
            } else {
                false
            }
        })
    }

    pub fn is_world_event(&self, event: &Event, module_name: &str, event_name: &str) -> bool {
        let tag = &event.type_;

        if tag.module.as_str() != module_name {
            return false;
        }

        if tag.name.as_str() != event_name {
            return false;
        }

        self.world_packages.contains(&tag.address)
    }

    pub fn is_world_object(&self, obj: &Object, module_name: &str, struct_name: &str) -> bool {
        let Some(move_type) = obj.type_() else {
            return false;
        };

        let Some(tag) = move_type.other() else {
            return false;
        };

        if tag.module.as_str() != module_name {
            return false;
        }

        if tag.name.as_str() != struct_name {
            return false;
        }

        self.world_packages.contains(&tag.address)
    }

    pub fn is_world_struct(&self, tag: &TypeTag, module_name: &str, struct_name: &str) -> bool {
        let TypeTag::Struct(s_tag) = tag else {
            return false;
        };

        if s_tag.module.as_str() != module_name {
            return false;
        }

        if s_tag.name.as_str() != struct_name {
            return false;
        }

        self.world_packages.contains(&s_tag.address)
    }

    pub fn is_world_dynamic_field(
        &self,
        obj: &Object,
        key_mod: &str,
        key_struct: &str,
        val_mod: &str,
        val_struct: &str,
    ) -> bool {
        let Some(move_type) = obj.type_() else {
            return false;
        };

        if !move_type.is_dynamic_field() {
            return false;
        }

        let params = move_type.type_params();
        if params.len() != 2 {
            return false;
        }

        self.is_world_struct(params[0].as_ref(), key_mod, key_struct)
            && self.is_world_struct(params[1].as_ref(), val_mod, val_struct)
    }

    pub fn is_world_entity_df_key(&self, obj: &Object, key_struct: &str) -> bool {
        let Some(move_type) = obj.type_() else {
            return false;
        };

        if !move_type.is_dynamic_field() {
            return false;
        }

        let params = move_type.type_params();
        if params.len() != 2 {
            return false;
        }

        self.is_world_struct(params[0].as_ref(), "entity", key_struct)
    }

    pub fn is_world_component(&self, obj: &Object, module_name: &str, struct_name: &str) -> bool {
        let Some(move_type) = obj.type_() else {
            return false;
        };

        if !move_type.is_dynamic_field() {
            return false;
        }

        let params = move_type.type_params();
        if params.len() != 2 {
            return false;
        }

        if !self.is_world_struct(params[0].as_ref(), "entity", "ComponentKey") {
            return false;
        }

        let TypeTag::Struct(comp_tag) = params[1].as_ref() else {
            return false;
        };

        if comp_tag.module.as_str() != "component"
            || comp_tag.name.as_str() != "Component"
            || !self.world_packages.contains(&comp_tag.address)
            || comp_tag.type_params.len() != 1
        {
            return false;
        }

        self.is_world_struct(&comp_tag.type_params[0], module_name, struct_name)
    }

    pub fn is_world_coin(&self, obj: &Object, module_name: &str, struct_name: &str) -> bool {
        let Some(move_type) = obj.type_() else {
            return false;
        };

        let Some(coin_type) = move_type.coin_type_maybe() else {
            return false;
        };

        self.is_world_struct(&coin_type, module_name, struct_name)
    }

    pub fn is_world_coin_currency(
        &self,
        obj: &Object,
        module_name: &str,
        struct_name: &str,
    ) -> bool {
        let Some(move_type) = obj.type_() else {
            return false;
        };

        let Some(tag) = move_type.other() else {
            return false;
        };

        if !Currency::is_currency(tag) || tag.type_params.len() != 1 {
            return false;
        }

        self.is_world_struct(&tag.type_params[0], module_name, struct_name)
    }

    pub fn is_sui_event(&self, event: &Event, module_name: &str, event_name: &str) -> bool {
        let tag = &event.type_;

        if tag.module.as_str() != module_name {
            return false;
        }

        if tag.name.as_str() != event_name {
            return false;
        }

        self.sui_packages.contains(&tag.address)
    }

    pub fn is_sui_object(&self, obj: &Object, module_name: &str, struct_name: &str) -> bool {
        let Some(move_type) = obj.type_() else {
            return false;
        };

        let Some(tag) = move_type.other() else {
            return false;
        };

        if tag.module.as_str() != module_name {
            return false;
        }

        if tag.name.as_str() != struct_name {
            return false;
        }

        self.sui_packages.contains(&tag.address)
    }

    pub fn is_sui_struct(&self, tag: &TypeTag, module_name: &str, struct_name: &str) -> bool {
        let TypeTag::Struct(s_tag) = tag else {
            return false;
        };

        if s_tag.module.as_str() != module_name {
            return false;
        }

        if s_tag.name.as_str() != struct_name {
            return false;
        }

        self.sui_packages.contains(&s_tag.address)
    }

    fn is_sui_module_call(&self, move_call: &sui_types::transaction::ProgrammableMoveCall) -> bool {
        if !SUI_MODULES.contains(&move_call.module.as_str()) {
            return false;
        }

        self.sui_packages.contains(&move_call.package)
    }

    fn get_app_package_strings(env: AppEnv) -> Vec<&'static str> {
        if let Some(app) = sandbox::app_packages() {
            return app.to_vec();
        }

        let app_packages = match env {
            AppEnv::Mainnet => MAINNET_PACKAGES,
            AppEnv::Testnet => TESTNET_PACKAGES,
        };

        app_packages.to_vec()
    }

    fn get_world_package_strings(env: AppEnv) -> Vec<&'static str> {
        if let Some(world) = sandbox::world_packages() {
            return world.to_vec();
        }

        let world_packages = match env {
            AppEnv::Mainnet => MAINNET_WORLD_PACKAGES,
            AppEnv::Testnet => TESTNET_WORLD_PACKAGES,
        };

        world_packages.to_vec()
    }

    fn get_sui_package_strings() -> Vec<&'static str> {
        SUI_PACKAGES.to_vec()
    }

    fn get_all_package_strings(env: AppEnv) -> Vec<&'static str> {
        if let (Some(app), Some(world)) = (sandbox::app_packages(), sandbox::world_packages()) {
            let mut all = app.to_vec();
            all.extend_from_slice(world);
            return all;
        }

        let (app_packages, world_packages) = match env {
            AppEnv::Mainnet => (MAINNET_PACKAGES, MAINNET_WORLD_PACKAGES),
            AppEnv::Testnet => (TESTNET_PACKAGES, TESTNET_WORLD_PACKAGES),
        };

        let mut all_packages = app_packages.to_vec();

        for &world_package in world_packages {
            if world_package != NOT_MAINNET_PACKAGE {
                all_packages.push(world_package);
            }
        }

        all_packages
    }

    fn package_ids(&self) -> Vec<sui_types::base_types::ObjectID> {
        use std::str::FromStr;
        use sui_types::base_types::ObjectID;

        Self::get_all_package_strings(self.env)
            .iter()
            .map(|pkg| ObjectID::from_str(pkg).unwrap())
            .collect()
    }

    fn package_addresses(&self) -> Vec<move_core_types::account_address::AccountAddress> {
        use move_core_types::account_address::AccountAddress;
        use std::str::FromStr;

        Self::get_all_package_strings(self.env)
            .iter()
            .map(|pkg| AccountAddress::from_str(pkg).unwrap())
            .collect()
    }
}
