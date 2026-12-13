CREATE TABLE capture_sources (
    run_id TEXT PRIMARY KEY REFERENCES runs(id) ON DELETE RESTRICT,
    source_path TEXT,
    source_session TEXT,
    status TEXT NOT NULL DEFAULT 'unavailable',
    detail TEXT,
    checked_at INTEGER,
    rex_session TEXT,
    rex_block TEXT,
    rex_status TEXT,
    rex_checked_at INTEGER
);
CREATE TABLE transcript_messages (
    sequence INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id TEXT NOT NULL REFERENCES runs(id) ON DELETE RESTRICT,
    source_id TEXT NOT NULL,
    role TEXT NOT NULL CHECK(role IN ('user', 'assistant')),
    content TEXT NOT NULL,
    timestamp TEXT,
    UNIQUE(run_id, source_id)
);
CREATE INDEX transcript_run_order ON transcript_messages(run_id, sequence);
