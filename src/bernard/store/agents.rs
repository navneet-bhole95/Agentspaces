use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use crate::{RegisterAgent, model::now, store};

pub(crate) struct Agent {
    pub id: String,
    pub task_id: String,
    pub parent_id: Option<String>,
    pub role: String,
    pub ready: bool,
}

pub(crate) struct Run {
    pub id: String,
    pub agent_id: String,
    pub sequence: i64,
    pub ready: bool,
    pub activity_version: i64,
}

pub(crate) fn agent(connection: &Connection, id: &str) -> Result<Agent> {
    store::sql(
        connection
            .query_row(
                "SELECT id, task_id, parent_agent_id, role, ready_at IS NOT NULL
         FROM agents WHERE id = ?1 AND archived_at IS NULL",
                [id],
                |row| {
                    Ok(Agent {
                        id: row.get(0)?,
                        task_id: row.get(1)?,
                        parent_id: row.get(2)?,
                        role: row.get(3)?,
                        ready: row.get(4)?,
                    })
                },
            )
            .optional(),
    )?
    .context("Agent does not exist or is archived")
}

pub(crate) fn current_run_status(
    connection: &Connection,
    agent_id: &str,
) -> Result<Option<String>> {
    store::sql(
        connection
            .query_row(
                "SELECT r.status FROM agents a JOIN runs r ON r.id = a.current_run_id
         WHERE a.id = ?1",
                [agent_id],
                |row| row.get(0),
            )
            .optional(),
    )
}

pub(crate) fn run_for_key(connection: &Connection, hash: &str) -> Result<Option<Run>> {
    store::sql(connection.query_row(
        "SELECT id, agent_id, sequence, ready_at IS NOT NULL, activity_version FROM runs WHERE retry_key_hash = ?1",
        [hash],
        |row| Ok(Run { id: row.get(0)?, agent_id: row.get(1)?, sequence: row.get(2)?, ready: row.get(3)?, activity_version: row.get(4)? }),
    ).optional())
}

pub(crate) fn create_agent(
    transaction: &Transaction<'_>,
    task_id: &str,
    parent_id: Option<String>,
    role: &str,
) -> Result<Agent> {
    let agent = Agent {
        id: Uuid::new_v4().to_string(),
        task_id: task_id.to_owned(),
        parent_id,
        role: role.to_owned(),
        ready: false,
    };
    store::sql(transaction.execute(
        "INSERT INTO agents (id, task_id, parent_agent_id, role, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![agent.id, agent.task_id, agent.parent_id, agent.role, now()?],
    ))?;
    Ok(agent)
}

pub(crate) fn create_run(
    transaction: &Transaction<'_>,
    agent: &Agent,
    hash: &str,
    input: &RegisterAgent,
) -> Result<Run> {
    let sequence = store::sql(transaction.query_row(
        "SELECT coalesce(max(sequence), 0) + 1 FROM runs WHERE agent_id = ?1",
        [&agent.id],
        |row| row.get(0),
    ))?;
    let run = Run {
        id: Uuid::new_v4().to_string(),
        agent_id: agent.id.clone(),
        sequence,
        ready: false,
        activity_version: 0,
    };
    store::sql(transaction.execute(
        "INSERT INTO runs (id, agent_id, sequence, retry_key_hash, provider, surface, native_session_ref,
             parent_link_source, initial_activity, started_at, status)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 'registered')",
        params![run.id, run.agent_id, run.sequence, hash, input.provider, input.surface, input.native_session_ref,
            agent.parent_id.as_ref().map(|_| "caller_reported"), input.activity, now()?],
    ))?;
    Ok(run)
}

pub(crate) fn ancestor_ids(connection: &Connection, agent: &Agent) -> Result<Vec<String>> {
    let mut ancestors = Vec::new();
    let mut link = agent.parent_id.clone();
    while let Some(id) = link {
        ensure!(
            ancestors.len() < 32,
            "Agent hierarchy exceeds supported depth"
        );
        let parent = self::agent(connection, &id)?;
        ensure!(
            parent.ready && parent.task_id == agent.task_id,
            "parent Agent must be ready in the same Task"
        );
        ancestors.push(id);
        link = parent.parent_id;
    }
    ancestors.reverse();
    Ok(ancestors)
}

pub(crate) fn publish_ready(transaction: &Transaction<'_>, run: &Run) -> Result<i64> {
    let published_at = now()?;
    store::sql(transaction.execute(
        "UPDATE runs SET ready_at = ?1, last_activity_at = ?1,
         last_activity_source = 'registration', last_activity_summary = initial_activity
         WHERE id = ?2 AND ready_at IS NULL",
        params![published_at, run.id],
    ))?;
    store::sql(transaction.execute(
        "UPDATE agents SET ready_at = coalesce(ready_at, ?1), current_run_id = ?2
         WHERE id = ?3 AND (current_run_id IS NULL OR
            (SELECT sequence FROM runs WHERE id = agents.current_run_id) < ?4)",
        params![published_at, run.id, run.agent_id, run.sequence],
    ))?;
    store::sql(transaction.query_row(
        "SELECT activity_version FROM runs WHERE id = ?1",
        [&run.id],
        |row| row.get(0),
    ))
}
