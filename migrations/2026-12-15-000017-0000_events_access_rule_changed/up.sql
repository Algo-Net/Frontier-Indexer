CREATE TABLE IF NOT EXISTS events_access_rule_changed (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  entity_id                      VARCHAR(66) NOT NULL,
  permission                     TEXT NOT NULL,
  action                         TEXT,
  is_set                         BOOLEAN NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_access_rule_changed', 'occurred_at');
