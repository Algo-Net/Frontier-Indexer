use bigdecimal::BigDecimal;
use clap::Parser;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

use move_core_types::account_address::AccountAddress;
use move_core_types::identifier::Identifier;
use move_core_types::language_storage::StructTag;
use prometheus::Registry;
use sui_indexer_alt_framework::pipeline::Processor;
use sui_indexer_alt_framework::pipeline::sequential::Handler;
use sui_sdk_types::Address;
use sui_types::TypeTag;
use sui_types::base_types::{
    MoveObjectType, ObjectID, SequenceNumber, SuiAddress, TransactionDigest,
};
use sui_types::collection_types::{Entry, VecMap};
use sui_types::dynamic_field::Field;
use sui_types::event::Event;
use sui_types::id::UID;
use sui_types::object::{MoveObject, Object, ObjectPermissions, Owner, Party};

use crate::config::{AppConfig, IngestionSource, Package, SandboxEnv};
use crate::handlers::Emitter;
use crate::handlers::system::{
    AddressAliasHandler, UntrackedWorldPackageUpgrade, WorldPackageUpgradeHandler,
    dedup_latest_address_aliases,
};
use crate::handlers::world::{
    EntityAction, EntityDockedHandler, EntityHandler, EntityUndockedHandler, is_newer,
};
use crate::models::MoveTypeName;
use crate::models::system::{AddressAliases, StoredTableRecord, TableRegistry};
use crate::models::world::core::shared::{object_owner_id, owner_address_and_kind};
use crate::models::world::{
    MoveAction, MoveComponent, MoveComponentKey, MoveDrawKind, MoveEmpty, MoveEntity,
    MoveEntityDocked, MoveEntityKey, MoveEntityUndocked, MoveKillmail, MoveKillmailKey,
    MoveLossType, MovePolicy, MovePolicyStatus, MoveQuantityKind, MoveRequirement, MoveRuleKey,
    MoveValue, MoveVariant, MoveVariantKey, MoveVecSet, StoredEntity,
};
use crate::pipelines::{PipelineConfig, is_pipeline_enabled};
use crate::transports::{TestTransport, Transport};
use crate::{AppContext, AppEnv};

#[test]
fn pipelines_toml_loads_all_87_pipelines() {
    let cfg = PipelineConfig::from_file(Path::new("./pipelines.toml")).unwrap();
    assert_eq!(cfg.pipelines.len(), 87);
    assert_eq!(cfg.pipelines.get("address_aliases"), Some(&false));
    assert_eq!(cfg.pipelines.get("transaction_digests"), Some(&true));
    assert_eq!(cfg.pipelines.get("world_package_upgrades"), Some(&false));
    assert_eq!(cfg.pipelines.get("entities"), Some(&true));
    assert_eq!(cfg.pipelines.get("entity_dockings"), Some(&true));
    assert_eq!(cfg.pipelines.get("entity_docked"), Some(&true));
    assert_eq!(cfg.pipelines.get("entity_undocked"), Some(&true));
    assert_eq!(cfg.pipelines.get("power_grids"), Some(&true));
    assert_eq!(cfg.pipelines.get("inventories"), Some(&true));
    assert_eq!(cfg.pipelines.get("items_deposited"), Some(&true));
    assert_eq!(cfg.pipelines.get("items_withdrawn"), Some(&true));
    assert_eq!(cfg.pipelines.get("items_destroyed"), Some(&true));
    assert_eq!(cfg.pipelines.get("killmails"), Some(&true));
    assert_eq!(cfg.pipelines.get("eve_treasury"), Some(&false));
    assert_eq!(cfg.pipelines.get("eve_currency"), Some(&false));
    assert_eq!(cfg.pipelines.get("eve_coins"), Some(&false));
    assert_eq!(cfg.pipelines.get("eve_coin_flows"), Some(&false));
}

#[test]
fn testnet_world_packages_contains_all_19_c8_packages() {
    let ctx = AppContext::new(AppEnv::Testnet, TableRegistry::empty());
    assert_eq!(ctx.world_packages.len(), 19);

    let expected = [
        "0x69391a9f041505d76bca1377f013a71c3330512925a2ba8b66585cd459a63c68",
        "0x229a60f49a128e566b5a9b38de03cb5509a7affac5a4807854f0555e5f0c421f",
        "0xb7e1d0005ca7a53bb38ed60070738dd03372440c4e0a09d43987e7dc46349c12",
        "0x71610402423d68b6ae2a6ac42acbafeddb5b39feb59663b3223e83d2b9fde710",
        "0x2feb4f4e7ddadb053c445426e5104d2482b64f2f8b3803c914cf4974da3b0254",
        "0x06fef82b2ea3805244db8d36345bc765aa77dbd5929b556b42b29abba6a91c17",
        "0xb62f90d0907fc4a76d94b8ff3446ef17f44a203663c6d85945ed54d628042281",
        "0x93375adfa778e1a85bf752b6a82980489dfd34475839060e14764bcacb06bbb8",
        "0x36c569fed82d786c3fe6edc31e85252df8d6ac585da471f86c2a2b04aeaafc4f",
        "0xff08d0138afc5ca4eaae8f0b100bb917c8acc8aad81a62f8a96f1018997a1b17",
        "0x83d87ac49045b7a439fb03ea9453bbfa75b783a733a13ae90145fed943e2c72f",
        "0xca40c5f12024dc2e0328888a2ab45d5ebfe613299d34cad15d8e52449ccefda9",
        "0x08f6ccd3c9759f6982d9275d4300315f4d3daf58db106435efb344498b5da53d",
        "0x288461f0e286dd917213633966543fa2bf7fe0946e81807b3f1a192b982afe41",
        "0xb97572a176f61aee470d4bd663b90ff5e81e1c3992a36d62f0aca70597661837",
        "0x2584505e923d0fe754b908132e26f25b64c0d74c1f377900b1c73ee11c3d2b21",
        "0x28b3e4df4b981306ca71d4553987ec59fa528c24061ceb53bcaeb86ac4efc6a6",
        "0x0eca57223767c8b876ca324a33658977e163c039995dc29f07d7e9a982338cf2",
        "0x6650288590f434ffcd4d12b00486980cfd686d70da31c72e115847b199dea363",
    ];

    for addr in expected {
        let parsed = AccountAddress::from_str(addr).unwrap();
        assert!(ctx.world_packages.contains(&parsed));
    }
}

#[test]
fn unsigned_u64_u128_and_signed_i128_bigdecimal_precision() {
    let high_bit_component_id: u64 = u64::MAX - 42;
    let dec_u64 = BigDecimal::from(high_bit_component_id);
    assert_eq!(dec_u64.to_string(), "18446744073709551573");

    let total_eve_supply: u64 = 10_000_000_000u64 * 1_000_000_000u64;
    let dec_eve = BigDecimal::from(total_eve_supply);
    assert_eq!(dec_eve.to_string(), "10000000000000000000");

    let neg_delta: i128 = -(total_eve_supply as i128);
    let dec_delta = BigDecimal::from(neg_delta);
    assert_eq!(dec_delta.to_string(), "-10000000000000000000");

    let max_u128 = BigDecimal::from(u128::MAX);
    assert_eq!(
        max_u128.to_string(),
        "340282366920938463463374607431768211455"
    );
}

#[test]
fn version_ordering_deduplicates_same_checkpoint_mutations() {
    assert!(is_newer((100, 5), (100, 4)));
    assert!(is_newer((100, 5), (100, 5)));
    assert!(!is_newer((100, 4), (100, 5)));
    assert!(is_newer((101, 1), (100, 999)));
    assert!(!is_newer((99, 999), (100, 1)));

    let ctx = AppContext::new(AppEnv::Testnet, TableRegistry::empty());
    let handler = EntityHandler::new(&ctx, vec![]);
    let mut batch: HashMap<String, EntityAction> = HashMap::new();

    let v1 = EntityAction::Upsert {
        data: StoredEntity {
            id: "0xabc".to_string(),
            version: 1,
            item_id: "100".to_string(),
            tenant: "c8".to_string(),
            access_cap_id: None,
            component_ids: vec![BigDecimal::from(1u64)],
            checkpoint_updated: 500,
        },
        object_version: 2,
    };

    let v2 = EntityAction::Upsert {
        data: StoredEntity {
            id: "0xabc".to_string(),
            version: 1,
            item_id: "100".to_string(),
            tenant: "c8".to_string(),
            access_cap_id: Some("0xcap".to_string()),
            component_ids: vec![BigDecimal::from(1u64), BigDecimal::from(u64::MAX)],
            checkpoint_updated: 500,
        },
        object_version: 3,
    };

    let stale = EntityAction::Upsert {
        data: StoredEntity {
            id: "0xabc".to_string(),
            version: 1,
            item_id: "100".to_string(),
            tenant: "c8".to_string(),
            access_cap_id: None,
            component_ids: vec![],
            checkpoint_updated: 500,
        },
        object_version: 1,
    };

    handler.batch(&mut batch, vec![v1, v2, stale].into_iter());

    let EntityAction::Upsert {
        data,
        object_version,
    } = batch.get("0xabc").unwrap()
    else {
        panic!("Expected Upsert");
    };
    assert_eq!(*object_version, 3);
    assert_eq!(data.access_cap_id.as_deref(), Some("0xcap"));
    assert_eq!(data.component_ids.len(), 2);

    let del = EntityAction::Delete {
        id: "0xabc".to_string(),
        checkpoint_updated: 500,
        object_version: 4,
    };
    handler.batch(&mut batch, vec![del].into_iter());
    assert!(matches!(
        batch.get("0xabc"),
        Some(EntityAction::Delete {
            object_version: 4,
            ..
        })
    ));
}

#[test]
fn bcs_deserializes_empty_move_structs_and_v1_layouts() {
    let field_empty = Field {
        id: UID::new(ObjectID::ZERO),
        name: MoveComponentKey(u64::MAX),
        value: MoveComponent {
            version: 1,
            inner: MoveEmpty { dummy_field: false },
            name: Some("main_bay".to_string()),
        },
    };
    let bytes = bcs::to_bytes(&field_empty).unwrap();
    let decoded: Field<MoveComponentKey, MoveComponent<MoveEmpty>> =
        bcs::from_bytes(&bytes).unwrap();
    assert_eq!(decoded.name.0, u64::MAX);
    assert!(!decoded.value.inner.dummy_field);
    assert_eq!(decoded.value.name.as_deref(), Some("main_bay"));

    let action = MoveAction {
        requirements: vec![
            MoveRequirement {
                type_name: MoveTypeName {
                    name: "69391a9f041505d76bca1377f013a71c3330512925a2ba8b66585cd459a63c68::access_cap::Owner".to_string(),
                },
                component_id: None,
                data: vec![0x00],
            },
            MoveRequirement {
                type_name: MoveTypeName {
                    name: "08f6ccd3c9759f6982d9275d4300315f4d3daf58db106435efb344498b5da53d::inventory::Deposit".to_string(),
                },
                component_id: Some(u64::MAX),
                data: vec![0xde, 0xad],
            },
        ],
        version: 1,
    };
    let action_bytes = bcs::to_bytes(&action).unwrap();
    let decoded_action: MoveAction = bcs::from_bytes(&action_bytes).unwrap();
    let reversed: Vec<_> = decoded_action.requirements.iter().rev().collect();
    assert_eq!(reversed[0].component_id, Some(u64::MAX));
    assert_eq!(reversed[1].component_id, None);
    let (pkg, module, struct_name) = reversed[0].type_name.to_components().unwrap();
    assert_eq!(
        pkg,
        "0x08f6ccd3c9759f6982d9275d4300315f4d3daf58db106435efb344498b5da53d"
    );
    assert_eq!(module, "inventory");
    assert_eq!(struct_name, "Deposit");
}

#[test]
fn bcs_deserializes_killmail_policy_entity_and_variant() {
    #[derive(serde::Serialize)]
    struct SerEntity {
        id: Address,
        version: u64,
        key: MoveEntityKey,
        access_cap_id: Option<Address>,
        component_ids: MoveVecSet<u64>,
    }

    let ent = SerEntity {
        id: Address::ZERO,
        version: 1,
        key: MoveEntityKey {
            id: 42,
            tenant: "c8".to_string(),
        },
        access_cap_id: None,
        component_ids: MoveVecSet {
            contents: vec![1, u64::MAX],
        },
    };
    let dec_ent: MoveEntity = bcs::from_bytes(&bcs::to_bytes(&ent).unwrap()).unwrap();
    assert_eq!(dec_ent.key.id, 42);
    assert_eq!(dec_ent.component_ids.contents, vec![1, u64::MAX]);

    #[derive(serde::Serialize)]
    struct SerKillmail {
        id: Address,
        version: u64,
        key_tenant: String,
        key_id: u64,
        killer_id: MoveEntityKey,
        victim_id: MoveEntityKey,
        reported_by: MoveEntityKey,
        kill_timestamp: u64,
        loss_type: MoveLossType,
        solar_system_id: MoveEntityKey,
    }

    let km = SerKillmail {
        id: Address::ZERO,
        version: 1,
        key_tenant: "c8".to_string(),
        key_id: 999,
        killer_id: MoveEntityKey {
            id: 1,
            tenant: "c8".to_string(),
        },
        victim_id: MoveEntityKey {
            id: 2,
            tenant: "c8".to_string(),
        },
        reported_by: MoveEntityKey {
            id: 3,
            tenant: "c8".to_string(),
        },
        kill_timestamp: 1_700_000_000,
        loss_type: MoveLossType::Structure,
        solar_system_id: MoveEntityKey {
            id: 30000142,
            tenant: "c8".to_string(),
        },
    };
    let dec_km: MoveKillmail = bcs::from_bytes(&bcs::to_bytes(&km).unwrap()).unwrap();
    let MoveKillmailKey {
        tenant,
        killmail_id,
    } = dec_km.key;
    assert_eq!(tenant, "c8");
    assert_eq!(killmail_id, 999);
    assert_eq!(dec_km.loss_type.as_ref(), "STRUCTURE");
    assert_eq!(MoveDrawKind::Elastic.as_ref(), "ELASTIC");
    assert_eq!(MoveQuantityKind::Mass.as_ref(), "MASS");

    #[derive(serde::Serialize)]
    struct SerPolicy {
        version: u64,
        open: bool,
        status: MovePolicyStatus,
        manifest: Option<Address>,
        rules: VecMap<MoveRuleKey, Vec<MoveRequirement>>,
    }

    let pol = SerPolicy {
        version: 1,
        open: true,
        status: MovePolicyStatus::Abandoned,
        manifest: Some(Address::ZERO),
        rules: VecMap {
            contents: vec![Entry {
                key: MoveRuleKey {
                    permission: "0x1::m::P".to_string(),
                    action: None,
                },
                value: vec![],
            }],
        },
    };
    let dec_pol: MovePolicy = bcs::from_bytes(&bcs::to_bytes(&pol).unwrap()).unwrap();
    assert!(dec_pol.open);
    assert_eq!(dec_pol.status.as_ref(), "ABANDONED");
    assert_eq!(dec_pol.rules.contents.len(), 1);

    #[derive(serde::Serialize)]
    struct SerVal {
        magnitude: u128,
        negative: bool,
    }
    #[derive(serde::Serialize)]
    struct SerVariant {
        id: Address,
        key: MoveVariantKey,
        decimals: u8,
        unit_volume: u64,
        values: VecMap<u32, SerVal>,
    }

    let var = SerVariant {
        id: Address::ZERO,
        key: MoveVariantKey {
            tenant: "c8".to_string(),
            type_id: 1001,
            variant_id: u64::MAX,
        },
        decimals: 9,
        unit_volume: 500_000_000,
        values: VecMap {
            contents: vec![Entry {
                key: 7,
                value: SerVal {
                    magnitude: u128::MAX,
                    negative: true,
                },
            }],
        },
    };
    let dec_var: MoveVariant = bcs::from_bytes(&bcs::to_bytes(&var).unwrap()).unwrap();
    assert_eq!(dec_var.key.variant_id, u64::MAX);
    let MoveValue {
        magnitude,
        negative,
    } = dec_var.values.contents[0].value;
    assert_eq!(magnitude, u128::MAX);
    assert!(negative);
}

#[test]
fn table_registry_cache_respects_checkpoint_and_field_name() {
    let reg = TableRegistry::empty();
    let rec1 = StoredTableRecord {
        table_id: "0xtable".to_string(),
        parent_id: "0xentity_a".to_string(),
        package_id: "0x08f6ccd3c9759f6982d9275d4300315f4d3daf58db106435efb344498b5da53d"
            .to_string(),
        module_name: "inventory".to_string(),
        struct_name: "Inventory".to_string(),
        field_name: "balances".to_string(),
        key_type: "variant::variant::VariantKey".to_string(),
        value_type: "inventory::item::Balance".to_string(),
        checkpoint_updated: 100,
    };
    reg.cache_table(&rec1);
    assert_eq!(
        reg.get_record("0xtable").unwrap().parent_id,
        "0xentity_a"
    );

    let mut rec_stale = rec1.clone();
    rec_stale.parent_id = "0xentity_old".to_string();
    rec_stale.checkpoint_updated = 99;
    reg.cache_table(&rec_stale);
    assert_eq!(
        reg.get_record("0xtable").unwrap().parent_id,
        "0xentity_a"
    );

    let mut rec_migrated = rec1.clone();
    rec_migrated.parent_id = "0xentity_b".to_string();
    rec_migrated.checkpoint_updated = 100;
    reg.cache_table(&rec_migrated);
    let updated = reg.get_record("0xtable").unwrap();
    assert_eq!(updated.parent_id, "0xentity_b");
    assert_eq!(updated.field_name, "balances");
}

#[test]
fn bcs_deserializes_entity_docking_events() {
    #[derive(serde::Serialize)]
    struct SerDockEvent {
        target_id: Address,
        chaser_id: Address,
    }

    let target =
        Address::from_str("0x69391a9f041505d76bca1377f013a71c3330512925a2ba8b66585cd459a63c68")
            .unwrap();
    let chaser =
        Address::from_str("0x229a60f49a128e566b5a9b38de03cb5509a7affac5a4807854f0555e5f0c421f")
            .unwrap();

    let payload = SerDockEvent {
        target_id: target,
        chaser_id: chaser,
    };
    let bytes = bcs::to_bytes(&payload).unwrap();

    let docked: MoveEntityDocked = bcs::from_bytes(&bytes).unwrap();
    assert_eq!(docked.target_id, target);
    assert_eq!(docked.chaser_id, chaser);

    let undocked: MoveEntityUndocked = bcs::from_bytes(&bytes).unwrap();
    assert_eq!(undocked.target_id, target);
    assert_eq!(undocked.chaser_id, chaser);

    assert_eq!(EntityDockedHandler::NAME, "entity_docked");
    assert_eq!(EntityUndockedHandler::NAME, "entity_undocked");
}

#[test]
fn world_package_monitor_detects_and_reports_untracked_upgrades() {
    let ctx = AppContext::new(AppEnv::Testnet, TableRegistry::empty());
    let registry = Registry::new_custom(Some("frontier".into()), None).unwrap();
    let handler = WorldPackageUpgradeHandler::new(&ctx, &registry).unwrap();

    assert_eq!(WorldPackageUpgradeHandler::NAME, "world_package_upgrades");
    assert!(
        registry
            .gather()
            .iter()
            .all(|mf| mf.name() != "frontier_untracked_world_package_upgrade")
    );

    let core_v1 = AccountAddress::from_str(
        "0x69391a9f041505d76bca1377f013a71c3330512925a2ba8b66585cd459a63c68",
    )
    .unwrap();
    let core_v2 = AccountAddress::from_str(
        "0x229a60f49a128e566b5a9b38de03cb5509a7affac5a4807854f0555e5f0c421f",
    )
    .unwrap();
    let core_v3 = AccountAddress::from_str(
        "0xaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    )
    .unwrap();
    let unrelated_v1 = AccountAddress::from_str(
        "0xbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
    )
    .unwrap();

    assert!(!handler.is_untracked_world_upgrade(core_v1, core_v1, 1));
    assert!(!handler.is_untracked_world_upgrade(core_v1, core_v2, 2));
    assert!(!handler.is_untracked_world_upgrade(unrelated_v1, core_v3, 2));
    assert!(handler.is_untracked_world_upgrade(core_v1, core_v3, 3));

    let upgrade = UntrackedWorldPackageUpgrade {
        original_package_id: core_v1.to_canonical_string(true),
        new_package_id: core_v3.to_canonical_string(true),
        version: 3,
        checkpoint: 425_000_000,
    };
    handler.record_upgrade(&upgrade);

    let families = registry.gather();
    let family = families
        .iter()
        .find(|mf| mf.name() == "frontier_untracked_world_package_upgrade")
        .unwrap();
    let metrics = family.get_metric();
    assert_eq!(metrics.len(), 1);
    assert_eq!(metrics[0].get_gauge().value(), 425_000_000.0);
}

fn synthetic_move_object(type_str: &str, owner: Owner) -> Object {
    let tag = StructTag::from_str(type_str).unwrap();
    let move_type = MoveObjectType::from(tag);
    let move_obj = unsafe {
        MoveObject::new_from_execution_with_limit(
            move_type,
            true,
            SequenceNumber::from_u64(1),
            vec![0u8; 32],
            256 * 1024,
        )
        .unwrap()
    };
    Object::new_move(move_obj, owner, TransactionDigest::ZERO)
}

#[tokio::test]
async fn emitter_with_no_transports_is_noop() {
    let emitter: Emitter<String> = Emitter::new(vec![]);
    let batch = vec!["item-1".to_string(), "item-2".to_string()];
    emitter.dispatch("entities", &batch);
    let empty: Vec<String> = vec![];
    emitter.dispatch("entities", &empty);
}

#[tokio::test]
async fn emitter_delivers_vec_and_hashmap_batches_in_fifo_order() {
    let recorder = TestTransport::recording();
    let transports: Vec<Arc<dyn Transport<String>>> = vec![recorder.clone()];
    let emitter = Emitter::new(transports);

    let empty: Vec<String> = vec![];
    emitter.dispatch("entities", &empty);
    emitter.dispatch("entities", &vec!["first".to_string(), "second".to_string()]);
    emitter.dispatch("entities", &vec!["third".to_string()]);

    let delivered = recorder.wait_for_count(3, Duration::from_secs(2)).await;
    assert_eq!(
        delivered,
        vec![
            ("entities", serde_json::json!("first")),
            ("entities", serde_json::json!("second")),
            ("entities", serde_json::json!("third")),
        ]
    );

    let map_recorder = TestTransport::recording();
    let map_transports: Vec<Arc<dyn Transport<u64>>> = vec![map_recorder.clone()];
    let map_emitter = Emitter::new(map_transports);

    let mut map_batch = HashMap::new();
    map_batch.insert("a".to_string(), 10u64);
    map_batch.insert("b".to_string(), 20u64);
    map_emitter.dispatch("power_grids", &map_batch);

    let mut map_values: Vec<u64> = map_recorder
        .wait_for_count(2, Duration::from_secs(2))
        .await
        .into_iter()
        .map(|(pipeline, val)| {
            assert_eq!(pipeline, "power_grids");
            val.as_u64().unwrap()
        })
        .collect();
    map_values.sort();
    assert_eq!(map_values, vec![10, 20]);
}

#[tokio::test]
async fn emitter_isolates_transport_failures() {
    let failing = TestTransport::failing("simulated broker error");
    let healthy = TestTransport::recording();
    let transports: Vec<Arc<dyn Transport<String>>> = vec![failing, healthy.clone()];
    let emitter = Emitter::new(transports);

    emitter.dispatch(
        "entity_docked",
        &vec!["dock-1".to_string(), "dock-2".to_string()],
    );

    let delivered = healthy.wait_for_count(2, Duration::from_secs(2)).await;
    assert_eq!(
        delivered,
        vec![
            ("entity_docked", serde_json::json!("dock-1")),
            ("entity_docked", serde_json::json!("dock-2")),
        ]
    );
}

#[tokio::test]
async fn emitter_isolates_transport_timeouts() {
    let slow = TestTransport::delayed(Duration::from_secs(7));
    let fast = TestTransport::recording();
    let transports: Vec<Arc<dyn Transport<String>>> = vec![slow.clone(), fast.clone()];
    let emitter = Emitter::new(transports);

    emitter.dispatch("entities", &vec!["one".to_string()]);
    emitter.dispatch("entities", &vec!["two".to_string()]);

    let fast_delivered = fast.wait_for_count(2, Duration::from_secs(8)).await;
    assert_eq!(
        fast_delivered,
        vec![
            ("entities", serde_json::json!("one")),
            ("entities", serde_json::json!("two")),
        ]
    );
    assert!(slow.received().await.is_empty());
}

#[tokio::test]
async fn emitter_drops_batches_without_blocking_when_queue_is_full() {
    let (gate_tx, gate_rx) = tokio::sync::watch::channel(false);
    let blocked = TestTransport::blocking(gate_rx);
    let transports: Vec<Arc<dyn Transport<u64>>> = vec![blocked.clone()];
    let emitter = Emitter::new(transports);

    emitter.dispatch("entities", &vec![0u64]);
    tokio::task::yield_now().await;

    for i in 1..=1_200u64 {
        emitter.dispatch("entities", &vec![i]);
    }

    gate_tx.send(true).unwrap();
    let delivered = blocked.wait_for_count(1_024, Duration::from_secs(5)).await;
    assert!(delivered.len() >= 1_024);
    assert!(delivered.len() <= 1_025);
}

#[test]
fn app_env_urls_match_expected_network_endpoints() {
    assert_eq!(
        AppEnv::Mainnet.remote_store_url().as_str(),
        "https://checkpoints.mainnet.sui.io/"
    );
    assert_eq!(
        AppEnv::Mainnet.fullnode_url().as_str(),
        "https://fullnode.mainnet.sui.io/"
    );
    assert_eq!(
        AppEnv::Mainnet.streaming_url().to_string(),
        "https://fullnode.mainnet.sui.io:443/"
    );
    assert_eq!(
        AppEnv::Mainnet.graphql_url(),
        "https://graphql.mainnet.sui.io/graphql"
    );

    assert_eq!(
        AppEnv::Testnet.remote_store_url().as_str(),
        "https://checkpoints.testnet.sui.io/"
    );
    assert_eq!(
        AppEnv::Testnet.fullnode_url().as_str(),
        "https://fullnode.testnet.sui.io/"
    );
    assert_eq!(
        AppEnv::Testnet.streaming_url().to_string(),
        "https://fullnode.testnet.sui.io:443/"
    );
    assert_eq!(
        AppEnv::Testnet.graphql_url(),
        "https://graphql.testnet.sui.io/graphql"
    );
}

#[test]
fn app_context_matches_world_and_sui_structs_and_events() {
    let ctx = AppContext::new(AppEnv::Testnet, TableRegistry::empty());
    let core_v1 = "0x69391a9f041505d76bca1377f013a71c3330512925a2ba8b66585cd459a63c68";
    let core_v2 = "0x229a60f49a128e566b5a9b38de03cb5509a7affac5a4807854f0555e5f0c421f";
    let unknown_pkg = "0xdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeef";

    let world_tag = TypeTag::Struct(Box::new(
        StructTag::from_str(&format!("{core_v1}::entity::Entity")).unwrap(),
    ));
    let world_v2_tag = TypeTag::Struct(Box::new(
        StructTag::from_str(&format!("{core_v2}::entity::Entity")).unwrap(),
    ));
    let unknown_tag = TypeTag::Struct(Box::new(
        StructTag::from_str(&format!("{unknown_pkg}::entity::Entity")).unwrap(),
    ));
    let sui_tag = TypeTag::Struct(Box::new(StructTag::from_str("0x2::object::ID").unwrap()));

    assert!(ctx.is_world_struct(&world_tag, "entity", "Entity"));
    assert!(ctx.is_world_struct(&world_v2_tag, "entity", "Entity"));
    assert!(!ctx.is_world_struct(&world_tag, "entity", "Other"));
    assert!(!ctx.is_world_struct(&world_tag, "other", "Entity"));
    assert!(!ctx.is_world_struct(&unknown_tag, "entity", "Entity"));
    assert!(!ctx.is_world_struct(&TypeTag::U64, "entity", "Entity"));

    assert!(ctx.is_sui_struct(&sui_tag, "object", "ID"));
    assert!(!ctx.is_sui_struct(&sui_tag, "object", "UID"));
    assert!(!ctx.is_sui_struct(&world_tag, "entity", "Entity"));
    assert!(!ctx.is_sui_struct(&TypeTag::Bool, "object", "ID"));

    let make_event = |type_str: &str| Event {
        package_id: ObjectID::ZERO,
        transaction_module: Identifier::new("entity").unwrap(),
        sender: SuiAddress::ZERO,
        type_: StructTag::from_str(type_str).unwrap(),
        contents: vec![],
    };

    let docked_v1 = make_event(&format!("{core_v1}::entity::EntityDocked"));
    let docked_v2 = make_event(&format!("{core_v2}::entity::EntityDocked"));
    let docked_unknown = make_event(&format!("{unknown_pkg}::entity::EntityDocked"));
    let sui_event = make_event("0x2::address_alias::AddressAliasCreated");

    assert!(ctx.is_world_event(&docked_v1, "entity", "EntityDocked"));
    assert!(ctx.is_world_event(&docked_v2, "entity", "EntityDocked"));
    assert!(!ctx.is_world_event(&docked_v1, "entity", "EntityUndocked"));
    assert!(!ctx.is_world_event(&docked_unknown, "entity", "EntityDocked"));

    assert!(ctx.is_sui_event(&sui_event, "address_alias", "AddressAliasCreated"));
    assert!(!ctx.is_sui_event(&docked_v1, "entity", "EntityDocked"));
}

#[test]
fn app_context_matches_world_objects_dynamic_fields_components_and_coins() {
    let ctx = AppContext::new(AppEnv::Testnet, TableRegistry::empty());
    let core_v1 = "0x69391a9f041505d76bca1377f013a71c3330512925a2ba8b66585cd459a63c68";
    let inv_v1 = "0x08f6ccd3c9759f6982d9275d4300315f4d3daf58db106435efb344498b5da53d";
    let currency_v1 = "0x6650288590f434ffcd4d12b00486980cfd686d70da31c72e115847b199dea363";
    let unknown_pkg = "0xdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeef";

    let entity_obj = synthetic_move_object(&format!("{core_v1}::entity::Entity"), Owner::Immutable);
    let unknown_obj =
        synthetic_move_object(&format!("{unknown_pkg}::entity::Entity"), Owner::Immutable);
    let sui_obj = synthetic_move_object("0x2::address_alias::AddressAliases", Owner::Immutable);

    assert!(ctx.is_world_object(&entity_obj, "entity", "Entity"));
    assert!(!ctx.is_world_object(&entity_obj, "entity", "Manifest"));
    assert!(!ctx.is_world_object(&unknown_obj, "entity", "Entity"));
    assert!(ctx.is_sui_object(&sui_obj, "address_alias", "AddressAliases"));
    assert!(!ctx.is_sui_object(&entity_obj, "entity", "Entity"));

    let df_obj = synthetic_move_object(
        &format!("0x2::dynamic_field::Field<{core_v1}::entity::ActionsKey, {core_v1}::action::Action>"),
        Owner::ObjectOwner(SuiAddress::ZERO),
    );
    assert!(ctx.is_world_dynamic_field(&df_obj, "entity", "ActionsKey", "action", "Action"));
    assert!(!ctx.is_world_dynamic_field(&df_obj, "entity", "PolicyKey", "action", "Action"));
    assert!(ctx.is_world_entity_df_key(&df_obj, "ActionsKey"));
    assert!(!ctx.is_world_entity_df_key(&df_obj, "DockedEntitiesKey"));
    assert!(!ctx.is_world_entity_df_key(&entity_obj, "ActionsKey"));

    let comp_obj = synthetic_move_object(
        &format!(
            "0x2::dynamic_field::Field<{core_v1}::entity::ComponentKey, {core_v1}::component::Component<{inv_v1}::inventory::Inventory>>"
        ),
        Owner::ObjectOwner(SuiAddress::ZERO),
    );
    let wrong_comp_wrapper = synthetic_move_object(
        &format!(
            "0x2::dynamic_field::Field<{core_v1}::entity::ComponentKey, {unknown_pkg}::component::Component<{inv_v1}::inventory::Inventory>>"
        ),
        Owner::ObjectOwner(SuiAddress::ZERO),
    );
    assert!(ctx.is_world_component(&comp_obj, "inventory", "Inventory"));
    assert!(!ctx.is_world_component(&comp_obj, "power", "PowerGrid"));
    assert!(!ctx.is_world_component(&wrong_comp_wrapper, "inventory", "Inventory"));
    assert!(!ctx.is_world_component(&df_obj, "inventory", "Inventory"));

    let eve_coin = synthetic_move_object(
        &format!("0x2::coin::Coin<{currency_v1}::eve::EVE>"),
        Owner::AddressOwner(SuiAddress::ZERO),
    );
    let sui_coin = synthetic_move_object(
        "0x2::coin::Coin<0x2::sui::SUI>",
        Owner::AddressOwner(SuiAddress::ZERO),
    );
    assert!(ctx.is_world_coin(&eve_coin, "eve", "EVE"));
    assert!(!ctx.is_world_coin(&eve_coin, "eve", "OTHER"));
    assert!(!ctx.is_world_coin(&sui_coin, "eve", "EVE"));

    let eve_currency = synthetic_move_object(
        &format!("0x2::coin_registry::Currency<{currency_v1}::eve::EVE>"),
        Owner::Immutable,
    );
    let other_currency = synthetic_move_object(
        &format!("0x2::coin_registry::Currency<{unknown_pkg}::eve::EVE>"),
        Owner::Immutable,
    );
    assert!(ctx.is_world_coin_currency(&eve_currency, "eve", "EVE"));
    assert!(!ctx.is_world_coin_currency(&other_currency, "eve", "EVE"));
    assert!(!ctx.is_world_coin_currency(&eve_coin, "eve", "EVE"));
}

#[test]
fn move_type_name_parses_prefixes_generics_and_rejects_malformed_inputs() {
    let unprefixed = MoveTypeName {
        name: "69391a9f041505d76bca1377f013a71c3330512925a2ba8b66585cd459a63c68::entity::Entity"
            .to_string(),
    };
    assert_eq!(
        unprefixed.to_components().unwrap(),
        (
            "0x69391a9f041505d76bca1377f013a71c3330512925a2ba8b66585cd459a63c68".to_string(),
            "entity".to_string(),
            "Entity".to_string(),
        )
    );

    let prefixed_short = MoveTypeName {
        name: "0x2::coin::Coin<0x6650288590f434ffcd4d12b00486980cfd686d70da31c72e115847b199dea363::eve::EVE>"
            .to_string(),
    };
    assert_eq!(
        prefixed_short.to_components().unwrap(),
        (
            "0x0000000000000000000000000000000000000000000000000000000000000002".to_string(),
            "coin".to_string(),
            "Coin".to_string(),
        )
    );

    let nested_generic = MoveTypeName {
        name: "0x2::dynamic_field::Field<0x1::a::B, 0x1::c::D<u64>>".to_string(),
    };
    assert_eq!(
        nested_generic.to_components().unwrap(),
        (
            "0x0000000000000000000000000000000000000000000000000000000000000002".to_string(),
            "dynamic_field".to_string(),
            "Field".to_string(),
        )
    );

    for bad in ["", "not_a_type", "0x1::only_two", "0xzz::mod::Struct"] {
        let invalid = MoveTypeName {
            name: bad.to_string(),
        };
        assert!(invalid.to_components().is_err(), "expected error for {bad}");
    }
}

#[test]
fn app_config_parses_defaults_and_overrides() {
    let cfg = AppConfig::try_parse_from([
        "indexer",
        "--db_user",
        "custom_user",
        "--db_port",
        "5433",
        "--db_schema",
        "custom_schema",
        "--sui_network",
        "mainnet",
        "--packages",
        "world",
        "--pipelines",
        "entities,killmails",
        "--ingestion_source",
        "fullnode",
        "--write_concurrency",
        "12",
        "--min_batch_rows",
        "50",
        "--max_batch_delay_ms",
        "250",
        "--ingest_concurrency_max",
        "128",
        "--amqp_exchange",
        "frontier_ex",
        "--nats_subject_prefix",
        "frontier_nats",
        "--redis_channel_prefix",
        "frontier_redis",
        "--socket_io_url",
        "127.0.0.1:3001",
        "--graphql_url",
        "https://custom.graphql.local/graphql",
    ])
    .unwrap();

    assert_eq!(cfg.db_config.db_user, "custom_user");
    assert_eq!(cfg.db_config.db_port, 5433);
    assert_eq!(cfg.db_config.db_schema, "custom_schema");
    assert!(matches!(cfg.network, Some(AppEnv::Mainnet)));
    assert_eq!(cfg.packages.len(), 1);
    assert!(matches!(cfg.packages[0], Package::World));
    assert_eq!(cfg.indexer.pipeline, vec!["entities", "killmails"]);
    assert!(matches!(
        cfg.ingestion_client.ingestion_source,
        IngestionSource::Fullnode
    ));
    assert_eq!(cfg.sequential.write_concurrency, 12);
    assert_eq!(cfg.sequential.min_batch_rows, 50);
    assert_eq!(cfg.sequential.max_batch_delay_ms, 250);
    assert_eq!(cfg.ingestion.ingest_concurrency_max, 128);
    assert_eq!(cfg.transport_config.amqp.exchange, "frontier_ex");
    assert_eq!(cfg.transport_config.nats.subject_prefix, "frontier_nats");
    assert_eq!(cfg.transport_config.redis.channel_prefix, "frontier_redis");
    assert_eq!(
        cfg.transport_config.socketio.url.unwrap().to_string(),
        "127.0.0.1:3001"
    );
    assert_eq!(
        cfg.ingestion_client.graphql_url.as_deref(),
        Some("https://custom.graphql.local/graphql")
    );
}

#[test]
fn app_config_parses_remote_store_headers_and_validates_sandbox_rules() {
    let cfg = AppConfig::try_parse_from([
        "indexer",
        "--remote_store_headers",
        "x-api-key:secret123,authorization:Bearer tok:with:colons",
        "--sandbox_enabled",
        "--sandbox_network",
        "testnet",
        "--sandbox_app_packages",
        "0x1,0x2",
        "--sandbox_world_packages",
        "0x3",
    ])
    .unwrap();

    assert_eq!(cfg.ingestion_client.remote_store_headers.len(), 2);
    assert_eq!(
        cfg.ingestion_client.remote_store_headers[0].0.as_str(),
        "x-api-key"
    );
    assert_eq!(
        cfg.ingestion_client.remote_store_headers[0]
            .1
            .to_str()
            .unwrap(),
        "secret123"
    );
    assert_eq!(
        cfg.ingestion_client.remote_store_headers[1]
            .1
            .to_str()
            .unwrap(),
        "Bearer tok:with:colons"
    );
    assert!(cfg.sandbox.enabled);
    assert!(matches!(cfg.sandbox.env, SandboxEnv::Testnet));
    assert_eq!(cfg.sandbox.app_package_ids, vec!["0x1", "0x2"]);
    assert_eq!(cfg.sandbox.world_packages, vec!["0x3"]);

    assert!(AppConfig::try_parse_from(["indexer", "--sandbox_enabled"]).is_err());
    assert!(
        AppConfig::try_parse_from(["indexer", "--remote_store_headers", "missing-colon"]).is_err()
    );
    assert!(AppConfig::try_parse_from(["indexer", "--socket_io_url", "not-a-socket"]).is_err());
    assert!(
        AppConfig::try_parse_from(["indexer", "--ingestion_source", "invalid_source"]).is_err()
    );
}

#[test]
fn pipeline_config_enabled_pipelines_handles_all_partial_none_and_errors() {
    let all_enabled = PipelineConfig {
        pipelines: HashMap::from([("a".to_string(), true), ("b".to_string(), true)]),
    };
    assert_eq!(all_enabled.enabled_pipelines(), None);

    let partial = PipelineConfig {
        pipelines: HashMap::from([
            ("a".to_string(), true),
            ("b".to_string(), false),
            ("c".to_string(), true),
        ]),
    };
    let mut partial_enabled = partial.enabled_pipelines().unwrap();
    partial_enabled.sort();
    assert_eq!(partial_enabled, vec!["a", "c"]);

    let none_enabled = PipelineConfig {
        pipelines: HashMap::from([("a".to_string(), false), ("b".to_string(), false)]),
    };
    assert_eq!(none_enabled.enabled_pipelines(), Some(vec![]));

    assert!(PipelineConfig::from_file(Path::new("./does_not_exist.toml")).is_err());
}

#[test]
fn owner_helpers_handle_all_owner_variants() {
    let addr = SuiAddress::from_str(
        "0x69391a9f041505d76bca1377f013a71c3330512925a2ba8b66585cd459a63c68",
    )
    .unwrap();
    let expected_addr = addr.to_string();
    let zero_addr = "0x0000000000000000000000000000000000000000000000000000000000000000";

    assert_eq!(
        owner_address_and_kind(&Owner::AddressOwner(addr)),
        (expected_addr.clone(), "address".to_string())
    );
    assert_eq!(
        owner_address_and_kind(&Owner::ConsensusAddressOwner {
            start_version: SequenceNumber::from_u64(1),
            owner: addr,
        }),
        (expected_addr.clone(), "address".to_string())
    );
    assert_eq!(
        owner_address_and_kind(&Owner::ObjectOwner(addr)),
        (expected_addr.clone(), "object".to_string())
    );
    assert_eq!(
        owner_address_and_kind(&Owner::Shared {
            initial_shared_version: SequenceNumber::from_u64(1),
        }),
        (zero_addr.to_string(), "shared".to_string())
    );
    assert_eq!(
        owner_address_and_kind(&Owner::Immutable),
        (zero_addr.to_string(), "immutable".to_string())
    );
    let party = Party::new(ObjectPermissions::ALL, BTreeMap::new()).unwrap();
    assert_eq!(
        owner_address_and_kind(&Owner::Party {
            start_version: SequenceNumber::from_u64(1),
            permissions: party,
        }),
        (zero_addr.to_string(), "party".to_string())
    );

    let obj_owned = synthetic_move_object("0x2::object::ID", Owner::ObjectOwner(addr));
    assert_eq!(object_owner_id(&obj_owned).unwrap(), expected_addr);

    let addr_owned = synthetic_move_object("0x2::object::ID", Owner::AddressOwner(addr));
    assert!(object_owner_id(&addr_owned).is_err());

    let shared_obj = synthetic_move_object(
        "0x2::object::ID",
        Owner::Shared {
            initial_shared_version: SequenceNumber::from_u64(1),
        },
    );
    assert!(object_owner_id(&shared_obj).is_err());
}

#[test]
fn table_registry_contains_tracks_cached_entries() {
    let reg = TableRegistry::empty();
    assert!(!reg.contains("0xtable_a"));

    let record = StoredTableRecord {
        table_id: "0xtable_a".to_string(),
        parent_id: "0xparent".to_string(),
        package_id: "0x69391a9f041505d76bca1377f013a71c3330512925a2ba8b66585cd459a63c68"
            .to_string(),
        module_name: "manifest".to_string(),
        struct_name: "Manifest".to_string(),
        field_name: "characters".to_string(),
        key_type: "0x2::object::ID".to_string(),
        value_type: "bool".to_string(),
        checkpoint_updated: 10,
    };
    reg.cache_table(&record);

    assert!(reg.contains("0xtable_a"));
    assert!(!reg.contains("0xtable_b"));
}

#[test]
fn address_alias_pipeline_gating_and_latest_checkpoint_dedup() {
    assert!(is_pipeline_enabled(&[], "address_aliases"));
    assert!(!is_pipeline_enabled(
        &["entities".to_string(), "killmails".to_string()],
        "address_aliases"
    ));
    assert!(is_pipeline_enabled(
        &["entities".to_string(), "address_aliases".to_string()],
        "address_aliases"
    ));

    let entries = vec![
        AddressAliases {
            id: "0xb".to_string(),
            aliases: vec!["0x1".to_string()],
            checkpoint_updated: 100,
        },
        AddressAliases {
            id: "0xa".to_string(),
            aliases: vec!["0x2".to_string(), "0x3".to_string()],
            checkpoint_updated: 200,
        },
        AddressAliases {
            id: "0xa".to_string(),
            aliases: vec!["0xstale".to_string()],
            checkpoint_updated: 150,
        },
        AddressAliases {
            id: "0xb".to_string(),
            aliases: vec!["0x1".to_string(), "0x4".to_string()],
            checkpoint_updated: 100,
        },
    ];

    let deduped = dedup_latest_address_aliases(&entries);
    assert_eq!(deduped.len(), 2);
    assert_eq!(deduped[0].id, "0xa");
    assert_eq!(deduped[0].checkpoint_updated, 200);
    assert_eq!(deduped[0].aliases, vec!["0x2", "0x3"]);
    assert_eq!(deduped[1].id, "0xb");
    assert_eq!(deduped[1].checkpoint_updated, 100);
    assert_eq!(deduped[1].aliases, vec!["0x1", "0x4"]);

    let ctx = AppContext::new(AppEnv::Testnet, TableRegistry::empty());
    let handler = AddressAliasHandler::new(&ctx, vec![]);
    let mut batch = HashMap::new();
    handler.batch(&mut batch, entries.into_iter());
    assert_eq!(batch.get("0xa").unwrap().checkpoint_updated, 200);
    assert_eq!(batch.get("0xa").unwrap().aliases, vec!["0x2", "0x3"]);
    assert_eq!(batch.get("0xb").unwrap().aliases, vec!["0x1", "0x4"]);
}
