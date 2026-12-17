# Monitoring and Alerting

The indexer exposes Prometheus metrics on `0.0.0.0:9184/metrics` by default (configurable via `METRICS_ADDRESS`). Ready-to-use Prometheus and Grafana configuration files are included in the repository under `monitoring/`:

```text
monitoring/
├── prometheus/
│   └── prometheus.yml
└── grafana/
    ├── dashboards/
    │   └── frontier-indexer.json
    └── provisioning/
        └── alerting/
            ├── frontier-indexer-alerts.yaml
            └── frontier-indexer-discord.yaml
```

## Prometheus

[monitoring/prometheus/prometheus.yml](../../monitoring/prometheus/prometheus.yml) scrapes the indexer metrics endpoint every 30 seconds:

```yaml
global:
  scrape_interval: 30s

scrape_configs:
  - job_name: 'frontier-indexer'
    static_configs:
      - targets: ['indexer:9184']
```

Update `targets` if your indexer runs on a different host or port.

## Grafana Dashboard

[monitoring/grafana/dashboards/frontier-indexer.json](../../monitoring/grafana/dashboards/frontier-indexer.json) (`uid: adlwrk8`) provides the **Frontier Indexer - Complete Operational Dashboard**, organized into four tiers:

1. **Tier 1 — Global Sync Status & Health**: Active pipeline count, synced checkpoint & epoch, max DB watermark lag, stream connection failures, commit failures & retries, worst-case checkpoint gap behind chain head, and the top 10 most lagging pipelines.
2. **Tier 2 — Ingestion & Data Stream Traffic**: Checkpoint ingestion throughput, skipped/out-of-order stream anomalies, upstream fetch retries by reason, network ingest bandwidth, p50/p95 fetch and end-to-end lag, and ingested Sui transaction/event/object activity.
3. **Tier 3 — Collector & Engine Pipeline Capacity**: Pipeline concurrency load vs. limits, handler & collector latencies (avg & p95), collector batch size & commit transaction rows, and row production rates.
4. **Tier 4 — Database Storage Layer & Pool Health**: Connection pool utilization, pool acquisitions/timeouts/closures, DB commit & pool acquire latency, row write throughput, and committer write batches.

### Importing the Dashboard

1. In Grafana, add your Prometheus instance as a data source (default data source UID is used by the dashboard panels).
2. Navigate to **Dashboards -> New -> Import** and upload `monitoring/grafana/dashboards/frontier-indexer.json`.

## Grafana Alerting

[monitoring/grafana/provisioning/alerting/frontier-indexer-alerts.yaml](../../monitoring/grafana/provisioning/alerting/frontier-indexer-alerts.yaml) provisions six Unified Alerting rules under the **Frontier Indexer** folder (evaluated every `30s`):

| Rule UID | Severity | Condition | Pending (`for`) |
| --- | --- | --- | --- |
| `frontier_pipeline_lag_warn` | `warning` | Any pipeline DB watermark age `> 30s` | `2m` |
| `frontier_pipeline_lag_crit` | `critical` | Any pipeline DB watermark age `> 120s` | `2m` |
| `frontier_pipeline_stalled` | `critical` | Any pipeline DB checkpoint watermark has not advanced over the last `3m` | `2m` |
| `frontier_checkpoint_gap_high` | `warning` | Worst-case gap behind latest streamed checkpoint `> 50` checkpoints | `2m` |
| `frontier_pipelines_missing` | `critical` | Fewer than `60` pipelines reporting DB watermarks (or scrape/process down) | `1m` |
| `frontier_untracked_world_package_upgrade` | `warning` | Opt-in `world_package_upgrades` pipeline detects a newly published upgrade to a tracked world package | `0s` |

> [!NOTE]
> The `world_package_upgrades` pipeline is opt-in and disabled by default (`world_package_upgrades = false` in `pipelines.toml`). When disabled, `frontier_untracked_world_package_upgrade` remains `OK` (`noDataState: OK`) with zero overhead. Set `world_package_upgrades = true` to receive notifications whenever a new version of a tracked world contract is published on-chain.

### Required Customization Before Mounting

1. **Datasource UID**: Replace every occurrence of `YOUR_SOURCE_ID` in `frontier-indexer-alerts.yaml` with the actual UID of your Prometheus datasource in Grafana (**Connections -> Data sources -> \<your datasource\>**, visible in the browser URL `.../datasources/edit/<UID>`).
2. **Expected Pipeline Count**: Adjust the threshold on `frontier_pipelines_missing` (default `< 60`) to match the number of pipelines you have enabled in `pipelines.toml` (for example, `78` with the default v1 configuration).

Mount the edited file into Grafana at:

```text
/etc/grafana/provisioning/alerting/frontier-indexer-alerts.yaml
```

## Discord Notifications (Optional)

[monitoring/grafana/provisioning/alerting/frontier-indexer-discord.yaml](../../monitoring/grafana/provisioning/alerting/frontier-indexer-discord.yaml) provisions a `discord-frontier-indexer` contact point and default notification policy (grouped by `alertname` and `severity`, summarizing up to 10 affected pipelines per message).

Mount it into Grafana at:

```text
/etc/grafana/provisioning/alerting/frontier-indexer-discord.yaml
```

Set the following environment variables on the Grafana container:

| Variable | Required | Description |
| --- | --- | --- |
| `DISCORD_WEBHOOK_URL` | Yes | Discord webhook URL (`https://discord.com/api/webhooks/<ID>/<TOKEN>`) |
| `GF_SERVER_ROOT_URL` | No | Public Grafana URL so alert notifications include clickable links to the dashboard |

## Example Docker Compose Snippet

```yaml
  prometheus:
    image: prom/prometheus:latest
    ports:
      - 9090:9090
    volumes:
      - ./monitoring/prometheus/prometheus.yml:/etc/prometheus/prometheus.yml:ro
      - ./prometheus/data/:/prometheus
    command:
      - '--config.file=/etc/prometheus/prometheus.yml'
      - '--storage.tsdb.path=/prometheus'

  grafana:
    image: grafana/grafana:latest
    ports:
      - 8081:3000
    environment:
      - GF_SECURITY_ADMIN_PASSWORD=Grafan@321
      - DISCORD_WEBHOOK_URL=${DISCORD_WEBHOOK_URL}
      - GF_SERVER_ROOT_URL=${GF_SERVER_ROOT_URL:-http://localhost:8081}
    volumes:
      - ./monitoring/grafana/provisioning/alerting/frontier-indexer-alerts.yaml:/etc/grafana/provisioning/alerting/frontier-indexer-alerts.yaml:ro
      - ./monitoring/grafana/provisioning/alerting/frontier-indexer-discord.yaml:/etc/grafana/provisioning/alerting/frontier-indexer-discord.yaml:ro
    depends_on:
      - prometheus
```
