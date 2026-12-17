-- Retroactive miss reports: one JSON report per gap found after an earlier Go.
CREATE TABLE IF NOT EXISTS miss_reports (
    id TEXT PRIMARY KEY,
    system_id TEXT NOT NULL,
    data TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS miss_reports_system_idx ON miss_reports (system_id, created_at);

-- Rules a user applied from a miss report. One rule per System, kind and area kind.
CREATE TABLE IF NOT EXISTS system_rules (
    system_id TEXT NOT NULL,
    rule_kind TEXT NOT NULL,
    area_kind TEXT NOT NULL,
    detail TEXT NOT NULL,
    created_at TEXT NOT NULL,
    PRIMARY KEY (system_id, rule_kind, area_kind)
);
