CREATE TABLE IF NOT EXISTS admin_acl_entries (
  table_id                       VARCHAR(66) NOT NULL,
  acl_id                         VARCHAR(66) NOT NULL,
  role                           TEXT NOT NULL,
  address                        VARCHAR(66) NOT NULL,
  entry_object_id                VARCHAR(66) NOT NULL,
  checkpoint_updated             BIGINT NOT NULL,
  PRIMARY KEY (table_id, address)
);
