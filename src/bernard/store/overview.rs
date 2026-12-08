use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, Row};

use crate::{AgentRow, store};

const PROJECTION: &str = "SELECT a.id, r.id, a.parent_agent_id, s.slug, t.slug,
    r.status, r.status_reason, r.last_activity_summary, r.last_activity_at,
    r.last_activity_source, r.activity_version, r.provider, r.surface, r.native_session_ref
    FROM agents a
    JOIN runs r ON r.id = a.current_run_id
    JOIN tasks t ON t.id = a.task_id
    JOIN spaces s ON s.id = t.space_id
    WHERE a.ready_at IS NOT NULL AND r.ready_at IS NOT NULL
      AND a.archived_at IS NULL AND t.archived_at IS NULL AND s.archived_at IS NULL";

pub(crate) fn overview(connection: &Connection) -> Result<Vec<AgentRow>> {
    let mut statement = store::sql(connection.prepare(&format!(
        "{PROJECTION} ORDER BY r.last_activity_at DESC, a.id LIMIT 500",
    )))?;
    store::sql(store::sql(statement.query_map([], agent_row))?.collect())
}

pub(crate) fn inspect_agent(connection: &Connection, id: &str) -> Result<Option<AgentRow>> {
    store::sql(
        connection
            .query_row(&format!("{PROJECTION} AND a.id = ?1"), [id], agent_row)
            .optional(),
    )
}

fn agent_row(row: &Row<'_>) -> rusqlite::Result<AgentRow> {
    Ok(AgentRow {
        agent_id: row.get(0)?,
        run_id: row.get(1)?,
        parent_agent_id: row.get(2)?,
        space_slug: row.get(3)?,
        task_slug: row.get(4)?,
        status: row.get(5)?,
        status_reason: row.get(6)?,
        activity: row.get(7)?,
        last_activity_at: row.get(8)?,
        activity_source: row.get(9)?,
        activity_version: row.get(10)?,
        provider: row.get(11)?,
        surface: row.get(12)?,
        native_session_ref: row.get(13)?,
    })
}
