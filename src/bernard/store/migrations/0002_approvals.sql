CREATE TABLE approvals (
    id TEXT PRIMARY KEY NOT NULL,
    task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE RESTRICT,
    requester_run_id TEXT NOT NULL REFERENCES runs(id) ON DELETE RESTRICT,
    request_key TEXT NOT NULL,
    owner_key TEXT NOT NULL CHECK (owner_key = 'local_owner'),
    scope TEXT NOT NULL CHECK (length(trim(scope)) > 0),
    rationale TEXT NOT NULL CHECK (length(trim(rationale)) > 0),
    created_at INTEGER NOT NULL,
    resolved_at INTEGER,
    resolved_by TEXT,
    decision TEXT CHECK (decision IN ('approve', 'reject')),
    decision_reason TEXT,
    UNIQUE (requester_run_id, request_key),
    CHECK (decision_reason IS NULL OR length(trim(decision_reason)) > 0),
    CHECK (
        (resolved_at IS NULL AND resolved_by IS NULL AND decision IS NULL AND decision_reason IS NULL)
        OR
        (resolved_at IS NOT NULL AND resolved_by IS NOT NULL AND resolved_by = owner_key AND decision IS NOT NULL)
    )
);

CREATE INDEX approvals_pending_by_owner ON approvals(owner_key, created_at, id) WHERE resolved_at IS NULL;
CREATE INDEX approvals_resolved_by_owner ON approvals(owner_key, resolved_at DESC, id) WHERE resolved_at IS NOT NULL;
CREATE INDEX approvals_task_history ON approvals(task_id, created_at, id);
