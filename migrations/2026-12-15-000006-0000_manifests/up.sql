CREATE TABLE IF NOT EXISTS manifests (
  id                             VARCHAR(66) PRIMARY KEY,
  version                        BIGINT NOT NULL,
  cap_id                         VARCHAR(66) NOT NULL,
  name                           TEXT NOT NULL,
  characters_table_id            VARCHAR(66) NOT NULL,
  roster_version                 BIGINT NOT NULL,
  checkpoint_updated             BIGINT NOT NULL
);

CREATE TABLE IF NOT EXISTS manifest_characters (
  table_id                       VARCHAR(66) NOT NULL,
  manifest_id                    VARCHAR(66) NOT NULL,
  character_id                   VARCHAR(66) NOT NULL,
  entry_object_id                VARCHAR(66) NOT NULL,
  checkpoint_updated             BIGINT NOT NULL,
  PRIMARY KEY (table_id, character_id)
);
