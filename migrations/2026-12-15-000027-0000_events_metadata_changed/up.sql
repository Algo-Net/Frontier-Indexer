CREATE TABLE IF NOT EXISTS events_metadata_changed (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  item_id                        VARCHAR(20) NOT NULL,
  tenant                         TEXT NOT NULL,
  name                           TEXT NOT NULL,
  description                    TEXT NOT NULL,
  url                            TEXT NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_metadata_changed', 'occurred_at');
