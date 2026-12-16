use bigdecimal::BigDecimal;
use std::collections::HashMap;
use std::path::Path;
use std::str::FromStr;

use move_core_types::account_address::AccountAddress;
use sui_indexer_alt_framework::pipeline::sequential::Handler;
use sui_sdk_types::Address;
use sui_types::collection_types::{Entry, VecMap};
use sui_types::dynamic_field::Field;
use sui_types::id::UID;
use sui_types::base_types::ObjectID;

use crate::handlers::world::{EntityAction, EntityHandler, is_newer};
use crate::models::MoveTypeName;
use crate::models::system::{StoredTableRecord, TableRegistry};
use crate::models::world::{
    MoveAction, MoveComponent, MoveComponentKey, MoveDrawKind, MoveEmpty, MoveEntity,
    MoveEntityKey, MoveKillmail, MoveKillmailKey, MoveLossType, MovePolicy, MovePolicyStatus,
    MoveQuantityKind, MoveRequirement, MoveRuleKey, MoveValue, MoveVariant, MoveVariantKey,
    MoveVecSet, StoredEntity,
};
use crate::pipelines::PipelineConfig;
use crate::{AppContext, AppEnv};

#[test]
fn pipelines_toml_loads_all_84_pipelines() {
    let cfg = PipelineConfig::from_file(Path::new("./pipelines.toml")).unwrap();
    assert_eq!(cfg.pipelines.len(), 84);
    assert_eq!(cfg.pipelines.get("address_aliases"), Some(&false));
    assert_eq!(cfg.pipelines.get("transaction_digests"), Some(&true));
    assert_eq!(cfg.pipelines.get("entities"), Some(&true));
    assert_eq!(cfg.pipelines.get("power_grids"), Some(&true));
    assert_eq!(cfg.pipelines.get("inventories"), Some(&true));
    assert_eq!(cfg.pipelines.get("items_deposited"), Some(&true));
    assert_eq!(cfg.pipelines.get("items_withdrawn"), Some(&true));
    assert_eq!(cfg.pipelines.get("items_destroyed"), Some(&true));
    assert_eq!(cfg.pipelines.get("killmails"), Some(&true));
    assert_eq!(cfg.pipelines.get("eve_treasury"), Some(&true));
    assert_eq!(cfg.pipelines.get("eve_currency"), Some(&true));
    assert_eq!(cfg.pipelines.get("eve_coins"), Some(&true));
    assert_eq!(cfg.pipelines.get("eve_coin_flows"), Some(&true));
}

#[test]
fn testnet_world_packages_contains_all_10_c8_packages() {
    let ctx = AppContext::new(AppEnv::Testnet, TableRegistry::empty());
    assert_eq!(ctx.world_packages.len(), 10);

    let expected = [
        "0x69391a9f041505d76bca1377f013a71c3330512925a2ba8b66585cd459a63c68",
        "0xb7e1d0005ca7a53bb38ed60070738dd03372440c4e0a09d43987e7dc46349c12",
        "0x2feb4f4e7ddadb053c445426e5104d2482b64f2f8b3803c914cf4974da3b0254",
        "0xb62f90d0907fc4a76d94b8ff3446ef17f44a203663c6d85945ed54d628042281",
        "0x36c569fed82d786c3fe6edc31e85252df8d6ac585da471f86c2a2b04aeaafc4f",
        "0x83d87ac49045b7a439fb03ea9453bbfa75b783a733a13ae90145fed943e2c72f",
        "0x08f6ccd3c9759f6982d9275d4300315f4d3daf58db106435efb344498b5da53d",
        "0xb97572a176f61aee470d4bd663b90ff5e81e1c3992a36d62f0aca70597661837",
        "0x28b3e4df4b981306ca71d4553987ec59fa528c24061ceb53bcaeb86ac4efc6a6",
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
