CREATE TABLE IF NOT EXISTS power_grids (
  id                             VARCHAR(66) PRIMARY KEY,
  entity_id                      VARCHAR(66) NOT NULL UNIQUE,
  component_id                   NUMERIC(20, 0) NOT NULL,
  version                        BIGINT NOT NULL,
  on_at_last_settled             BOOLEAN NOT NULL,
  last_settled_ms                BIGINT NOT NULL,
  checkpoint_updated             BIGINT NOT NULL
);

CREATE TABLE IF NOT EXISTS power_grid_modules (
  grid_id                        VARCHAR(66) NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  module_id                      NUMERIC(20, 0) NOT NULL,
  power_req                      BIGINT NOT NULL,
  draw_kind                      TEXT NOT NULL,
  priority                       BIGINT NOT NULL,
  line_loss                      BIGINT NOT NULL,
  desired_online                 BOOLEAN NOT NULL,
  active_draw_at_last_settled    BIGINT NOT NULL,
  checkpoint_updated             BIGINT NOT NULL,
  PRIMARY KEY (grid_id, module_id)
);

CREATE TABLE IF NOT EXISTS power_grid_generators (
  grid_id                        VARCHAR(66) NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  generator_id                   NUMERIC(20, 0) NOT NULL,
  fuel_type                      BIGINT NOT NULL,
  selectable_fuel_types          BIGINT[] NOT NULL,
  max_output_mw                  BIGINT NOT NULL,
  impulse_limit                  BIGINT NOT NULL,
  volatility_limit               BIGINT NOT NULL,
  online                         BOOLEAN NOT NULL,
  checkpoint_updated             BIGINT NOT NULL,
  PRIMARY KEY (grid_id, generator_id)
);

CREATE TABLE IF NOT EXISTS power_grid_fuel_bays (
  grid_id                        VARCHAR(66) NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  fuel_bay_id                    NUMERIC(20, 0) NOT NULL,
  capacity                       BIGINT NOT NULL,
  containment_rating             BIGINT NOT NULL,
  online                         BOOLEAN NOT NULL,
  fuel_type                      BIGINT,
  fuel_quantity                  BIGINT NOT NULL,
  fuel_impulse                   BIGINT NOT NULL,
  fuel_containment_burden        BIGINT NOT NULL,
  fuel_volatility                BIGINT NOT NULL,
  fuel_thermal_inefficiency      BIGINT NOT NULL,
  fuel_unit_volume               BIGINT NOT NULL,
  checkpoint_updated             BIGINT NOT NULL,
  PRIMARY KEY (grid_id, fuel_bay_id)
);

CREATE TABLE IF NOT EXISTS power_grid_stashed_fuels (
  grid_id                        VARCHAR(66) NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  fuel_bay_id                    NUMERIC(20, 0) NOT NULL,
  fuel_type                      BIGINT,
  quantity                       BIGINT NOT NULL,
  impulse                        BIGINT NOT NULL,
  containment_burden             BIGINT NOT NULL,
  volatility                     BIGINT NOT NULL,
  thermal_inefficiency           BIGINT NOT NULL,
  unit_volume                    BIGINT NOT NULL,
  checkpoint_updated             BIGINT NOT NULL,
  PRIMARY KEY (grid_id, fuel_bay_id)
);
