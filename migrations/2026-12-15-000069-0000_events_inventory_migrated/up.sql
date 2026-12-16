CREATE TABLE IF NOT EXISTS events_inventory_migrated (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  from_entity_id                 VARCHAR(66) NOT NULL,
  to_entity_id                   VARCHAR(66) NOT NULL,
  component_id                   NUMERIC(20, 0) NOT NULL,
  inventory_type_id              BIGINT NOT NULL,
  capacity                       BIGINT NOT NULL,
  used                           BIGINT NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_inventory_migrated', 'occurred_at');
