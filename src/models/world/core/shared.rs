use anyhow::Context;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sui_sdk_types::Address;
use sui_types::object::{Object, Owner};

use crate::handlers::EventMeta;
use crate::models::MoveTypeName;

const ZERO_ADDRESS: &str = "0x0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MoveEmpty {
    pub dummy_field: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MoveEntityKey {
    pub id: u64,
    pub tenant: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MoveComponentKey(pub u64);

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MoveComponent<T> {
    pub version: u64,
    pub inner: T,
    pub name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MoveVecSet<T> {
    pub contents: Vec<T>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MoveLinkedTable<K> {
    pub id: Address,
    pub size: u64,
    pub head: Option<K>,
    pub tail: Option<K>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MoveLinkedTableNode<K, V> {
    pub prev: Option<K>,
    pub next: Option<K>,
    pub value: V,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MoveRequirement {
    pub type_name: MoveTypeName,
    pub component_id: Option<u64>,
    pub data: Vec<u8>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MoveAction {
    pub requirements: Vec<MoveRequirement>,
    pub version: u64,
}

pub fn owner_address_and_kind(owner: &Owner) -> (String, String) {
    match owner {
        Owner::AddressOwner(addr) => (addr.to_string(), "address".to_string()),
        Owner::ConsensusAddressOwner { owner, .. } => (owner.to_string(), "address".to_string()),
        Owner::ObjectOwner(addr) => (addr.to_string(), "object".to_string()),
        Owner::Shared { .. } => (ZERO_ADDRESS.to_string(), "shared".to_string()),
        Owner::Immutable => (ZERO_ADDRESS.to_string(), "immutable".to_string()),
        Owner::Party { .. } => (ZERO_ADDRESS.to_string(), "party".to_string()),
    }
}

pub fn object_owner_id(obj: &Object) -> anyhow::Result<String> {
    match &obj.owner {
        Owner::ObjectOwner(addr) => Ok(addr.to_string()),
        _ => anyhow::bail!("Expected ObjectOwner on dynamic field object {}", obj.id()),
    }
}

pub fn timestamp_from_meta(meta: &EventMeta) -> anyhow::Result<DateTime<Utc>> {
    DateTime::from_timestamp_millis(meta.checkpoint_timestamp_ms())
        .context("Failed to convert checkpoint timestamp to DateTime")
}
