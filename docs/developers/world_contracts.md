# World Contracts Integration

The indexer tracks on-chain objects, dynamic fields, tables, coins, and events from the modular v1 EVE Frontier world contract packages deployed on Sui.

## Package Management

The v1 world contracts are split across 10 packages: **Core**, **Character**, **Metadata**, **Creation**, **Variant**, **Power**, **Inventory**, **Module**, **Killmail**, and **Currency**. Because Move packages can be upgraded to new on-chain addresses while older objects and events retain their defining package address, the indexer tracks every deployed version of each package simultaneously.

- **Hardcoded Addresses**: Maintained in `src/lib.rs` under `TESTNET_WORLD_PACKAGES` and `MAINNET_WORLD_PACKAGES`. Whenever a world package is upgraded on-chain, its new published address must be added alongside prior versions so both existing and newly introduced types/events are matched.
- **Sandbox Overrides**: When `SANDBOX_ENABLED=true`, hardcoded addresses are replaced at startup by `SANDBOX_APP_PACKAGES` and `SANDBOX_WORLD_PACKAGES`. See [Container Configuration](../users/configuration.md#sandbox-mode) for details.

## Filtering Logic

`AppContext` (`src/lib.rs`) is cloned into every handler and provides the type- and transaction-filtering helpers used across all pipelines:

| Method | What it checks |
| --- | --- |
| `is_indexed_tx(tx, objects)` | Whether a transaction touches any indexed package via input objects, output objects (including `Coin<T>` and `Currency<T>`), registered `TableRegistry` objects, emitted events, or Move calls (including tracked `SUI_MODULES`). |
| `is_world_object(obj, module, struct)` | Whether an object's Move type matches `module::struct` from a known world package. |
| `is_world_event(event, module, name)` | Whether an emitted event matches `module::name` from a known world package. |
| `is_world_struct(tag, module, struct)` | Whether a `TypeTag` matches `module::struct` from a known world package. |
| `is_world_dynamic_field(obj, key_mod, key_struct, val_mod, val_struct)` | Whether an object is `0x2::dynamic_field::Field<K, V>` where both `K` and `V` are matching world structs. |
| `is_world_entity_df_key(obj, key_struct)` | Whether an object is a dynamic field whose key is `core::entity::<key_struct>` (used for entity-attached dynamic fields such as `ActionsKey`, `DockedEntitiesKey`, `PolicyKey`, `CharacterIdentityKey`, and `MetadataKey`). |
| `is_world_component(obj, module, struct)` | Whether an object is a dynamic field of type `Field<entity::ComponentKey, component::Component<module::struct>>` (used for entity components such as `Inventory`, `PowerGrid`, `FuelBay`, `Generator`, `GenericModule`, and `Layout`). |
| `is_world_coin(obj, module, struct)` | Whether an object is `0x2::coin::Coin<T>` where `T` is a matching world struct (e.g. `Coin<EVE>`). |
| `is_world_coin_currency(obj, module, struct)` | Whether an object is `0x2::coin_registry::Currency<T>` where `T` is a matching world struct. |

Equivalent `is_sui_object`, `is_sui_event`, and `is_sui_struct` helpers are also available on `AppContext` for standard Sui framework types (`0x2`).

## Handlers

Handlers are registered in `src/main.rs` (87 pipelines total: 3 system pipelines and 84 world pipelines) and organized under `src/handlers/world/` to mirror the world contract packages:

```
src/handlers/
├── app/                 # Custom application handlers
├── system/              # address_aliases, transaction_digests, world_package_upgrades
└── world/
    ├── character/       # CharacterIdentity dynamic field + character events
    ├── core/            # Entity, actions, dockings, policies, access caps, manifests, admin ACL,
    │                    # and core events (including entity_docked / entity_undocked)
    ├── creation/        # CreationLayout component + layout section/module events
    ├── currency/        # EVE TreasuryCap, Currency, Coin<EVE>, and coin flow ledger
    ├── generic_module/  # GenericModule component + module events
    ├── inventory/       # Inventory component + balances LinkedTable + inventory/item events
    ├── killmail/        # Killmail objects
    ├── metadata/        # EntityMetadata dynamic field + MetadataChanged events
    ├── power/           # PowerGrid, FuelBay, Generator components + power/fuel/generator events
    └── variant/         # Variant objects + properties + VariantRegistered events
```

Each handler implements two traits from `sui-indexer-alt-framework`:
- **`Processor`** — `process` filters each checkpoint and converts matching objects or events into typed values.
- **`Handler`** — `batch` aggregates values across checkpoints, `commit` writes them to PostgreSQL, and `post_commit` dispatches committed batches to configured transports via `Emitter`.

### Object & Component Handlers

Watch `tx.effects.object_changes()` for `IDOperation::Created`, `IDOperation::None` (mutations), and `IDOperation::Deleted`, retrieving object snapshots from `checkpoint.object_set` by `ObjectKey(object_id, version)`. Batches deduplicate multiple mutations to the same object within a checkpoint by comparing `(checkpoint_updated, object_version)` via `is_newer`. Examples: `EntityHandler`, `EntityDockingHandler`, `InventoryHandler`, `PowerGridHandler`, `ManifestHandler`.

### Event Handlers

Watch `tx.events` using `is_world_event`, attach transaction metadata via `EventMeta::from_checkpoint_tx`, and insert rows into TimescaleDB hypertables with `ON CONFLICT DO NOTHING`. Examples: `EntityCreatedHandler`, `EntityDockedHandler`, `EntityUndockedHandler`, `ItemDepositedHandler`, `FuelAddedHandler`.

Some handlers index both a parent object/component and its internal `Table` or `LinkedTable` entries by registering table IDs in `TableRegistry` (for example, `ManifestHandler`, `InventoryHandler`, `AdminAclHandler`, `CreationLayoutHandler`, and `PowerGridHandler`).

## Parsing Move Data

The codebase uses six patterns for decoding BCS-encoded Move data:

| Pattern | When to use |
| --- | --- |
| Plain Move object | Regular named objects (`Entity`, `AccessCap`, `Manifest`, `Variant`, `Killmail`, `TreasuryCap`) |
| Event | Emitted state-transition events (`EntityDocked`, `EntityUndocked`, `ItemDeposited`, etc.) |
| Dynamic field & `Component<T>` | Entity-attached dynamic fields (`DockedEntitiesKey`, `MetadataKey`) and `Component<T>` attachments (`Inventory`, `PowerGrid`, `FuelBay`, `Generator`, `GenericModule`, `Layout`) |
| `Table` / `LinkedTable` + `TableRegistry` | Separate dynamic-field entries owned by a `Table` or `LinkedTable` object |
| Inline `VecMap` / `VecSet` | Collections serialized inline inside a parent object's BCS bytes (`Variant.values`, `Entity.component_ids`) |
| Coins & Currency | `0x2::coin::Coin<T>` and `0x2::coin_registry::Currency<T>` objects (`EVE` currency tracking) |

For concrete examples from the codebase, see [Parsing Move Objects](./parsing-move-objects.md).
