//! Windowed reads for the interactive workspace tree. No per-agent document or
//! transcript body is read. A refresh uses one snapshot for all its open rows.
use super::overview::{ALL_AGENTS, agent_row};
use crate::{AgentRow, Bernard, store};
use anyhow::{Result, ensure};
use rusqlite::Connection;

pub struct Browser<'a>(&'a Connection);
pub struct Group {
    pub id: String,
    pub space: String,
    pub task: Option<String>,
    pub title: String,
    pub recent: i64,
    pub children: usize,
}
pub struct Page<T> {
    pub rows: Vec<T>,
    pub more: bool,
}
impl<T> Page<T> {
    fn new(mut rows: Vec<T>, size: usize) -> Self {
        let more = rows.len() > size;
        rows.truncate(size);
        Self { rows, more }
    }
}
impl Bernard {
    pub fn browse<T>(&self, f: impl FnOnce(&Browser<'_>) -> Result<T>) -> Result<T> {
        let mut db = store::connect(self.root())?;
        let tx = db.transaction()?;
        let result = f(&Browser(&tx))?;
        tx.commit()?;
        Ok(result)
    }
    /// Read-only including archived agents. Never use this to authorize a Run.
    pub fn historical_agent(&self, id: &str) -> Result<AgentRow> {
        let db = store::connect(self.root())?;
        Ok(db.query_row(&format!("{ALL_AGENTS} AND a.id=?1"), [id], agent_row)?)
    }
}

const GROUPS:&str = "WITH activity AS (
    SELECT t.id, t.slug AS task, t.title, s.slug AS space, t.space_id, count(r.id) AS agents,
      max(t.created_at,
          coalesce((SELECT max(attached_at) FROM task_repositories WHERE task_id=t.id),0),
          coalesce(max(r.last_activity_at),0),
          coalesce(max(cast((julianday(m.timestamp)-2440587.5)*86400000 as integer)),0)) AS recent
    FROM tasks t JOIN spaces s ON s.id=t.space_id
    LEFT JOIN agents a ON a.task_id=t.id AND a.ready_at IS NOT NULL AND a.archived_at IS NULL
    LEFT JOIN runs r ON r.id=a.current_run_id AND r.ready_at IS NOT NULL
    LEFT JOIN transcript_messages m ON m.sequence=(SELECT max(sequence) FROM transcript_messages WHERE run_id=r.id AND role='assistant')
    WHERE t.ready_at IS NOT NULL AND t.archived_at IS NULL AND s.ready_at IS NOT NULL AND s.archived_at IS NULL";

impl Browser<'_> {
    pub fn spaces(&self, offset: usize, size: usize) -> Result<Page<Group>> {
        self.groups(None, true, offset, size)
    }
    pub fn tasks(&self, space: Option<&str>, offset: usize, size: usize) -> Result<Page<Group>> {
        self.groups(space, false, offset, size)
    }
    fn groups(
        &self,
        space: Option<&str>,
        root: bool,
        offset: usize,
        size: usize,
    ) -> Result<Page<Group>> {
        ensure!((1..=100).contains(&size), "Invalid page size");
        let filter = if space.is_some() {
            " AND t.space_id=?3"
        } else {
            ""
        };
        let projection = if root {
            "SELECT s.id,s.slug,NULL,s.title,max(s.created_at,coalesce(max(c.recent),0)),count(c.id)
             FROM spaces s LEFT JOIN activity c ON c.space_id=s.id
             WHERE s.ready_at IS NOT NULL AND s.archived_at IS NULL GROUP BY s.id"
        } else {
            "SELECT id,space,task,title,recent,agents FROM activity"
        };
        let mut q = self.0.prepare_cached(&format!(
            "{GROUPS}{filter} GROUP BY t.id) {projection} ORDER BY 5 DESC,2,3 LIMIT ?1 OFFSET ?2"
        ))?;
        let limit = size + 1;
        let mut args: Vec<&dyn rusqlite::ToSql> = vec![&limit, &offset];
        if space.is_some() {
            args.push(&space)
        }
        let rows = q
            .query_map(args.as_slice(), |r| {
                Ok(Group {
                    id: r.get(0)?,
                    space: r.get(1)?,
                    task: r.get(2)?,
                    title: r.get(3)?,
                    recent: r.get(4)?,
                    children: r.get(5)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(Page::new(rows, size))
    }
    /// A task branch lists visible agents. Global history includes archived identities.
    pub fn agents(&self, task: Option<&str>, offset: usize, size: usize) -> Result<Page<AgentRow>> {
        ensure!((1..=100).contains(&size), "Invalid page size");
        let filter = if task.is_some() {
            " AND a.task_id=?3 AND a.archived_at IS NULL"
        } else {
            ""
        };
        let mut q = self.0.prepare_cached(&format!(
            "{ALL_AGENTS}{filter} ORDER BY recent_at DESC,a.id LIMIT ?1 OFFSET ?2"
        ))?;
        let limit = size + 1;
        let mut args: Vec<&dyn rusqlite::ToSql> = vec![&limit, &offset];
        if task.is_some() {
            args.push(&task)
        }
        let rows = q
            .query_map(args.as_slice(), agent_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(Page::new(rows, size))
    }
}
