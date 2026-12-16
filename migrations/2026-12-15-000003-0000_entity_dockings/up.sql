CREATE TABLE IF NOT EXISTS entity_dockings (
  entity_id                      VARCHAR(66) NOT NULL,
  docked_entity_id               VARCHAR(66) NOT NULL,
  df_object_id                   VARCHAR(66) NOT NULL,
  checkpoint_updated             BIGINT NOT NULL,
  PRIMARY KEY (entity_id, docked_entity_id)
);
