CREATE TABLE IF NOT EXISTS events_module_power_spec_changed (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  item_id                        VARCHAR(20) NOT NULL,
  tenant                         TEXT NOT NULL,
  module_id                      NUMERIC(20, 0) NOT NULL,
  power_req                      BIGINT NOT NULL,
  draw_kind                      TEXT NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_module_power_spec_changed', 'occurred_at');
