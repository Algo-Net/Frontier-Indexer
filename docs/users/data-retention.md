# Data Retention

The indexer utilizes [TimescaleDB](https://www.timescale.com/) hypertables to store event data. Because the volume of blockchain events can be massive, it is important to consider data retention to prevent the database from growing indefinitely and consuming all available disk space.

## How Retention Works in TimescaleDB

TimescaleDB organizes data into "chunks" based on the time dimension (in this project, the `occurred_at` column). Retention is handled by dropping entire chunks that are older than a specified interval. This is significantly more efficient than running standard SQL `DELETE` statements, as it simply removes files from the disk.

## Adjusting Retention for the Indexer

To set up a retention policy, you must use the `add_retention_policy` function provided by TimescaleDB. This should be executed as a superuser or the database owner.

### Example: Setting a 30-Day Retention Policy

If you want to keep event data for 30 days and automatically drop anything older, run the following SQL command for each hypertable:

```sql
SELECT add_retention_policy('events_item_deposited', INTERVAL '30 days');
```

### Common Hypertables to Manage

All `events_*` tables in the `indexer` schema, as well as `killmails` and `eve_coin_flows`, are hypertables partitioned by `occurred_at`. You should consider applying retention policies to the highest-volume tables whose old historical records you do not need to keep online, such as:

- **Entity & Docking Events**: `events_entity_docked`, `events_entity_undocked`, `events_metadata_changed`
- **Inventory & Item Events**: `events_item_minted`, `events_item_burned`, `events_item_deposited`, `events_items_deposited`, `events_item_withdrawn`, `events_items_withdrawn`, `events_items_destroyed`, `events_inventory_migrated`
- **Power, Fuel & Module Events**: `events_fuel_added`, `events_fuel_withdrawn`, `events_fuel_siphoned`, `events_fuel_item_deposited`, `events_fuel_load_destroyed`, `events_fuel_bay_toggled`, `events_generator_toggled`, `events_generator_output_changed`, `events_power_toggled`, `events_power_draw_changed`, `events_module_desired_state_changed`
- **Access & Manifest Events**: `events_access_rule_changed`, `events_access_open_changed`, `events_access_status_changed`, `events_manifest_characters_added`, `events_manifest_characters_removed`
- **Killmails & Currency Flows**: `killmails`, `eve_coin_flows`

To list every hypertable currently present in your `indexer` schema:

```sql
SELECT hypertable_name
FROM timescaledb_information.hypertables
WHERE hypertable_schema = 'indexer'
ORDER BY hypertable_name;
```

### Checking Current Policies

You can view all active retention policies in your database by querying the `timescaledb_information.jobs` view:

```sql
SELECT hypertable_name, config
FROM timescaledb_information.jobs
WHERE proc_name = 'policy_retention';
```

### Removing a Retention Policy

If you need to change the interval or remove the policy entirely, use the `remove_retention_policy` function:

```sql
SELECT remove_retention_policy('events_character_created');
```

## Recommendations

- **Cold Storage**: If you need to keep data for longer than 30-90 days but don't need it to be immediately queryable, consider using TimescaleDB's **compression** features before the retention policy kicks in.
- **Monitoring**: Regularly monitor your disk usage and the size of your hypertables to determine the optimal retention interval for your specific needs.
