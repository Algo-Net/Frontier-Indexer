CREATE TABLE IF NOT EXISTS events_access_manifest_attached (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  manifest_id                    VARCHAR(66) NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_access_manifest_attached', 'occurred_at');
