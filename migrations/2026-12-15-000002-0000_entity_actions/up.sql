CREATE TABLE IF NOT EXISTS entity_actions (
  entity_id                      VARCHAR(66) NOT NULL,
  scope                          TEXT NOT NULL,
  name                           TEXT NOT NULL,
  version                        BIGINT NOT NULL,
  df_object_id                   VARCHAR(66) NOT NULL,
  checkpoint_updated             BIGINT NOT NULL,
  PRIMARY KEY (entity_id, scope, name)
);

CREATE TABLE IF NOT EXISTS entity_action_requirements (
  entity_id                      VARCHAR(66) NOT NULL,
  scope                          TEXT NOT NULL,
  action_name                    TEXT NOT NULL,
  requirement_index              INTEGER NOT NULL,
  type_name                      TEXT NOT NULL,
  package_id                     VARCHAR(66) NOT NULL,
  module_name                    TEXT NOT NULL,
  struct_name                    TEXT NOT NULL,
  component_id                   NUMERIC(20, 0),
  data                           TEXT NOT NULL,
  checkpoint_updated             BIGINT NOT NULL,
  PRIMARY KEY (entity_id, scope, action_name, requirement_index)
);
