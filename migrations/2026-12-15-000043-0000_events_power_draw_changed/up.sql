CREATE TABLE IF NOT EXISTS events_power_draw_changed (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  module_id                      NUMERIC(20, 0) NOT NULL,
  active_draw                    BIGINT NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_power_draw_changed', 'occurred_at');
