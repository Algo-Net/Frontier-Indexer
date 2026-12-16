CREATE TABLE IF NOT EXISTS inventories (
  id                             VARCHAR(66) PRIMARY KEY,
  entity_id                      VARCHAR(66) NOT NULL,
  component_id                   NUMERIC(20, 0) NOT NULL,
  version                        BIGINT NOT NULL,
  name                           TEXT,
  type_id                        BIGINT NOT NULL,
  capacity                       BIGINT NOT NULL,
  used                           BIGINT NOT NULL,
  balances_table_id              VARCHAR(66) NOT NULL,
  checkpoint_updated             BIGINT NOT NULL
);

CREATE TABLE IF NOT EXISTS inventory_balances (
  table_id                       VARCHAR(66) NOT NULL,
  tenant                         TEXT NOT NULL,
  type_id                        BIGINT NOT NULL,
  variant_id                     NUMERIC(20, 0) NOT NULL,
  quantity                       BIGINT NOT NULL,
  unit_volume                    BIGINT NOT NULL,
  decimals                       SMALLINT NOT NULL,
  entry_object_id                VARCHAR(66) NOT NULL,
  checkpoint_updated             BIGINT NOT NULL,
  PRIMARY KEY (table_id, tenant, type_id, variant_id)
);
