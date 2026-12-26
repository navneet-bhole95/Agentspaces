use anyhow::Result;
use bernard::{Bernard, RegisterAgent};
use std::fs;
use std::path::Path;

fn registered(dir: &Path) -> Result<String> {
    let tracker = Bernard::init(dir)?;
    tracker.create_space("workspace", "Workspace")?;
    tracker.create_task("workspace", "upgrade", "Upgrade", false)?;
    let agent = tracker.register_agent(RegisterAgent {
        space: "workspace".into(),
        task: "upgrade".into(),
        activity: "Seeded before the schema change".into(),
        registration_key: uuid::Uuid::new_v4().to_string(),
        parent_agent_id: None,
        role: None,
        provider: None,
        surface: None,
        native_session_ref: None,
        resume_agent_id: None,
        previous_run_key: None,
    })?;
    Ok(agent.agent_id)
}

fn raw(dir: &Path) -> Result<rusqlite::Connection> {
    Ok(rusqlite::Connection::open(dir.join("state.sqlite3"))?)
}

fn schema_version(connection: &rusqlite::Connection) -> Result<i64> {
    Ok(connection.query_row("PRAGMA user_version", [], |row| row.get(0))?)
}

fn state_bytes(dir: &Path) -> Result<Vec<u8>> {
    Ok(fs::read(dir.join("state.sqlite3"))?)
}

#[test]
fn schema_upgrade_from_v3_preserves_registered_agents() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let agent_id = registered(dir.path())?;
    let connection = raw(dir.path())?;
    connection.execute_batch("DROP TABLE task_repositories; PRAGMA user_version=3;")?;
    assert_eq!(schema_version(&connection)?, 3);

    let upgraded = Bernard::init(dir.path())?;
    assert!(upgraded.inspect_agent(&agent_id)?.is_some());
    let connection = raw(dir.path())?;
    assert_eq!(schema_version(&connection)?, 5);

    // A repeated init on the already-current schema stays idempotent.
    let again = Bernard::init(dir.path())?;
    assert!(again.inspect_agent(&agent_id)?.is_some());
    Ok(())
}

#[test]
fn uninitialized_workspace_is_rejected_then_recovered() -> Result<()> {
    let dir = tempfile::tempdir()?;
    // A schemaless SQLite file: present but never initialized.
    let connection = raw(dir.path())?;
    assert_eq!(schema_version(&connection)?, 0);
    drop(connection);

    let error = Bernard::open(dir.path())
        .err()
        .expect("open must reject an uninitialized workspace");
    assert!(error.to_string().contains("run agentspaces init"));

    Bernard::init(dir.path())?;
    assert!(
        Bernard::open(dir.path())?
            .inspect_agent("00000000")?
            .is_none()
    );
    Ok(())
}

#[test]
fn future_schema_version_is_rejected_without_mutation() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let agent_id = registered(dir.path())?;
    let connection = raw(dir.path())?;
    connection.execute_batch("PRAGMA user_version=6;")?;
    drop(connection);
    let before = state_bytes(dir.path())?;

    let error = Bernard::open(dir.path())
        .err()
        .expect("open must reject a future schema");
    assert!(
        error
            .to_string()
            .contains("unsupported workspace schema version 6")
    );
    let error = Bernard::init(dir.path())
        .err()
        .expect("init must reject a future schema");
    assert!(
        error
            .to_string()
            .contains("unsupported workspace schema version 6")
    );
    assert_eq!(
        before,
        state_bytes(dir.path())?,
        "failed attempts must not touch the file"
    );

    // Recovery: restoring the supported version makes the workspace usable again.
    let connection = raw(dir.path())?;
    connection.execute_batch("PRAGMA user_version=5;")?;
    drop(connection);
    let tracker = Bernard::open(dir.path())?;
    assert!(tracker.inspect_agent(&agent_id)?.is_some());
    Ok(())
}

#[test]
fn foreign_database_is_refused_without_mutation() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let connection = raw(dir.path())?;
    connection.execute_batch("CREATE TABLE tickets (id INTEGER PRIMARY KEY);")?;
    drop(connection);
    let before = state_bytes(dir.path())?;

    let error = Bernard::init(dir.path())
        .err()
        .expect("init must refuse a foreign database");
    assert!(error.to_string().contains("without an AgentSpaces schema"));
    assert_eq!(
        before,
        state_bytes(dir.path())?,
        "refusal must not touch the file"
    );
    Ok(())
}

#[test]
fn wal_journal_mode_is_rejected_and_recoverable() -> Result<()> {
    let dir = tempfile::tempdir()?;
    registered(dir.path())?;
    let connection = raw(dir.path())?;
    let mode: String = connection.query_row("PRAGMA journal_mode=WAL", [], |row| row.get(0))?;
    assert_eq!(mode, "wal");
    drop(connection);

    let error = Bernard::open(dir.path())
        .err()
        .expect("open must require DELETE journal mode");
    assert!(error.to_string().contains("DELETE journal mode"));

    let connection = raw(dir.path())?;
    let mode: String = connection.query_row("PRAGMA journal_mode=DELETE", [], |row| row.get(0))?;
    assert_eq!(mode, "delete");
    drop(connection);
    assert_eq!(Bernard::open(dir.path())?.overview()?.len(), 1);
    Ok(())
}

#[test]
fn corrupt_state_file_is_refused_without_mutation() -> Result<()> {
    let dir = tempfile::tempdir()?;
    fs::write(dir.path().join("state.sqlite3"), b"not a database at all")?;
    let before = state_bytes(dir.path())?;

    assert!(Bernard::open(dir.path()).is_err());
    assert!(Bernard::init(dir.path()).is_err());
    assert_eq!(
        before,
        state_bytes(dir.path())?,
        "failed attempts must not touch the file"
    );
    Ok(())
}
