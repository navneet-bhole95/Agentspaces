pub(crate) mod agents;
pub(crate) mod approvals;
pub(crate) mod browser;
mod migrations;
pub(crate) mod overview;

use std::{path::Path, time::Duration};

use anyhow::{Result, ensure};
use rusqlite::{Connection, ErrorCode, OpenFlags, Transaction, TransactionBehavior};

use crate::{BernardError, workspace::files};

pub(crate) fn initialize(root: &Path) -> Result<()> {
    let mut connection = open_connection(root, true)?;
    let transaction = write(&mut connection)?;
    let current_version = version(&transaction)?;
    match current_version {
        0 => {
            let has_objects: bool = sql(transaction.query_row(
                "SELECT EXISTS (SELECT 1 FROM sqlite_schema)",
                [],
                |row| row.get(0),
            ))?;
            ensure!(
                !has_objects && application_id(&transaction)? == 0,
                "state.sqlite3 already contains a database without an AgentSpaces schema"
            );
            transaction.execute_batch(migrations::REGISTRATION)?;
            transaction.pragma_update(None, "application_id", migrations::APPLICATION_ID)?;
        }
        1..=migrations::VERSION => verify_application(&transaction)?,
        version => anyhow::bail!("unsupported workspace schema version {version}"),
    }
    if current_version < 2 {
        transaction.execute_batch(migrations::APPROVALS)?;
    }
    if current_version < 3 {
        transaction.execute_batch(migrations::CAPTURE)?;
    }
    if current_version < 4 {
        transaction.execute_batch(migrations::REPOSITORIES)?;
    }
    if current_version < 5 {
        transaction.execute_batch(migrations::CHECKPOINTS)?;
    }
    transaction.pragma_update(None, "user_version", migrations::VERSION)?;
    commit(transaction)
}

pub(crate) fn connect(root: &Path) -> Result<Connection> {
    let connection = open_connection(root, false)?;
    let version = version(&connection)?;
    if version == 0 {
        anyhow::bail!("workspace is uninitialized; run agentspaces init for this workspace");
    }
    if version < migrations::VERSION {
        verify_application(&connection)?;
        anyhow::bail!(
            "workspace schema requires an upgrade; run agentspaces init for this workspace"
        );
    }
    ensure!(
        version == migrations::VERSION,
        "unsupported workspace schema version {version}"
    );
    verify_application(&connection)?;
    Ok(connection)
}

fn open_connection(root: &Path, create: bool) -> Result<Connection> {
    let path = root.join("state.sqlite3");
    files::ordinary_file(root, &path, create)?;
    // SQLite can access existing auxiliary files as part of opening the database.
    for name in [
        "state.sqlite3-journal",
        "state.sqlite3-wal",
        "state.sqlite3-shm",
    ] {
        files::ordinary_file(root, &root.join(name), true)?;
    }
    let mut flags = OpenFlags::SQLITE_OPEN_READ_WRITE;
    if create {
        flags |= OpenFlags::SQLITE_OPEN_CREATE;
    }
    let connection = sql(Connection::open_with_flags(path, flags))?;
    connection.busy_timeout(Duration::from_millis(250))?;
    connection.pragma_update(None, "foreign_keys", true)?;
    let journal_mode: String =
        sql(connection.pragma_query_value(None, "journal_mode", |row| row.get(0)))?;
    ensure!(
        journal_mode == "delete",
        "workspace requires SQLite DELETE journal mode"
    );
    Ok(connection)
}

fn version(connection: &Connection) -> Result<i64> {
    sql(connection.pragma_query_value(None, "user_version", |row| row.get(0)))
}

fn application_id(connection: &Connection) -> Result<i64> {
    sql(connection.pragma_query_value(None, "application_id", |row| row.get(0)))
}

fn verify_application(connection: &Connection) -> Result<()> {
    ensure!(
        application_id(connection)? == migrations::APPLICATION_ID,
        "state.sqlite3 is missing the AgentSpaces application identifier"
    );
    Ok(())
}

pub(crate) fn write(connection: &mut Connection) -> Result<Transaction<'_>> {
    sql(connection.transaction_with_behavior(TransactionBehavior::Immediate))
}

pub(crate) fn commit(transaction: Transaction<'_>) -> Result<()> {
    sql(transaction.commit())
}

pub(crate) fn sql<T>(result: rusqlite::Result<T>) -> Result<T> {
    match result {
        Err(error)
            if matches!(
                error.sqlite_error_code(),
                Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked)
            ) =>
        {
            Err(BernardError::Busy.into())
        }
        other => Ok(other?),
    }
}
