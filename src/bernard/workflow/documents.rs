//! Completion checks examine structure only. Never echo note contents into RPC errors.
use super::{projects::validate_slug, registration::agent_component};
use crate::{AgentRow, Bernard, BernardError, store, workspace::files};
use anyhow::{Context, Result};
use std::{io::Read, path::Path};

impl Bernard {
    pub fn check_documents(&self, id: &str) -> Result<()> {
        let conn = store::connect(self.root())?;
        let row = store::overview::inspect_agent(&conn, id)?.context("Agent not found")?;
        self.require_documents(&conn, &row)
    }

    pub fn agent_workflow(&self, id: &str) -> Result<serde_json::Value> {
        let conn = store::connect(self.root())?;
        let row = store::overview::inspect_agent(&conn, id)?.context("Agent not found")?;
        let dir = self.note_dir(&conn, &row)?;
        let mut issues = issues(self.root(), &dir)?;
        let state = self.work_state(&conn, &row, &dir)?;
        issues.extend(state.issues.clone());
        let mut actions =
            self.current_actions(&row.space_slug, &row.task_slug, &row.agent_id, &state.paths)?;
        if state.lightweight {
            for action in &mut actions {
                if action["order_ready"] == false {
                    action["next_step"] = serde_json::json!(
                        "Apply matching approved rules. Missing coverage alone does not block Quick or Bounded work. Resolve conflicts and pending decisions before dependent edits."
                    );
                }
            }
        }
        let pending = store::approvals::pending_for_run(&conn, &row.run_id)?;
        Ok(serde_json::json!({
            "agent_id":row.agent_id, "run_id":row.run_id,
            "activity_version":row.activity_version,
            "pending_approvals":pending,
            "document_issues":issues,"declared_paths":state.paths,
            "changed_paths":state.changed,"order_actions":actions
        }))
    }

    pub(super) fn require_documents(
        &self,
        conn: &rusqlite::Connection,
        row: &AgentRow,
    ) -> Result<()> {
        let dir = self.note_dir(conn, row)?;
        let mut problems = issues(self.root(), &dir)?;
        let state = self.work_state(conn, row, &dir)?;
        problems.extend(state.issues.clone());
        if !problems.is_empty() {
            return Err(BernardError::IncompleteDocuments(problems.join(" | ")).into());
        }
        self.check_assigned_orders(row, &state.paths, &state.changed, state.lightweight)
    }

    pub(super) fn note_dir(
        &self,
        conn: &rusqlite::Connection,
        row: &AgentRow,
    ) -> Result<std::path::PathBuf> {
        validate_slug(&row.space_slug)?;
        validate_slug(&row.task_slug)?;
        let agent = store::agents::agent(conn, &row.agent_id)?;
        let mut dir = self
            .root()
            .join("spaces")
            .join(&row.space_slug)
            .join("tasks")
            .join(&row.task_slug)
            .join("agents");
        for parent in store::agents::ancestor_ids(conn, &agent)? {
            dir = dir.join(agent_component(&parent)?).join("subagents");
        }
        Ok(dir.join(agent_component(&row.agent_id)?))
    }
}

pub(super) fn issues(root: &Path, dir: &Path) -> Result<Vec<String>> {
    let mut errors = Vec::new();
    for (name, kind) in [
        ("ASSIGNMENT.md", "assignment"),
        ("TODO.md", "todo"),
        ("MEMORY.md", "memory"),
    ] {
        let path = dir.join(name);
        files::ordinary_file(root, &path, false)?;
        let mut bytes = Vec::new();
        std::fs::File::open(path)?
            .take(65537)
            .read_to_end(&mut bytes)?;
        if bytes.len() > 65536 {
            errors.push(format!("{name} exceeds 64 KiB"));
            continue;
        }
        let Ok(text) = std::str::from_utf8(&bytes) else {
            errors.push(format!("{name} must be UTF-8"));
            continue;
        };
        errors.extend(
            crate::documents::agent_issues(kind, text, true)
                .into_iter()
                .map(|issue| format!("{name} {issue}")),
        );
    }
    Ok(errors)
}
