CREATE TABLE spaces (
    id TEXT PRIMARY KEY NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    ready_at INTEGER,
    archived_at INTEGER
);

CREATE TABLE tasks (
    id TEXT PRIMARY KEY NOT NULL,
    space_id TEXT NOT NULL REFERENCES spaces(id) ON DELETE RESTRICT,
    slug TEXT NOT NULL,
    title TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('delivery', 'discovery')),
    created_at INTEGER NOT NULL,
    ready_at INTEGER,
    archived_at INTEGER,
    UNIQUE (space_id, slug)
);

CREATE TABLE agents (
    id TEXT PRIMARY KEY NOT NULL,
    task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE RESTRICT,
    parent_agent_id TEXT CHECK (parent_agent_id <> id),
    role TEXT NOT NULL CHECK (role IN ('planner', 'developer', 'reviewer')),
    created_at INTEGER NOT NULL,
    ready_at INTEGER,
    current_run_id TEXT,
    archived_at INTEGER,
    UNIQUE (task_id, id),
    FOREIGN KEY (task_id, parent_agent_id) REFERENCES agents(task_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (id, current_run_id) REFERENCES runs(agent_id, id) ON DELETE RESTRICT
);

CREATE TABLE runs (
    id TEXT PRIMARY KEY NOT NULL,
    agent_id TEXT NOT NULL REFERENCES agents(id) ON DELETE RESTRICT,
    sequence INTEGER NOT NULL CHECK (sequence > 0),
    retry_key_hash TEXT UNIQUE,
    verified_identity TEXT UNIQUE,
    provider TEXT,
    surface TEXT,
    native_session_ref TEXT,
    parent_link_source TEXT CHECK (parent_link_source IN ('caller_reported', 'provider_attested')),
    initial_activity TEXT NOT NULL,
    started_at INTEGER NOT NULL,
    ready_at INTEGER,
    status TEXT NOT NULL CHECK (status IN ('registered', 'working', 'blocked', 'completed')),
    status_reason TEXT,
    activity_version INTEGER NOT NULL DEFAULT 0 CHECK (activity_version >= 0),
    last_activity_at INTEGER,
    last_activity_source TEXT CHECK (last_activity_source IN ('registration', 'caller_reported')),
    last_activity_summary TEXT,
    CHECK (retry_key_hash IS NOT NULL OR verified_identity IS NOT NULL),
    CHECK (status <> 'blocked' OR length(trim(coalesce(status_reason, ''))) > 0),
    CHECK ((ready_at IS NULL AND last_activity_at IS NULL AND last_activity_source IS NULL
        AND last_activity_summary IS NULL) OR
        (ready_at IS NOT NULL AND last_activity_at IS NOT NULL AND last_activity_source IS NOT NULL
        AND last_activity_summary IS NOT NULL)),
    UNIQUE (agent_id, sequence),
    UNIQUE (agent_id, id)
);
