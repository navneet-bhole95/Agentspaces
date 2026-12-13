CREATE TABLE task_repositories (
    task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE RESTRICT,
    name TEXT NOT NULL,
    repo_key TEXT NOT NULL,
    attached_at INTEGER NOT NULL,
    PRIMARY KEY (task_id, name),
    UNIQUE (task_id, repo_key)
);
CREATE INDEX repository_tasks ON task_repositories(repo_key);
