use std::str::FromStr;

use move_core_types::account_address::AccountAddress;

use indexer::models::system::TableRegistry;
use indexer::{AppContext, AppEnv};

#[test]
fn sandbox_override_replaces_default_app_and_world_packages() {
    let app_pkg = "0x1111111111111111111111111111111111111111111111111111111111111111";
    let world_pkg = "0x2222222222222222222222222222222222222222222222222222222222222222";
    let default_core_v1 =
        "0x69391a9f041505d76bca1377f013a71c3330512925a2ba8b66585cd459a63c68";

    indexer::sandbox::init_package_override(
        vec![app_pkg.to_string()],
        vec![world_pkg.to_string()],
    );

    let ctx = AppContext::new(AppEnv::Testnet, TableRegistry::empty());

    assert_eq!(ctx.app_packages.len(), 1);
    assert!(
        ctx.app_packages
            .contains(&AccountAddress::from_str(app_pkg).unwrap())
    );

    assert_eq!(ctx.world_packages.len(), 1);
    assert!(
        ctx.world_packages
            .contains(&AccountAddress::from_str(world_pkg).unwrap())
    );
    assert!(
        !ctx.world_packages
            .contains(&AccountAddress::from_str(default_core_v1).unwrap())
    );
}
