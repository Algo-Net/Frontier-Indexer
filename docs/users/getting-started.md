# Getting Started
The Frontier Indexer is designed to be easy to deploy using Docker. This guide will walk you through the quickest way to get the indexer running by running it as a container.

## Deployment via Container Registry
If you don't intend to customize the indexer and just want to run it, you can pull the official image from the [GitHub Container Registry](https://github.com/Algo-Net/Frontier-Indexer/pkgs/container/frontier-indexer).

### Example Docker Compose Deployment

Create a `docker-compose.yml` file with the following content:

```yaml
services:
  postgresql:
    image: timescale/timescaledb-ha:pg17
    volumes:
      - ./postgresql:/home/postgres/pgdata/data
    environment:
      - POSTGRES_PASSWORD=postgres
    user: '$UID:$GID'
    restart: on-failure

  pgadmin:
    image: dpage/pgadmin4:latest
    ports:
      - 8080:80
    volumes:
      - ./pgadmin:/var/lib/pgadmin
    environment:
      - PGADMIN_DEFAULT_EMAIL=admin@domain.com
      - PGADMIN_DEFAULT_PASSWORD=admin
    user: '$UID:$GID'
    restart: on-failure

  indexer:
    image: ghcr.io/algo-net/frontier-indexer:latest
    ports:
      - 9184:9184
    environment:
      SUI_NETWORK: testnet
      FIRST_CHECKPOINT: 417847466

      DB_USER: postgres
      DB_PASSWORD: postgres
      DB_HOST: postgresql
      DB_PORT: 5432
      DB_NAME: postgres
      DB_SCHEMA: indexer
      DB_CONNECTION_POOL_SIZE: 10

    volumes:
      - ./indexer/pipelines.toml:/opt/indexer/bin/pipelines.toml
    restart: on-failure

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
    depends_on:
      - prometheus
```

This file will deploy a collection of containers and create directories in the same location as this file for the containers that require storage space:
- TimescaleDB container with a `postgresql` directory to store the database.
- PgAdmin container with a `pgadmin` directory to store user information. Used as the administrative tool for the database and can be accessed at `http://localhost:8080`
- Indexer container with an `indexer` directory. This directory contains the `pipelines.toml` file which can be used to enable or disable any of the pipelines in the indexer.
- Prometheus container with a `prometheus` directory to store configuration and data.
- Grafana container used to query and visualize the Prometheus data. Can be accessed at `http://localhost:8081`

If you already have your own administrative or monitoring solutions you can omit those entries from the file or replace them with other solutions you might prefer.

Run it with:
```sh
docker compose up -d
```

### Configuring Prometheus and Grafana
A ready-to-use Prometheus configuration is included at `monitoring/prometheus/prometheus.yml` (scraping `indexer:9184` every 30 seconds), along with a pre-built Grafana operational dashboard, Unified Alerting rules, and optional Discord notification provisioning under `monitoring/grafana/`.

See the [Monitoring and Alerting](monitoring.md) guide for setup instructions, dashboard import steps, and alert rule configuration.

## Next Steps

- **Configuration**: To customize how the indexer behaves, see the [Container Configuration](configuration.md) guide.
- **Monitoring**: To import the Grafana dashboard and enable alerting, see the [Monitoring and Alerting](monitoring.md) guide.
- **Data Retention**: To configure TimescaleDB retention policies for event hypertables, see the [Data Retention](data-retention.md) guide.
- **Developer Docs**: If you want to extend the indexer with your own smart contract handlers, visit the [Developer Documentation](../developers/).
