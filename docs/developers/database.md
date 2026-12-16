# Database and Models

The indexer uses PostgreSQL (with [TimescaleDB](https://www.timescale.com/)) for storage and Diesel (`diesel` + `diesel-async`) as the ORM and query builder.

## Migrations

Database schema evolutions are handled via Diesel migrations.
- **Location**: All migration scripts live in the `migrations/` directory.
- **Application**: Migrations are embedded at compile time via `embed_migrations!("migrations")` in `src/main.rs` and applied automatically at startup after ensuring the target `DB_SCHEMA` exists.

Each migration consists of an `up.sql` (to apply changes) and a `down.sql` (to revert changes).

### Adding a New Migration

The project uses the [Diesel CLI](https://diesel.rs/guides/getting-started) to manage migrations. Make sure it is installed before proceeding.

1. Set the database URL:
   ```sh
   PSQL_URL=postgres://[user]:[password]@[host]:5432/[database]?options=-csearch_path%3D[schema]
   ```

> [!NOTE]
> Include `search_path` in the connection string so Diesel creates its internal metadata tables inside the indexer schema instead of contaminating `public`.

2. Verify the connection works:
   ```sh
   psql $PSQL_URL -c "SELECT 'Connected';"
   ```
   Expected output:
   ```
    ?column?
   -----------
    Connected
   (1 row)
   ```

3. Configure the Diesel CLI:
   ```sh
   diesel setup --database-url $PSQL_URL
   ```

4. Generate the migration (choose a descriptive name):
   ```sh
   diesel migration generate <name_here>
   ```
   This creates a new directory under `migrations/` with blank `up.sql` and `down.sql` files.

5. Apply the migration:
   ```sh
   diesel migration run --database-url $PSQL_URL
   ```

6. If `src/schema.rs` does not update automatically after running the migration, regenerate it manually:
   ```sh
   diesel print-schema --database-url $PSQL_URL > src/schema.rs
   ```

## Schema Conventions

- **Unsigned Numeric IDs & Quantities**: Unsigned `u64` values that can exceed `i64::MAX` (such as `component_id`, `variant_id`, `fuel_bay_id`, `generator_id`, `module_id`, and `eve_coins.balance`) are stored as `NUMERIC(20, 0)` and mapped to `bigdecimal::BigDecimal` in Rust. `u128` magnitudes and signed `i128` deltas use `NUMERIC(39, 0)` / `BigDecimal`.
- **Item and Tribe IDs**: Game-domain `item_id` and `tribe_id` fields are stored as `VARCHAR(20)` so they cannot be accidentally joined against numeric component/type IDs without explicit intent.
- **Sui Addresses & Object IDs**: Stored as `0x`-prefixed 66-character hex strings (`VARCHAR(66)`).
- **Hypertables**: All `events_*` tables, `killmails`, and `eve_coin_flows` are created as TimescaleDB hypertables partitioned by `occurred_at` with composite primary keys including `occurred_at`.
- **Atomic Multi-Table Updates**: Handlers that maintain parent and child tables (such as `EntityActionHandler`, `EntityPolicyHandler`, `PowerGridHandler`, `CreationLayoutHandler`, `ManifestHandler`, `InventoryHandler`, and `VariantHandler`) wrap their writes in a PostgreSQL transaction via `conn.transaction(...)`.
- **Same-Checkpoint Version Ordering**: Object handlers key their batches by object ID and compare `(checkpoint_updated, object_version)` using `is_newer` (`src/handlers/world.rs`) so multiple mutations to the same object within a single checkpoint always resolve to the latest version.

## Models

Data models are defined in `src/models/` and split into three groups:
- **App Models** (`src/models/app/`): Application-specific object and event models for custom contracts indexed alongside world data.
- **System Models** (`src/models/system/`): Internal indexer models (`address_aliases`, `table_registry`, `transaction_digests`), re-exported via `src/models/system.rs`.
- **World Models** (`src/models/world/`): Models for the v1 EVE Frontier world contract packages, organized by package and re-exported via `src/models/world.rs`:
  - `core/` — entities, actions, dockings, policies, access caps, manifests, admin ACL, and core events (including `EntityDocked` / `EntityUndocked`)
  - `character/` — character identities and character lifecycle events
  - `metadata/` — entity metadata and `MetadataChanged` events
  - `creation/` — creation layouts (sections and modules) and layout events
  - `variant/` — variants, variant properties, and `VariantRegistered` events
  - `power/` — power grids, fuel bays, generators, and power/fuel/generator events
  - `inventory/` — inventories, inventory balances, and inventory/item events
  - `generic_module/` — generic modules and module events
  - `killmail/` — killmails
  - `currency/` — EVE treasury, currency metadata, coins, and coin flows

## Table Registry

The `TableRegistry` (`src/models/system/table_registry.rs`) backs the `system_table_registry` table and tracks on-chain `Table` and `LinkedTable` object IDs along with their parent object ID, package ID, module name, struct name, and `field_name`.

At startup, `main.rs` calls `TableRegistry::load_from_db` and places the cache in `AppContext`. When a handler discovers a new table-bearing object during `commit`, it persists the record inside the database transaction via `upsert_table_in_tx` and updates the in-memory cache via `cache_table` once the transaction commits.
