CREATE TABLE IF NOT EXISTS generic_modules (
  id                             VARCHAR(66) PRIMARY KEY,
  entity_id                      VARCHAR(66) NOT NULL,
  component_id                   NUMERIC(20, 0) NOT NULL,
  version                        BIGINT NOT NULL,
  name                           TEXT,
  type_id                        BIGINT NOT NULL,
  data                           TEXT NOT NULL,
  checkpoint_updated             BIGINT NOT NULL
);
