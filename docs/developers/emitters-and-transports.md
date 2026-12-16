# Emitters and Transports

The indexer can broadcast committed database records to external systems in real time through a combination of **Emitters** and **Transports**.

## Emitters

An `Emitter<I>` (`src/handlers/emitter.rs`) manages dispatching batches of committed items to one or more transport implementations. Emitters are non-blocking: when initialized with at least one transport, an emitter spawns a background Tokio task reading from a bounded MPSC channel (capacity `1024`), ensuring downstream transport latency never stalls the indexing pipeline. If no transports are configured, the emitter is a no-op.

### How It Works

1. **Initialization**: `Emitter::new(transports)` takes a `Vec<Arc<dyn Transport<I>>>` and starts a background worker task if the list is non-empty.
2. **Dispatching**: `dispatch(pipeline, batch)` accepts any batch implementing `Dispatchable<I>` (implemented for `Vec<I>` and `HashMap<String, I>`). If the internal channel is full, the batch is dropped with a warning rather than blocking commits.
3. **Asynchronous Delivery**: The worker iterates through each item and calls `Transport::send` on all configured transports concurrently with a 5-second per-transport timeout. Failures or timeouts log a warning without affecting other transports.

### Integration in Handlers

Each handler stores an `Arc<Emitter<T>>` and invokes `dispatch` inside `Handler::post_commit` so messages are emitted only after the database commit succeeds:

```rust
async fn post_commit(&self, batch: &Self::Batch) {
    self.emitter.dispatch(Self::NAME, batch);
}
```

## Transports

A **Transport** implements a specific delivery protocol. Every transport implements `Routing<I>` for every emitted item type `I`, which automatically satisfies the sealed `Router` and `Transport<I>` traits in `src/transports/mod.rs`.

This guarantees compile-time type safety across all pipelines: registering a new emitted model or action enum requires implementing its routing across every built-in transport.

### Supported Transports

Transports are initialized in `src/transports/init.rs` from environment variables (see [Container Configuration](../users/configuration.md#event-emitting)):

- **AMQP** (`src/transports/amqp.rs`): Publishes JSON payloads to a durable topic exchange (`AMQP_EXCHANGE`, default `indexer`) using a pooled `lapin` connection. Routing keys follow `indexer.<resource>.<id>.<action>` (for example, `indexer.entity.<id>.updated`, `indexer.entity.<target_id>.docked`, `indexer.item.<entity_id>.deposited`).
- **NATS** (`src/transports/nats.rs`): Publishes JSON payloads to subjects formatted as `<NATS_SUBJECT_PREFIX>.<resource>.<id>.<action>`.
- **Redis** (`src/transports/redis.rs`): Publishes JSON payloads via Redis Pub/Sub to channels formatted as `<REDIS_CHANNEL_PREFIX>:<resource>:<id>:<action>`.
- **Socket.IO** (`src/transports/socketio.rs`): Runs an embedded Axum + Socket.IO server bound to `SOCKET_IO_URL` with permissive CORS. Clients join rooms by emitting a `"join"` event with a room identifier (such as an entity/object ID, a pipeline name, or `"*"` for all events). Each message is emitted both to its target room under `<event>` and to the wildcard `"*"` room under `<room>:<event>`.

### Dual-Routed Events

Events involving two entities are emitted to both involved entity keys/rooms so subscribers watching either entity receive the notification:
- `StoredEntityDocked` and `StoredEntityUndocked` route to both `target_id` and `chaser_id`.
- `StoredInventoryMigrated` routes to both `from_entity_id` and `to_entity_id`.

### Adding a New Emitted Type

1. Add `+ super::Routing<YourType>` to the `private::Router` trait bound in `src/transports/mod.rs`.
2. Implement `Routing<YourType>` in `amqp.rs`, `nats.rs`, `redis.rs`, and `socketio.rs`.
3. Pass `transports.for_pipeline()` when constructing the handler in `src/main.rs`.

### Adding a New Transport

1. Create a new module in `src/transports/` and export it in `src/transports/mod.rs`.
2. Implement `Routing<I>` for every type required by `private::Router` (which automatically provides `Transport<I>` via the blanket impl in `src/transports/mod.rs`).
3. Add configuration fields in `src/config.rs` and initialize the transport in `src/transports/init.rs`.
