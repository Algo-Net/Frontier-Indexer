CREATE TABLE IF NOT EXISTS fuel_bays (
  id                             VARCHAR(66) PRIMARY KEY,
  entity_id                      VARCHAR(66) NOT NULL,
  component_id                   NUMERIC(20, 0) NOT NULL,
  version                        BIGINT NOT NULL,
  name                           TEXT,
  checkpoint_updated             BIGINT NOT NULL
);
