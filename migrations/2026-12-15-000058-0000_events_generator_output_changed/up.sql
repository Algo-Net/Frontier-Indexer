CREATE TABLE IF NOT EXISTS events_generator_output_changed (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  item_id                        VARCHAR(20) NOT NULL,
  tenant                         TEXT NOT NULL,
  generator_id                   NUMERIC(20, 0) NOT NULL,
  max_output_mw                  BIGINT NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_generator_output_changed', 'occurred_at');
