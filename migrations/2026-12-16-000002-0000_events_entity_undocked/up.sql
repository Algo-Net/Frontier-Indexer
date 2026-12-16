CREATE TABLE IF NOT EXISTS events_entity_undocked (
  event_id                       VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  target_id                      VARCHAR(66) NOT NULL,
  chaser_id                      VARCHAR(66) NOT NULL,
  PRIMARY KEY (event_id, occurred_at)
);

SELECT public.create_hypertable('events_entity_undocked', 'occurred_at');
