CREATE TABLE IF NOT EXISTS access_caps (
  id                             VARCHAR(66) PRIMARY KEY,
  version                        BIGINT NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  transferable                   BOOLEAN NOT NULL,
  owner_address                  VARCHAR(66) NOT NULL,
  owner_kind                     TEXT NOT NULL,
  checkpoint_updated             BIGINT NOT NULL
);
