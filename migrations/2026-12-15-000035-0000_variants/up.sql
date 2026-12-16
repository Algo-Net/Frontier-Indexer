CREATE TABLE IF NOT EXISTS variants (
  id                             VARCHAR(66) PRIMARY KEY,
  tenant                         TEXT NOT NULL,
  type_id                        BIGINT NOT NULL,
  variant_id                     NUMERIC(20, 0) NOT NULL,
  decimals                       SMALLINT NOT NULL,
  quantity_kind                  TEXT NOT NULL,
  unit_volume                    BIGINT NOT NULL,
  UNIQUE (tenant, type_id, variant_id)
);

CREATE TABLE IF NOT EXISTS variant_properties (
  variant_object_id              VARCHAR(66) NOT NULL,
  property_id                    INTEGER NOT NULL,
  magnitude                      NUMERIC(39, 0) NOT NULL,
  negative                       BOOLEAN NOT NULL,
  PRIMARY KEY (variant_object_id, property_id)
);
