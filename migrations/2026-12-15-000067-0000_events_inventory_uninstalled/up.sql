CREATE TABLE IF NOT EXISTS events_inventory_uninstalled (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  component_id                   NUMERIC(20, 0) NOT NULL,
  used_before                    BIGINT NOT NULL,
  balance_count                  BIGINT NOT NULL,
  batch_count                    BIGINT NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_inventory_uninstalled', 'occurred_at');
