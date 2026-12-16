CREATE TABLE IF NOT EXISTS events_fuel_added (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  fuel_bay_id                    NUMERIC(20, 0) NOT NULL,
  fuel_type                      BIGINT NOT NULL,
  amount                         BIGINT NOT NULL,
  resulting_amount               BIGINT NOT NULL,
  resulting_impulse              BIGINT NOT NULL,
  resulting_containment_burden   BIGINT NOT NULL,
  resulting_volatility           BIGINT NOT NULL,
  resulting_thermal_inefficiency BIGINT NOT NULL,
  resulting_unit_volume          BIGINT NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_fuel_added', 'occurred_at');
