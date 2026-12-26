use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use crate::{Bernard, BernardError, Space, Task, model::now, store, workspace::files};

impl Bernard {
    pub fn create_space(&self, slug: &str, title: &str) -> Result<Space> {
        validate_slug(slug)?;
        validate_text(title, 200, "Space title")?;
        let mut connection = store::connect(self.root())?;
        let transaction = store::write(&mut connection)?;
        store::sql(transaction.execute(
            "INSERT INTO spaces (id, slug, title, created_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(slug) DO NOTHING",
            params![Uuid::new_v4().to_string(), slug, title, now()?],
        ))?;
        let (space, archived) = store::sql(transaction.query_row(
            "SELECT id, slug, title, archived_at IS NOT NULL FROM spaces WHERE slug = ?1",
            [slug],
            |row| {
                Ok((
                    Space {
                        id: row.get(0)?,
                        slug: row.get(1)?,
                        title: row.get(2)?,
                    },
                    row.get::<_, bool>(3)?,
                ))
            },
        ))?;
        if archived || space.title != title {
            return Err(BernardError::Conflict("Space slug is already claimed").into());
        }
        store::commit(transaction)?;
        let spaces = self.root().join("spaces");
        files::directory(self.root(), &spaces, false)?;
        let path = spaces.join(slug);
        files::directory(self.root(), &path, true)?;
        files::directory(self.root(), &path.join("tasks"), true)?;
        create_docs(self, &path)?;
        crate::workspace::space_entry(self.root(), &path, slug)?;
        let brief =
            include_str!("../../../templates/SPACE.md").replacen("<Project name>", title, 1);
        files::write_new(self.root(), &path.join("SPACE.md"), brief.as_bytes())?;
        store::sql(connection.execute(
            "UPDATE spaces SET ready_at = ?1 WHERE id = ?2 AND ready_at IS NULL",
            params![now()?, space.id],
        ))?;
        Ok(space)
    }

    pub fn create_task(
        &self,
        space: &str,
        slug: &str,
        title: &str,
        discovery: bool,
    ) -> Result<Task> {
        validate_slug(slug)?;
        validate_text(title, 200, "Task title")?;
        let mut connection = store::connect(self.root())?;
        let transaction = store::write(&mut connection)?;
        let space = resolve_space(&transaction, space)?;
        let kind = if discovery { "discovery" } else { "delivery" };
        store::sql(transaction.execute(
            "INSERT INTO tasks (id, space_id, slug, title, kind, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(space_id, slug) DO NOTHING",
            params![Uuid::new_v4().to_string(), space.id, slug, title, kind, now()?],
        ))?;
        let (task, archived) = store::sql(transaction.query_row(
            "SELECT id, space_id, slug, title, kind, archived_at IS NOT NULL FROM tasks WHERE space_id = ?1 AND slug = ?2",
            params![space.id, slug],
            |row| Ok((read_task(row)?, row.get::<_, bool>(5)?)),
        ))?;
        if archived || task.title != title || task.kind != kind {
            return Err(
                BernardError::Conflict("Task slug is already claimed in this Space").into(),
            );
        }
        store::commit(transaction)?;
        validate_slug(&space.slug)?;
        let spaces = self.root().join("spaces");
        files::directory(self.root(), &spaces, false)?;
        let space_path = spaces.join(&space.slug);
        files::directory(self.root(), &space_path, false)?;
        let tasks = space_path.join("tasks");
        files::directory(self.root(), &tasks, false)?;
        let path = tasks.join(slug);
        files::directory(self.root(), &path, true)?;
        files::directory(self.root(), &path.join("agents"), true)?;
        create_docs(self, &path)?;
        let mut brief =
            include_str!("../../../templates/task.md").replacen("<Task name>", title, 1);
        if discovery {
            brief = brief.replace(
                "<Repository name and purpose, or “None — discovery Task”>",
                "None",
            );
        }
        files::write_new(self.root(), &path.join("TASK.md"), brief.as_bytes())?;
        crate::workspace::task_entry(self.root(), &path, &space.slug, slug)?;
        store::sql(connection.execute(
            "UPDATE tasks SET ready_at = ?1 WHERE id = ?2 AND ready_at IS NULL",
            params![now()?, task.id],
        ))?;
        Ok(task)
    }
}

fn create_docs(bernard: &Bernard, parent: &std::path::Path) -> Result<()> {
    let docs = parent.join("docs");
    files::directory(bernard.root(), &docs, true)?;
    files::directory(bernard.root(), &docs.join("product"), true)?;
    files::directory(bernard.root(), &docs.join("engineering"), true)
}

pub(crate) fn resolve_space(connection: &Connection, reference: &str) -> Result<Space> {
    store::sql(connection.query_row(
        "SELECT id, slug, title FROM spaces WHERE ready_at IS NOT NULL AND archived_at IS NULL AND (id = ?1 OR slug = ?1)
         ORDER BY id = ?1 DESC LIMIT 1",
        [reference],
        |row| Ok(Space { id: row.get(0)?, slug: row.get(1)?, title: row.get(2)? }),
    ).optional())?.context("Space does not exist or is archived")
}

pub(crate) fn resolve_task(
    connection: &Connection,
    space: &Space,
    reference: &str,
) -> Result<Task> {
    store::sql(connection.query_row(
        "SELECT id, space_id, slug, title, kind FROM tasks
         WHERE space_id = ?1 AND ready_at IS NOT NULL AND archived_at IS NULL AND (id = ?2 OR slug = ?2)
         ORDER BY id = ?2 DESC LIMIT 1",
        params![space.id, reference],
        read_task,
    ).optional())?.context("Task does not exist in the selected Space or is archived")
}

fn read_task(row: &rusqlite::Row<'_>) -> rusqlite::Result<Task> {
    Ok(Task {
        id: row.get(0)?,
        space_id: row.get(1)?,
        slug: row.get(2)?,
        title: row.get(3)?,
        kind: row.get(4)?,
    })
}

pub(crate) fn validate_text(value: &str, max: usize, field: &str) -> Result<()> {
    ensure!(
        !value.trim().is_empty() && value.len() <= max && !value.chars().any(char::is_control),
        "{field} must contain 1 to {max} bytes of printable text"
    );
    Ok(())
}

pub(crate) fn validate_slug(slug: &str) -> Result<()> {
    let reserved = matches!(slug, "con" | "prn" | "aux" | "nul")
        || (slug.len() == 4
            && (slug.starts_with("com") || slug.starts_with("lpt"))
            && slug.as_bytes()[3].is_ascii_digit());
    ensure!(
        !slug.is_empty()
            && slug.len() <= 64
            && !reserved
            && slug.split('-').all(|part| !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())),
        "slug must use lowercase letters, digits and single hyphens, with no reserved filename"
    );
    Ok(())
}
