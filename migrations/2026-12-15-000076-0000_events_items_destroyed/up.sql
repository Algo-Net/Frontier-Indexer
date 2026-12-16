CREATE TABLE IF NOT EXISTS events_items_destroyed (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  component_id                   NUMERIC(20, 0) NOT NULL,
  batch_index                    BIGINT NOT NULL,
  item_index                     INTEGER NOT NULL,
  tenant                         TEXT NOT NULL,
  type_id                        BIGINT NOT NULL,
  variant_id                     NUMERIC(20, 0) NOT NULL,
  quantity                       BIGINT NOT NULL,
  volume                         BIGINT NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_items_destroyed', 'occurred_at');
