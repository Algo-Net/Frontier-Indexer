CREATE TABLE IF NOT EXISTS manifest_caps (
  id                             VARCHAR(66) PRIMARY KEY,
  manifest_id                    VARCHAR(66) NOT NULL,
  owner_address                  VARCHAR(66) NOT NULL,
  owner_kind                     TEXT NOT NULL,
  checkpoint_updated             BIGINT NOT NULL
);
