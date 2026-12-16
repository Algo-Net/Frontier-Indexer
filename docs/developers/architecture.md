# System Architecture

The indexer is designed to process Sui blockchain checkpoints and project on-chain state into a relational PostgreSQL database. It can also broadcast committed events and object updates in real time using AMQP, NATS, Redis Pub/Sub, and Socket.IO.

## Framework

The project is built on top of [`sui-indexer-alt-framework`](https://github.com/Algo-Net/sui), which provides the core logic for:
- **Ingestion**: Fetching full checkpoint data (transactions, effects, events, and object changes) from a remote Sui checkpoint store, cloud bucket, fullnode gRPC stream, or local directory.
- **Sequential Pipelines**: An ordered processing system that guarantees checkpoints are committed in sequence, keeping the database monotonically advancing and consistent.
- **Checkpointing**: Tracking the last committed checkpoint per pipeline so the indexer can resume where it left off after a restart.

## Data Flow

```
Sui Checkpoint Store / Stream / Local Path
  |
  v
Ingestion Client        Fetches full checkpoint content
  |
  v
Sequential Pipelines    Broadcasts checkpoints to enabled Handlers (via pipelines.toml or PIPELINES)
  |
  v
Handlers                Filters relevant packages, deserializes BCS payloads, and deduplicates mutations
  |
  v
Database                Commits batched events and object updates to PostgreSQL via Diesel
  |
  v
Event Emitter           Dispatches batches in post_commit to configured transports after DB commit succeeds
```

1. **Ingestion Client**: Pulls checkpoint bundles from a remote store (e.g. `https://checkpoints.testnet.sui.io`), cloud object store (S3, GCS, Azure), fullnode gRPC stream (e.g. `https://fullnode.testnet.sui.io:443`), or local path.
2. **Sequential Pipelines**: Fans each checkpoint out to every enabled handler, batches results, and manages the commit cycle according to the `Sequential` and `Ingestion` configuration settings. Active pipelines are controlled by `./pipelines.toml` unless overridden by the `PIPELINES` environment variable.
3. **Handlers**: Each handler implements `Processor` (filtering and BCS transformation) and `Handler` (batching, transactional database commits, and `post_commit` emission). See [World Contracts Integration](./world_contracts.md) for details on how handlers are structured.
4. **Database**: PostgreSQL with TimescaleDB, managed through Diesel. Migrations are embedded at compile time and run automatically on startup. See [Database and Models](./database.md).
5. **Event Emitter**: Each pipeline holds an `Arc<Emitter<T>>`. Inside `Handler::post_commit`, after the database transaction succeeds, the committed batch is dispatched asynchronously to all active transports. See [Emitters and Transports](./emitters-and-transports.md).

## Context

The `AppContext` struct (`src/lib.rs`) is constructed once at startup and shared across all handlers. It holds:
- `env`: The target Sui network environment (`Mainnet` or `Testnet`).
- `world_packages`, `app_packages`, and `sui_packages`: Sets of known package addresses to index (with optional sandbox overrides).
- `tables`: An `Arc<TableRegistry>` loaded from PostgreSQL at startup, mapping Move `Table` and `LinkedTable` object IDs to their parent structs and field names.
- Helper methods for transaction pre-filtering (`is_indexed_tx`) and matching world/Sui objects, events, dynamic fields, entity components, coins, and currency objects.

## Monitoring

The system exposes Prometheus metrics via `MetricsService` on `0.0.0.0:9184` by default (configurable via `METRICS_ADDRESS`), registered under the `frontier` namespace including `frontier_indexer_db` connection pool statistics. Pre-built Prometheus scrape config, Grafana dashboard, and Unified Alerting rules are provided under `monitoring/` — see [Monitoring and Alerting](../users/monitoring.md).
