CREATE TABLE IF NOT EXISTS events_layout_section_added (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  section_id                     NUMERIC(20, 0) NOT NULL,
  module_ids                     NUMERIC(20, 0)[] NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_layout_section_added', 'occurred_at');
