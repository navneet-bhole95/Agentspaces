use anyhow::{Result, ensure};
use rusqlite::{Connection, OptionalExtension, Row};

use crate::{AgentRow, store};

pub(super) const ALL_AGENTS: &str = "SELECT a.id, r.id, a.parent_agent_id, s.slug, t.slug,
    CASE WHEN a.archived_at IS NOT NULL THEN 'archived' WHEN r.status='registered' AND m.sequence IS NOT NULL THEN 'working' ELSE r.status END,
    r.status_reason, r.last_activity_summary, max(r.last_activity_at,
        coalesce(cast((julianday(m.timestamp)-2440587.5)*86400000 as integer),0)) AS recent_at,
    CASE WHEN a.archived_at IS NOT NULL THEN 'archived' WHEN r.status='registered' AND m.sequence IS NOT NULL THEN 'transcript' ELSE r.last_activity_source END, r.activity_version, r.provider, r.surface, r.native_session_ref
    FROM agents a
    JOIN runs r ON r.id = a.current_run_id
    LEFT JOIN transcript_messages m ON m.sequence=(SELECT max(sequence) FROM transcript_messages WHERE run_id=r.id AND role='assistant')
    JOIN tasks t ON t.id = a.task_id
    JOIN spaces s ON s.id = t.space_id
    WHERE a.ready_at IS NOT NULL AND r.ready_at IS NOT NULL
      AND t.archived_at IS NULL AND s.archived_at IS NULL";

pub(crate) fn overview(connection: &Connection) -> Result<Vec<AgentRow>> {
    let mut statement = store::sql(connection.prepare(&format!(
        "{ALL_AGENTS} AND a.archived_at IS NULL ORDER BY s.slug, t.slug, r.last_activity_at DESC, a.id LIMIT 500",
    )))?;
    store::sql(store::sql(statement.query_map([], agent_row))?.collect())
}

pub(crate) fn inspect_agent(connection: &Connection, id: &str) -> Result<Option<AgentRow>> {
    if id.len() < 36 {
        ensure!(
            id.len() >= 8 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-'),
            "Use at least eight characters of the Agent ID"
        );
        let mut statement = store::sql(connection.prepare(&format!(
            "{ALL_AGENTS} AND a.archived_at IS NULL AND substr(a.id, 1, length(?1)) = ?1 ORDER BY a.id LIMIT 2"
        )))?;
        let mut rows = store::sql(
            store::sql(statement.query_map([id], agent_row))?.collect::<rusqlite::Result<Vec<_>>>(),
        )?;
        ensure!(
            rows.len() < 2,
            "Agent ID prefix is ambiguous; use more characters"
        );
        return Ok(rows.pop());
    }
    store::sql(
        connection
            .query_row(
                &format!("{ALL_AGENTS} AND a.archived_at IS NULL AND a.id = ?1"),
                [id],
                agent_row,
            )
            .optional(),
    )
}

pub(super) fn agent_row(row: &Row<'_>) -> rusqlite::Result<AgentRow> {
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
