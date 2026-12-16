CREATE TABLE IF NOT EXISTS entity_policies (
  id                             VARCHAR(66) PRIMARY KEY,
  entity_id                      VARCHAR(66) NOT NULL UNIQUE,
  version                        BIGINT NOT NULL,
  open                           BOOLEAN NOT NULL,
  status                         TEXT NOT NULL,
  manifest_id                    VARCHAR(66),
  checkpoint_updated             BIGINT NOT NULL
);

CREATE TABLE IF NOT EXISTS entity_policy_rules (
  policy_id                      VARCHAR(66) NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  permission                     TEXT NOT NULL,
  action                         TEXT NOT NULL,
  requirement_index              INTEGER NOT NULL,
  type_name                      TEXT NOT NULL,
  package_id                     VARCHAR(66) NOT NULL,
  module_name                    TEXT NOT NULL,
  struct_name                    TEXT NOT NULL,
  component_id                   NUMERIC(20, 0),
  data                           TEXT NOT NULL,
  checkpoint_updated             BIGINT NOT NULL,
  PRIMARY KEY (policy_id, permission, action, requirement_index)
);
