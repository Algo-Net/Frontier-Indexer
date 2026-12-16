CREATE TABLE IF NOT EXISTS events_manifest_created (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  manifest_id                    VARCHAR(66) NOT NULL,
  cap_id                         VARCHAR(66) NOT NULL,
  name                           TEXT NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_manifest_created', 'occurred_at');
