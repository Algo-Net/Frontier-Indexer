CREATE TABLE IF NOT EXISTS entities (
  id                             VARCHAR(66) PRIMARY KEY,
  version                        BIGINT NOT NULL,
  item_id                        VARCHAR(20) NOT NULL,
  tenant                         TEXT NOT NULL,
  access_cap_id                  VARCHAR(66),
  component_ids                  NUMERIC(20, 0)[] NOT NULL,
  checkpoint_updated             BIGINT NOT NULL
);
