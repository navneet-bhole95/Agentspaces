CREATE TABLE IF NOT EXISTS run_baselines (
    run_id TEXT NOT NULL REFERENCES runs(id),
    repository TEXT NOT NULL,
    repo_key TEXT NOT NULL,
    base_commit TEXT NOT NULL,
    dirty TEXT NOT NULL,
    PRIMARY KEY(run_id, repository)
);
