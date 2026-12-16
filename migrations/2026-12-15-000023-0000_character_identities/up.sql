CREATE TABLE IF NOT EXISTS character_identities (
  id                             VARCHAR(66) PRIMARY KEY,
  entity_id                      VARCHAR(66) NOT NULL UNIQUE,
  component_id                   NUMERIC(20, 0) NOT NULL,
  version                        BIGINT NOT NULL,
  name                           TEXT,
  tribe_id                       VARCHAR(20) NOT NULL,
  owner_address                  VARCHAR(66) NOT NULL,
  checkpoint_updated             BIGINT NOT NULL
);
