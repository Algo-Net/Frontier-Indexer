# Parsing Move Objects

This guide walks through the ways Move on-chain data is represented in Sui checkpoints and how this indexer decodes each one. All examples below are taken directly from the v1 world contract handlers in `src/handlers/world/` and models in `src/models/world/`.

## Background

When the indexer receives a checkpoint it has access to two primary sources of Move data:
- **Object changes** — every object created, mutated, or deleted in each transaction, backed by full snapshots in `checkpoint.object_set`.
- **Events** — structured log entries emitted by Move functions during transaction execution.

Both are delivered as raw BCS-encoded bytes. The indexer deserializes them into Rust `Move*` mirror structs whose field order and types match the Move definitions, then maps them into Diesel `Stored*` models.

---

## Pattern 1: Plain Move Objects

Regular Move objects (such as `Entity`, `AccessCap`, `Manifest`, `Variant`, and `Killmail`) are matched with `is_world_object` and decoded directly from `move_obj.contents()`.

### Step 1 — Define `Move*` and `Stored*` Structs

Field order and types in the `Move*` struct must match the Move struct definition exactly. Unsigned `u64` fields that may exceed `i64::MAX` are mapped to `BigDecimal` (`NUMERIC(20, 0)`), while `item_id` is stored as `String` (`VARCHAR(20)`).

From `src/models/world/core/entities.rs`:

```rust
#[derive(Deserialize)]
pub struct MoveEntity {
    pub id: Address,
    pub version: u64,
    pub key: MoveEntityKey,
    pub access_cap_id: Option<Address>,
    pub component_ids: MoveVecSet<u64>,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = entities)]
pub struct StoredEntity {
    pub id: String,
    pub version: i64,
    pub item_id: String,
    pub tenant: String,
    pub access_cap_id: Option<String>,
    pub component_ids: Vec<BigDecimal>,
    pub checkpoint_updated: i64,
}
```

### Step 2 — Deserialize in `from_object`

```rust
impl StoredEntity {
    pub fn from_object(obj: &Object, checkpoint_updated: i64) -> anyhow::Result<Self> {
        let move_obj = obj
            .data
            .try_as_move()
            .context("Object is not a Move object")?;

        let entity: MoveEntity = bcs::from_bytes(move_obj.contents())
            .context("Failed to deserialize Entity object")?;

        Ok(Self {
            id: entity.id.to_hex(),
            version: entity.version as i64,
            item_id: entity.key.id.to_string(),
            tenant: entity.key.tenant,
            access_cap_id: entity.access_cap_id.map(|a| a.to_hex()),
            component_ids: entity
                .component_ids
                .contents
                .into_iter()
                .map(BigDecimal::from)
                .collect(),
            checkpoint_updated,
        })
    }
}
```

### Step 3 — Match and Version-Track in the Handler

From `src/handlers/world/core/entity_handler.rs`:

```rust
fn is_entity(&self, obj: &Object) -> bool {
    self.ctx.is_world_object(obj, "entity", "Entity")
}
```

Inside `Processor::process`, each object change looks up the exact snapshot in `checkpoint.object_set` using `ObjectKey(object_id, version)` and records `object_version = version.value()` so `Handler::batch` can keep the newest `(checkpoint_updated, object_version)` via `is_newer`:

```rust
if self.is_entity(obj) {
    let data = StoredEntity::from_object(obj, checkpoint_updated)?;
    results.push(EntityAction::Upsert {
        data,
        object_version: version.value(),
    });
}
```

---

## Pattern 2: Events

Events capture state transitions emitted by Move modules (such as `EntityDocked`, `EntityUndocked`, `ItemDeposited`, or `FuelAdded`). Each event has its own dedicated hypertable, model, and handler.

### Step 1 — Mirror the Move Event Struct and Map to a Stored Model

From `src/models/world/core/event_entity_docked.rs`:

```rust
#[derive(Deserialize)]
pub struct MoveEntityDocked {
    pub target_id: Address,
    pub chaser_id: Address,
}

#[derive(Insertable, Serialize, Debug, Clone, FieldCount)]
#[diesel(table_name = events_entity_docked)]
pub struct StoredEntityDocked {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub target_id: String,
    pub chaser_id: String,
}

impl StoredEntityDocked {
    pub fn from_event(ev: &Event, meta: &EventMeta) -> anyhow::Result<Self> {
        let parsed: MoveEntityDocked = bcs::from_bytes(&ev.contents)
            .context("Failed to deserialize MoveEntityDocked event")?;

        let occurred_at = timestamp_from_meta(meta)?;

        Ok(Self {
            event_id: meta.event_digest(),
            occurred_at,
            target_id: parsed.target_id.to_hex(),
            chaser_id: parsed.chaser_id.to_hex(),
        })
    }
}
```

### Step 2 — Match and Process in the Handler

From `src/handlers/world/core/entity_docked_handler.rs`:

```rust
fn matches_event(&self, event: &Event) -> bool {
    self.ctx.is_world_event(event, "entity", "EntityDocked")
}
```

```rust
let base_meta = EventMeta::from_checkpoint_tx(checkpoint, tx);

for (index, ev) in events.data.iter().enumerate() {
    if self.matches_event(ev) {
        let meta = base_meta.with_index(index);
        results.push(StoredEntityDocked::from_event(ev, &meta)?);
    }
}
```

---

## Pattern 3: Dynamic Fields and Entity Components

In Sui, a dynamic field exists as a separate on-chain object of type `0x2::dynamic_field::Field<K, V>` owned by its parent object (`Owner::ObjectOwner(parent_id)`). In the v1 world contracts, entities attach state in two ways:

### 3A. Entity-Keyed Dynamic Fields

Marker-keyed dynamic fields attached directly to an `Entity` (such as `DockedEntitiesKey`, `ActionsKey`, `PolicyKey`, `CharacterIdentityKey`, and `MetadataKey`) are matched with `AppContext::is_world_entity_df_key`. Empty Move marker structs serialize as a single dummy boolean byte (`MoveEmpty`).

From `src/handlers/world/core/entity_docking_handler.rs` and `src/models/world/core/entity_dockings.rs`:

```rust
fn is_docked_entities(&self, obj: &Object) -> bool {
    self.ctx.is_world_entity_df_key(obj, "DockedEntitiesKey")
}
```

```rust
let field: Field<MoveEmpty, MoveVecSet<Address>> = bcs::from_bytes(move_obj.contents())
    .context("Failed to deserialize DockedEntitiesKey dynamic field")?;

let entity_id = object_owner_id(obj)?;
```

### 3B. Entity Components (`Component<T>`)

Modular entity components (`Inventory`, `PowerGrid`, `FuelBay`, `Generator`, `GenericModule`, `Layout`) are stored as dynamic fields of type `Field<entity::ComponentKey, component::Component<T>>`. They are matched with `AppContext::is_world_component` and deserialized with `Field<MoveComponentKey, MoveComponent<T>>`.

From `src/handlers/world/inventory/inventory_handler.rs` and `src/models/world/inventory/inventories.rs`:

```rust
fn is_inventory(&self, obj: &Object) -> bool {
    self.ctx.is_world_component(obj, "inventory", "Inventory")
}
```

```rust
let field: Field<MoveComponentKey, MoveComponent<MoveInventory>> =
    bcs::from_bytes(move_obj.contents())
        .context("Failed to deserialize Inventory component")?;

let entity_id = object_owner_id(obj)?;
let component_id = BigDecimal::from(field.name.0);
let version = field.value.version as i64;
let name = field.value.name.clone();
```

---

## Pattern 4: Tables, LinkedTables, and the Table Registry

A Move `Table<K, V>` or `LinkedTable<K, V>` stores each entry as its own dynamic field object owned by the table's UID rather than the parent struct. `TableRegistry` (`system_table_registry`) bridges this gap by mapping each table's object ID to its parent struct, package ID, and `field_name`.

### Step 1 — Extract and Register the Table ID from the Parent Object

From `src/models/world/core/manifests.rs` and `src/handlers/world/core/manifest_handler.rs`:

```rust
#[derive(Deserialize)]
pub struct MoveManifest {
    pub id: Address,
    pub version: u64,
    pub cap_id: Address,
    pub name: String,
    pub characters: Table,
    pub roster_version: u64,
}
```

When `ManifestHandler` processes a `Manifest` object, it builds a `StoredTableRecord` and stores it in a within-checkpoint `table_updates` map as well as emitting a `Register` action:

```rust
let table_id = manifest.characters.id.to_canonical_string(true);
let table_record = StoredTableRecord {
    table_id: table_id.clone(),
    parent_id: manifest.id.to_hex(),
    package_id: tag.address.to_canonical_string(true),
    module_name: tag.module.to_string(),
    struct_name: tag.name.to_string(),
    field_name: "characters".to_string(),
    key_type: "0x2::object::ID".to_string(),
    value_type: TypeTag::Bool.to_string(),
    checkpoint_updated,
};

table_updates.insert(table_id, Arc::new(table_record.clone()));
results.push(ManifestAction::Register(table_record));
```

Inside `commit`, the handler persists the record inside the database transaction via `self.ctx.tables.upsert_table_in_tx(conn, record).await?` and updates the in-memory cache via `self.ctx.tables.cache_table(record)` after the transaction commits.

### Step 2 — Match Table Entries Against the Registry

In a second pass over the transaction's object changes, entries are matched by checking their dynamic field type parameters and looking up `obj.owner` first in `table_updates` (for tables created in the same checkpoint) and then in `self.ctx.tables`:

```rust
fn match_characters_entry(
    &self,
    obj: &Object,
    table_updates: &HashMap<String, Arc<StoredTableRecord>>,
) -> Option<Arc<StoredTableRecord>> {
    let move_type = obj.type_()?;
    if !move_type.is_dynamic_field() || move_type.type_params().len() != 2 {
        return None;
    }
    if !self.ctx.is_sui_struct(move_type.type_params()[0].as_ref(), "object", "ID") {
        return None;
    }
    if !matches!(move_type.type_params()[1].as_ref(), TypeTag::Bool) {
        return None;
    }
    let Owner::ObjectOwner(owner_addr) = obj.owner else {
        return None;
    };
    let owner_id = owner_addr.to_string();

    let table = table_updates
        .get(&owner_id)
        .cloned()
        .or_else(|| self.ctx.tables.get_record(&owner_id))?;

    let package_id = AccountAddress::from_str(&table.package_id).ok()?;
    if table.module_name == "manifest"
        && table.struct_name == "Manifest"
        && table.field_name == "characters"
        && self.ctx.world_packages.contains(&package_id)
    {
        Some(table)
    } else {
        None
    }
}
```

### Step 3 — Deserialize the Table Entry

Standard `Table<K, V>` entries decode as `Field<K, V>`:

```rust
let entry: Field<Address, bool> = bcs::from_bytes(move_obj.contents())
    .context("Failed to deserialize Manifest characters table entry")?;
```

`LinkedTable<K, V>` entries (such as `Inventory.items.balances` in `src/models/world/inventory/inventories.rs`) wrap their value in `0x2::linked_table::Node<K, V>`, represented in Rust by `MoveLinkedTableNode<K, V>`:

```rust
let entry: Field<MoveVariantKey, MoveLinkedTableNode<MoveVariantKey, MoveBalance>> =
    bcs::from_bytes(move_obj.contents())
        .context("Failed to deserialize Inventory LinkedTable balance entry")?;
```

---

## Pattern 5: Inline Collections (`VecMap` and `VecSet`)

A Move `VecMap<K, V>` or `VecSet<T>` is serialized inline inside its parent object's BCS payload, so no `TableRegistry` lookup is required.

From `src/models/world/variant/variants.rs`:

```rust
#[derive(Deserialize)]
pub struct MoveVariant {
    pub id: Address,
    pub key: MoveVariantKey,
    pub decimals: u8,
    pub unit_volume: u64,
    pub values: VecMap<u32, MoveValue>,
}
```

```rust
let properties = variant
    .values
    .contents
    .into_iter()
    .map(|entry| StoredVariantProperty {
        variant_object_id: id.clone(),
        property_id: entry.key as i32,
        magnitude: BigDecimal::from(entry.value.magnitude),
        negative: entry.value.negative,
    })
    .collect();
```

Similarly, `MoveVecSet<T>` (`src/models/world/core/shared.rs`) exposes its elements directly via `.contents`.

---

## Pattern 6: Coins and Currency Objects

To index custom Sui coins (such as `EVE` under `src/handlers/world/currency/`), `AppContext` provides:
- `is_world_coin(obj, "eve", "EVE")` for `0x2::coin::Coin<EVE>` objects (whose balance and owner are read directly from Sui's `GasCoin`/`Coin` helpers and `obj.owner`).
- `is_world_coin_currency(obj, "eve", "EVE")` for `0x2::coin_registry::Currency<EVE>` metadata objects.
- `is_world_object` / `StructTag` matching for `0x2::coin::TreasuryCap<EVE>`.

`AppContext::is_indexed_tx` explicitly inspects `Coin<T>` and `Currency<T>` type parameters so transactions moving or minting tracked world currencies are never skipped.
