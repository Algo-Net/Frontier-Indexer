CREATE TABLE IF NOT EXISTS eve_treasury (
  id                             VARCHAR(66) PRIMARY KEY,
  balance                        NUMERIC(20, 0) NOT NULL,
  owner_address                  VARCHAR(66) NOT NULL,
  checkpoint_updated             BIGINT NOT NULL
);
