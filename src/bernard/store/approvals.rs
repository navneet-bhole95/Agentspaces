use anyhow::{Context, Result};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use uuid::Uuid;

use crate::{Approval, ApprovalDecision, RequestApproval, model::now, store};

const OWNER: &str = "local_owner";
const PAGE_SIZE: usize = 200;

pub(crate) fn pending_count(connection: &Connection) -> Result<usize> {
    store::sql(connection.query_row(
        "SELECT count(*) FROM approvals WHERE owner_key = ?1 AND resolved_at IS NULL",
        [OWNER],
        |row| row.get(0),
    ))
}
const PROJECTION: &str = "SELECT a.id, a.task_id, s.slug, t.slug, r.agent_id, a.requester_run_id,
    a.scope, a.rationale, CASE a.decision WHEN 'approve' THEN 'approved'
        WHEN 'reject' THEN 'rejected' ELSE 'pending' END,
    a.created_at, a.resolved_at, a.decision_reason, r.activity_version
    FROM approvals a
    JOIN runs r ON r.id = a.requester_run_id
    JOIN tasks t ON t.id = a.task_id
    JOIN spaces s ON s.id = t.space_id";

/// Keep workflow feedback bounded and limited to this Run, never the owner inbox.
pub(crate) fn pending_for_run(
    connection: &Connection,
    run_id: &str,
) -> Result<Vec<serde_json::Value>> {
    let mut stmt = connection.prepare(
        "SELECT id, substr(scope,1,160) FROM approvals
         WHERE requester_run_id = ?1 AND resolved_at IS NULL
         ORDER BY created_at, id LIMIT 5",
    )?;
    let rows = stmt.query_map([run_id], |row| {
        Ok(serde_json::json!({"id":row.get::<_,String>(0)?, "scope_preview":row.get::<_,String>(1)?}))
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

pub(crate) fn request_for_key(
    connection: &Connection,
    run_id: &str,
    request_key: &str,
) -> Result<Option<Approval>> {
    store::sql(
        connection
            .query_row(
                &format!("{PROJECTION} WHERE a.requester_run_id = ?1 AND a.request_key = ?2"),
                params![run_id, request_key],
                read_row,
            )
            .optional(),
    )
}

pub(crate) fn find(
    connection: &Connection,
    id: &str,
    run_id: Option<&str>,
) -> Result<Option<Approval>> {
    store::sql(
        connection
            .query_row(
                &format!(
                    "{PROJECTION} WHERE a.id = ?1 AND (?2 IS NULL OR a.requester_run_id = ?2)"
                ),
                params![id, run_id],
                read_row,
            )
            .optional(),
    )
}

pub(crate) fn create(transaction: &Transaction<'_>, input: &RequestApproval) -> Result<Approval> {
    let id = Uuid::new_v4().to_string();
    let created_at = now()?;
    let inserted = store::sql(transaction.execute(
        "INSERT INTO approvals (id, task_id, requester_run_id, request_key, owner_key, scope, rationale, created_at)
         SELECT ?1, g.task_id, r.id, ?3, ?4, ?5, ?6, ?7
         FROM runs r
         JOIN agents g ON g.id = r.agent_id
         JOIN tasks t ON t.id = g.task_id
         JOIN spaces s ON s.id = t.space_id
         WHERE r.id = ?2 AND r.ready_at IS NOT NULL AND g.ready_at IS NOT NULL
            AND g.archived_at IS NULL AND t.archived_at IS NULL AND s.archived_at IS NULL",
        params![id, input.run_id, input.request_key, OWNER, input.scope, input.rationale, created_at],
    ))?;
    anyhow::ensure!(
        inserted == 1,
        "approval requires a ready Run in an active Task"
    );
    store::sql(transaction.execute(
        "UPDATE runs SET last_activity_at = ?1, last_activity_source = 'caller_reported',
         last_activity_summary = 'Requested approval', activity_version = activity_version + 1
         WHERE id = ?2",
        params![created_at, input.run_id],
    ))?;
    find(transaction, &id, Some(&input.run_id))?.context("new approval could not be read")
}

pub(crate) fn list(connection: &Connection) -> Result<Vec<Approval>> {
    let mut statement = store::sql(connection.prepare(&format!(
        "WITH pending AS (
            SELECT id, 0 AS bucket FROM approvals
            WHERE owner_key = ?1 AND resolved_at IS NULL ORDER BY created_at, id LIMIT ?2
         ), resolved AS (
            SELECT id, 1 AS bucket FROM approvals
            WHERE owner_key = ?1 AND resolved_at IS NOT NULL ORDER BY resolved_at DESC, id LIMIT ?2
         ), page AS (
            SELECT id, bucket FROM pending UNION ALL SELECT id, bucket FROM resolved
         )
         {PROJECTION}
         JOIN page ON page.id = a.id
         ORDER BY page.bucket,
            CASE WHEN page.bucket = 0 THEN a.created_at END,
            CASE WHEN page.bucket = 1 THEN a.resolved_at END DESC,
            a.id LIMIT ?2",
    )))?;
    store::sql(store::sql(statement.query_map(params![OWNER, PAGE_SIZE], read_row))?.collect())
}

pub(crate) fn decide(
    transaction: &Transaction<'_>,
    id: &str,
    decision: ApprovalDecision,
    reason: Option<&str>,
) -> Result<Approval> {
    let affected = store::sql(transaction.execute(
        "UPDATE approvals SET resolved_at = ?1, resolved_by = ?2, decision = ?3, decision_reason = ?4
         WHERE id = ?5 AND owner_key = ?2 AND resolved_at IS NULL",
        params![now()?, OWNER, decision.stored_value(), reason, id],
    ))?;
    let approval = find(transaction, id, None)?.context("approval does not exist")?;
    if affected == 0
        && (approval.status != decision.status() || approval.decision_reason.as_deref() != reason)
    {
        return Err(
            crate::BernardError::Conflict("approval already has a different decision").into(),
        );
    }
    Ok(approval)
}

fn read_row(row: &Row<'_>) -> rusqlite::Result<Approval> {
    Ok(Approval {
        id: row.get(0)?,
        task_id: row.get(1)?,
        space_slug: row.get(2)?,
        task_slug: row.get(3)?,
        requester_agent_id: row.get(4)?,
        requester_run_id: row.get(5)?,
        scope: row.get(6)?,
        rationale: row.get(7)?,
        status: row.get(8)?,
        created_at: row.get(9)?,
        decided_at: row.get(10)?,
        decision_reason: row.get(11)?,
        activity_version: row.get(12)?,
    })
}
