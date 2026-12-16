CREATE TABLE IF NOT EXISTS events_manifest_characters_removed (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  manifest_id                    VARCHAR(66) NOT NULL,
  characters                     TEXT[] NOT NULL,
  roster_version                 BIGINT NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_manifest_characters_removed', 'occurred_at');
