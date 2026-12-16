CREATE TABLE IF NOT EXISTS creation_layouts (
  id                             VARCHAR(66) PRIMARY KEY,
  entity_id                      VARCHAR(66) NOT NULL UNIQUE,
  component_id                   NUMERIC(20, 0) NOT NULL,
  version                        BIGINT NOT NULL,
  section_ids                    NUMERIC(20, 0)[] NOT NULL,
  sections_table_id              VARCHAR(66) NOT NULL,
  module_to_section_table_id     VARCHAR(66) NOT NULL,
  checkpoint_updated             BIGINT NOT NULL
);

CREATE TABLE IF NOT EXISTS creation_layout_sections (
  table_id                       VARCHAR(66) NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  section_id                     NUMERIC(20, 0) NOT NULL,
  module_ids                     NUMERIC(20, 0)[] NOT NULL,
  entry_object_id                VARCHAR(66) NOT NULL,
  checkpoint_updated             BIGINT NOT NULL,
  PRIMARY KEY (table_id, section_id)
);

CREATE TABLE IF NOT EXISTS creation_layout_modules (
  table_id                       VARCHAR(66) NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  module_id                      NUMERIC(20, 0) NOT NULL,
  section_id                     NUMERIC(20, 0) NOT NULL,
  entry_object_id                VARCHAR(66) NOT NULL,
  checkpoint_updated             BIGINT NOT NULL,
  PRIMARY KEY (table_id, module_id)
);
