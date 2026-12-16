CREATE TABLE IF NOT EXISTS events_module_disconnected (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  module_id                      NUMERIC(20, 0) NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_module_disconnected', 'occurred_at');
