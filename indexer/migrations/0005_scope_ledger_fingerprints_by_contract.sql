-- Scope ledger fingerprints by (contract_id, ledger) so multi-contract
-- ingestion (e.g. KeeperRegistry + Treasury/Governance on the same ledger)
-- tracks each contract's RPC view independently (issue #986).
CREATE TABLE IF NOT EXISTS ledger_fingerprints_new (
    contract_id     TEXT NOT NULL,
    ledger          INTEGER NOT NULL,
    event_count     INTEGER NOT NULL,
    digest          INTEGER NOT NULL,
    first_seen_at   INTEGER NOT NULL,
    PRIMARY KEY (contract_id, ledger)
);

INSERT OR IGNORE INTO ledger_fingerprints_new (
    contract_id,
    ledger,
    event_count,
    digest,
    first_seen_at
)
SELECT '', ledger, event_count, digest, first_seen_at
FROM ledger_fingerprints;

DROP TABLE ledger_fingerprints;
ALTER TABLE ledger_fingerprints_new RENAME TO ledger_fingerprints;
