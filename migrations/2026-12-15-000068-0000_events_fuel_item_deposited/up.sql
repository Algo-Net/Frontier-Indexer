CREATE TABLE IF NOT EXISTS events_fuel_item_deposited (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  item_id                        VARCHAR(66) NOT NULL,
  tenant                         TEXT NOT NULL,
  type_id                        BIGINT NOT NULL,
  variant_id                     NUMERIC(20, 0) NOT NULL,
  quantity                       BIGINT NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  fuel_bay_id                    NUMERIC(20, 0) NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_fuel_item_deposited', 'occurred_at');
