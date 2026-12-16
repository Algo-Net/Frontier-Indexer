CREATE TABLE IF NOT EXISTS events_generator_connected (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  generator_id                   NUMERIC(20, 0) NOT NULL,
  fuel_type                      BIGINT NOT NULL,
  selectable_fuel_types          BIGINT[] NOT NULL,
  max_output_mw                  BIGINT NOT NULL,
  impulse_limit                  BIGINT NOT NULL,
  volatility_limit               BIGINT NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_generator_connected', 'occurred_at');
