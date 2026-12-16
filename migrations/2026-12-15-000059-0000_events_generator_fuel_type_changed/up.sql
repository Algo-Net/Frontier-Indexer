CREATE TABLE IF NOT EXISTS events_generator_fuel_type_changed (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  generator_id                   NUMERIC(20, 0) NOT NULL,
  fuel_type                      BIGINT NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_generator_fuel_type_changed', 'occurred_at');
