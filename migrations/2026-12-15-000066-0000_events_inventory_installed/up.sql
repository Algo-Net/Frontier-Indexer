CREATE TABLE IF NOT EXISTS events_inventory_installed (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  component_id                   NUMERIC(20, 0) NOT NULL,
  inventory_type_id              BIGINT NOT NULL,
  name                           TEXT,
  capacity                       BIGINT NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_inventory_installed', 'occurred_at');
