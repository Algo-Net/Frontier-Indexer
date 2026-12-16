CREATE TABLE IF NOT EXISTS eve_coin_flows (
  flow_id                        VARCHAR(100) NOT NULL,
  occurred_at                    TIMESTAMPTZ NOT NULL,
  tx_digest                      VARCHAR(66) NOT NULL,
  sender                         VARCHAR(66) NOT NULL,
  owner_address                  VARCHAR(66) NOT NULL,
  owner_kind                     TEXT NOT NULL,
  amount_in                      NUMERIC(20, 0) NOT NULL,
  amount_out                     NUMERIC(20, 0) NOT NULL,
  net_delta                      NUMERIC(21, 0) NOT NULL,
  checkpoint                     BIGINT NOT NULL,
  PRIMARY KEY (flow_id, occurred_at)
);

SELECT public.create_hypertable('eve_coin_flows', 'occurred_at');
