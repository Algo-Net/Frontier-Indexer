CREATE TABLE IF NOT EXISTS entity_metadata (
  id                             VARCHAR(66) PRIMARY KEY,
  entity_id                      VARCHAR(66) NOT NULL UNIQUE,
  component_id                   NUMERIC(20, 0) NOT NULL,
  version                        BIGINT NOT NULL,
  name                           TEXT NOT NULL,
  description                    TEXT NOT NULL,
  url                            TEXT NOT NULL,
  checkpoint_updated             BIGINT NOT NULL
);
