CREATE TABLE IF NOT EXISTS eve_currency (
  id                             VARCHAR(66) PRIMARY KEY,
  decimals                       SMALLINT NOT NULL,
  name                           TEXT NOT NULL,
  symbol                         TEXT NOT NULL,
  description                    TEXT NOT NULL,
  icon_url                       TEXT NOT NULL,
  total_supply                   NUMERIC(20, 0),
  checkpoint_updated             BIGINT NOT NULL
);
