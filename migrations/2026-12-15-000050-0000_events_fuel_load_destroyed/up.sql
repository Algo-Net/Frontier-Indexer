CREATE TABLE IF NOT EXISTS events_fuel_load_destroyed (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  fuel_bay_id                    NUMERIC(20, 0) NOT NULL,
  fuel_type                      BIGINT,
  quantity                       BIGINT NOT NULL,
  impulse                        BIGINT NOT NULL,
  containment_burden             BIGINT NOT NULL,
  volatility                     BIGINT NOT NULL,
  thermal_inefficiency           BIGINT NOT NULL,
  unit_volume                    BIGINT NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_fuel_load_destroyed', 'occurred_at');
