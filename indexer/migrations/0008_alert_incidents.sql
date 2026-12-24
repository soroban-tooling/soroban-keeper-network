-- Persistent deduplication table for AlertManager incidents (issue #979).
-- Ensures alert deduplication survives indexer restarts without unbounded
-- in-memory HashSet growth.
CREATE TABLE IF NOT EXISTS alert_incidents (
    incident_key  TEXT PRIMARY KEY,
    rule_id       TEXT NOT NULL,
    dispatched_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_alert_incidents_rule_id
    ON alert_incidents (rule_id);
