use std::path::PathBuf;

use anyhow::{Context, Result, ensure};
use rusqlite::params;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    AgentRow, Bernard, BernardError, RegisterAgent, Registration, Space, Task,
    model::now,
    store::{self, agents},
    workspace::files,
};

use super::projects::{resolve_space, resolve_task, validate_slug, validate_text};

// Bound the MCP response without ever presenting a partial policy as complete.
fn inline_pact(path: &std::path::Path) -> Result<Option<String>> {
    use std::io::Read;
    const MAX: usize = 16 * 1024;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take((MAX + 1) as u64)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX {
        return Ok(None);
    }
    let text = String::from_utf8(bytes).context("Workspace PACT.md must be UTF-8")?;
    ensure!(!text.trim().is_empty(), "Workspace PACT.md is empty");
    Ok(Some(text))
}

struct Scaffold<'a> {
    space: &'a Space,
    task: &'a Task,
    agent: &'a agents::Agent,
    run: &'a agents::Run,
    ancestors: Vec<String>,
    create: bool,
    parent_role: Option<String>,
    parent_status: Option<String>,
}

impl Bernard {
    pub fn matches_registration(&self, id: &str, key: &str) -> Result<bool> {
        let run = agents::run_for_key(&store::connect(self.root())?, &key_hash(key)?)?;
        let Some(run) = run.filter(|r| r.ready && r.agent_id == id) else {
            return Ok(false);
        };
        Ok(self.inspect_agent(id)?.is_some_and(|a| a.run_id == run.id))
    }

    /// Derive the visible checkout from the current Run, never from a caller-provided path.
    pub(crate) fn graph_agent(&self, run_id: &str, key: &str) -> Result<crate::AgentRow> {
        let conn = store::connect(self.root())?;
        let run = agents::run_for_key(&conn, &key_hash(key)?)?
            .filter(|run| run.ready && run.id == run_id)
            .context("Run credential does not authorize graph lookup")?;
        let agent = self
            .inspect_agent(&run.agent_id)?
            .filter(|a| a.run_id == run_id)
            .context("Graph lookup requires the current Run")?;
        Ok(agent)
    }

    pub fn workflow_for_run(&self, run_id: &str, key: &str) -> Result<serde_json::Value> {
        let row = self.graph_agent(run_id, key)?;
        let workflow = self.agent_workflow(&row.agent_id)?;
        ensure!(
            workflow["run_id"] == run_id,
            "Run changed while loading workflow"
        );
        Ok(workflow)
    }

    pub fn graph_for_run(
        &self,
        run: &str,
        key: &str,
        repo: &str,
        q: &crate::index::Query,
    ) -> Result<crate::index::Report> {
        let agent = self.graph_agent(run, key)?;
        ensure!(q.limit <= 60, "MCP limit is 60");
        self.query_graph(&agent.space_slug, &agent.task_slug, repo, q)
    }
    pub fn flow_for_run(
        &self,
        run: &str,
        key: &str,
        repo: &str,
        flow: &crate::index::Flow,
    ) -> Result<crate::index::Report> {
        let agent = self.graph_agent(run, key)?;
        ensure!(
            agent.status != "completed",
            "Cannot revise flows on a completed Run"
        );
        self.record_flow(&agent, repo, flow)
    }

    /// An owner launch may authorize one new Run. Never expose this operation over MCP.
    pub fn issue_takeover(&self, id: &str, client: &str) -> Result<String> {
        ensure!(
            matches!(client, "codex" | "claude" | "opencode"),
            "unsupported client"
        );
        let mut conn = store::connect(self.root())?;
        let tx = store::write(&mut conn)?;
        let row = store::overview::inspect_agent(&tx, id)?.context("Agent not found")?;
        let token = Uuid::new_v4().to_string();
        // Optional capability storage is additive, so pre-RC watchers can continue using v4.
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS takeover_grants(
            agent_id TEXT PRIMARY KEY, run_id TEXT NOT NULL, provider TEXT NOT NULL,
            digest TEXT UNIQUE NOT NULL, expires INTEGER NOT NULL, used_by TEXT)",
        )?;
        tx.execute("DELETE FROM takeover_grants WHERE expires<=?1", [now()?])?;
        tx.execute(
            "INSERT OR REPLACE INTO takeover_grants VALUES(?1,?2,?3,?4,?5,NULL)",
            params![
                row.agent_id,
                row.run_id,
                client,
                key_hash(&token)?,
                now()? + 600_000
            ],
        )?;
        store::commit(tx)?;
        Ok(token)
    }

    pub fn revoke_takeover(&self, token: &str) -> Result<()> {
        store::connect(self.root())?.execute(
            "DELETE FROM takeover_grants WHERE digest=?1",
            [key_hash(token)?],
        )?;
        Ok(())
    }

    pub fn register_agent(&self, input: RegisterAgent) -> Result<Registration> {
        self.register_with_grant(input, None)
    }

    pub fn register_with_grant(
        &self,
        input: RegisterAgent,
        grant: Option<&str>,
    ) -> Result<Registration> {
        self.register_client(input, grant, true)
    }

    pub fn register_client(
        &self,
        mut input: RegisterAgent,
        grant: Option<&str>,
        start_new: bool,
    ) -> Result<Registration> {
        validate_text(&input.activity, 512, "Registration activity")?;
        let role = input.role.as_deref();
        ensure!(
            role.is_none_or(|role| matches!(role, "planner" | "developer" | "reviewer")),
            "invalid Agent role"
        );
        for (field, value, max) in [
            ("provider", &input.provider, 64),
            ("surface", &input.surface, 64),
            ("native session reference", &input.native_session_ref, 512),
        ] {
            if let Some(value) = value {
                validate_text(value, max, field)?;
            }
        }
        ensure!(
            input.previous_run_key.is_none() || input.resume_agent_id.is_some(),
            "a previous Run credential requires an explicit resume"
        );
        let hash = key_hash(&input.registration_key)?;
        let mut connection = store::connect(self.root())?;
        let transaction = store::write(&mut connection)?;
        let space = resolve_space(&transaction, &input.space)?;
        let task = resolve_task(&transaction, &space, &input.task)?;
        if let Some(token) = grant {
            ensure!(
                input.parent_agent_id.is_none() && input.previous_run_key.is_none(),
                "Conflicting takeover request"
            );
            let provider = match input.provider.as_deref() {
                Some("claude-code") => "claude",
                Some(v) => v,
                None => anyhow::bail!("Takeover requires a provider"),
            };
            ensure!(
                input.native_session_ref.is_some(),
                "Takeover requires the new native session"
            );
            let id:String=transaction.query_row(
                "UPDATE takeover_grants SET used_by=?1 WHERE digest=?2 AND expires>?3 AND provider=?4
                 AND (used_by=?1 OR (used_by IS NULL AND run_id=(SELECT current_run_id FROM agents WHERE id=takeover_grants.agent_id)
                 AND NOT EXISTS (SELECT 1 FROM runs WHERE agent_id=takeover_grants.agent_id AND ready_at IS NULL))) RETURNING agent_id",
                 params![hash,key_hash(token)?,now()?,provider],|row|row.get(0)).context("Takeover expired, already used or wrong client")?;
            ensure!(
                input.resume_agent_id.as_ref().is_none_or(|v| v == &id),
                "Wrong takeover target"
            );
            input.resume_agent_id = Some(id);
        }
        let (agent, run) = if let Some(run) = agents::run_for_key(&transaction, &hash)? {
            let agent = agents::agent(&transaction, &run.agent_id)?;
            let parent_matches = match (&input.resume_agent_id, &input.parent_agent_id) {
                (Some(_), None) => true,
                (_, parent_id) => parent_id == &agent.parent_id,
            };
            let resume_matches = match &input.resume_agent_id {
                Some(id) => id == &agent.id && run.sequence > 1,
                None => run.sequence == 1,
            };
            let role_matches = role.is_none_or(|role| role == agent.role);
            if agent.task_id != task.id || !parent_matches || !resume_matches || !role_matches {
                return Err(BernardError::Conflict(
                    "registration key already belongs to a different registration intent",
                )
                .into());
            }
            if let Some(previous_key) = &input.previous_run_key {
                authorize_resume(&transaction, &agent, previous_key, Some(run.sequence))?;
            }
            (agent, run)
        } else {
            let agent = if let Some(id) = &input.resume_agent_id {
                let agent = agents::agent(&transaction, id)?;
                ensure!(
                    agent.ready && agent.task_id == task.id,
                    "resume requires a ready Agent in the selected Task"
                );
                ensure!(
                    input
                        .parent_agent_id
                        .as_ref()
                        .is_none_or(|id| Some(id) == agent.parent_id.as_ref()),
                    "resume cannot change an Agent’s parent"
                );
                ensure!(
                    role.is_none_or(|role| role == agent.role),
                    "resume cannot change an Agent’s role"
                );
                if grant.is_none() {
                    let key = input
                        .previous_run_key
                        .as_deref()
                        .context("resume requires a previous Run credential")?;
                    authorize_resume(&transaction, &agent, key, None)?;
                }
                agent
            } else {
                if input.parent_agent_id.is_none() && !start_new {
                    let mut stmt=transaction.prepare("SELECT substr(a.id,1,8),coalesce(r.provider,'unknown'),coalesce(r.status,'pending')
                        FROM agents a LEFT JOIN runs r ON r.id=a.current_run_id
                        WHERE a.task_id=?1 AND a.parent_agent_id IS NULL AND a.archived_at IS NULL
                        ORDER BY r.last_activity_at DESC,a.id LIMIT 8")?;
                    let options = stmt
                        .query_map([&task.id], |r| {
                            Ok(format!(
                                "{} {} {}",
                                r.get::<_, String>(0)?,
                                r.get::<_, String>(1)?,
                                r.get::<_, String>(2)?
                            ))
                        })?
                        .collect::<rusqlite::Result<Vec<_>>>()?;
                    if !options.is_empty() {
                        return Err(BernardError::ResumeChoice(options.join(", ")).into());
                    }
                }
                let role = role.unwrap_or(if task.kind == "discovery" {
                    "planner"
                } else {
                    "developer"
                });
                agents::create_agent(&transaction, &task.id, input.parent_agent_id.clone(), role)?
            };
            let run = agents::create_run(&transaction, &agent, &hash, &input)?;
            (agent, run)
        };
        let ancestors = agents::ancestor_ids(&transaction, &agent)?;
        let (parent_role, parent_status) = match &agent.parent_id {
            Some(id) => (
                Some(agents::agent(&transaction, id)?.role),
                agents::current_run_status(&transaction, id)?,
            ),
            None => (None, None),
        };
        store::commit(transaction)?;

        let create_files = !agent.ready;
        let mut registration = self
            .agent_files(Scaffold {
                space: &space,
                task: &task,
                agent: &agent,
                run: &run,
                ancestors,
                create: create_files,
                parent_role,
                parent_status,
            })
            .map_err(|error| {
                if create_files {
                    BernardError::Provisioning(error)
                } else {
                    BernardError::WorkspaceIntegrity(error)
                }
            })?;
        if !run.ready {
            let transaction = store::write(&mut connection)?;
            registration.activity_version = agents::publish_ready(&transaction, &run)?;
            store::commit(transaction)?;
        }
        self.start_baseline(&registration)?;
        self.route_orders(&mut registration)?;
        Ok(registration)
    }

    fn agent_files(&self, scaffold: Scaffold<'_>) -> Result<Registration> {
        let Scaffold {
            space,
            task,
            agent,
            run,
            ancestors,
            create,
            parent_role,
            parent_status,
        } = scaffold;
        validate_slug(&space.slug)?;
        validate_slug(&task.slug)?;
        let spaces = self.root().join("spaces");
        let space_path = spaces.join(&space.slug);
        let tasks = space_path.join("tasks");
        let task_path = tasks.join(&task.slug);
        let mut agents = task_path.join("agents");
        let instructions = self.root().join("instructions");
        for directory in [
            &spaces,
            &space_path,
            &tasks,
            &task_path,
            &agents,
            &instructions,
        ] {
            files::directory(self.root(), directory, false)?;
        }
        let space_brief_path = space_path.join("SPACE.md");
        let task_brief_path = task_path.join("TASK.md");
        for path in [&space_brief_path, &task_brief_path] {
            files::ordinary_file(self.root(), path, false)?;
        }
        let pact_path = instructions.join("PACT.md");
        let role_file = match agent.role.as_str() {
            "planner" => "PLANNER.md",
            "developer" => "DEVELOPER.md",
            "reviewer" => "REVIEWER.md",
            _ => anyhow::bail!("unknown Agent role"),
        };
        let role_path = instructions.join(role_file);
        let workflow_path = instructions.join("WORKFLOW.md");
        // Older workspaces can open without init. Add only the missing procedure.
        let qa_path = instructions.join("QA.md");
        files::write_new(
            self.root(),
            &qa_path,
            include_bytes!("../../../instructions/QA.md"),
        )?;
        files::write_new(
            self.root(),
            &instructions.join("ORDER-LIFECYCLE.md"),
            include_bytes!("../../../instructions/ORDER-LIFECYCLE.md"),
        )?;
        let docs_path = instructions.join("DOCS.md");
        let engineering_path = instructions.join("ENGINEERING.md");
        for path in [
            &pact_path,
            &role_path,
            &workflow_path,
            &docs_path,
            &engineering_path,
        ] {
            files::ordinary_file(self.root(), path, false)?;
        }
        let pact_text = inline_pact(&pact_path)?;
        let repositories = self.task_repositories(&space.id, &task.id)?;
        // Never direct a client to read a draft. task repos exposes authoring destinations.
        let order_candidate = space_path.join("ORDER.md");
        let order_path = if repositories.is_empty()
            && super::repositories::approved_revision(self.root(), &order_candidate)?.is_some()
        {
            Some(order_candidate)
        } else {
            None
        };
        for ancestor in ancestors {
            let path = agents.join(agent_component(&ancestor)?);
            files::directory(self.root(), &path, false)?;
            agents = path.join("subagents");
            files::directory(self.root(), &agents, create)?;
        }
        let agent_path = agents.join(agent_component(&agent.id)?);
        files::directory(self.root(), &agent_path, create)?;
        let assignment_path = agent_path.join("ASSIGNMENT.md");
        let todo_path = agent_path.join("TODO.md");
        let memory_path = agent_path.join("MEMORY.md");
        for (path, template) in [
            (
                &assignment_path,
                include_str!("../../../templates/assignment.md"),
            ),
            (&todo_path, include_str!("../../../templates/todo.md")),
            (&memory_path, include_str!("../../../templates/memory.md")),
        ] {
            if create {
                files::write_new(self.root(), path, template.as_bytes())?;
            } else {
                files::ordinary_file(self.root(), path, false)?;
            }
        }
        let document_issues = super::documents::issues(self.root(), &agent_path)?;
        Ok(Registration {
            document_issues,
            order_actions: Vec::new(),
            repositories,
            agent_id: agent.id.clone(),
            run_id: run.id.clone(),
            activity_version: run.activity_version,
            parent_agent_id: agent.parent_id.clone(),
            space_id: space.id.clone(),
            space_slug: space.slug.clone(),
            space_title: space.title.clone(),
            task_id: task.id.clone(),
            task_slug: task.slug.clone(),
            task_title: task.title.clone(),
            task_kind: task.kind.clone(),
            role: agent.role.clone(),
            parent_role,
            parent_status,
            space_path,
            task_path,
            space_brief_path,
            task_brief_path,
            agent_path,
            assignment_path,
            todo_path,
            memory_path,
            pact_path,
            pact_text,
            engineering_path,
            role_path,
            workflow_path,
            qa_path,
            docs_path,
            templates_path: crate::workspace::document_templates(self.root())?,
            order_path,
        })
    }
}

impl Bernard {
    /// Archive an Agent so it leaves the overview while its notes and
    /// captured transcript remain on disk. Refuses while its Run reports
    /// working unless forced. Owner CLI command; history is not deleted.
    pub fn archive_agent(&self, id: &str, force: bool) -> Result<AgentRow> {
        let mut connection = store::connect(self.root())?;
        let transaction = store::write(&mut connection)?;
        let row = store::overview::inspect_agent(&transaction, id)?
            .with_context(|| format!("No Agent matches {id}"))?;
        ensure!(
            force || !matches!(row.status.as_str(), "registered" | "working" | "blocked"),
            "{} is {} and may still be active; pass --force to archive it anyway",
            row.agent_id,
            row.status
        );
        let children: bool = transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM agents WHERE parent_agent_id=?1 AND archived_at IS NULL)",
            [&row.agent_id],
            |r| r.get(0),
        )?;
        ensure!(!children, "Archive child agents first");
        store::sql(transaction.execute(
            "UPDATE agents SET archived_at=?2 WHERE id=?1",
            params![row.agent_id, now()?],
        ))?;
        store::commit(transaction)?;
        Ok(row)
    }
}

pub(super) fn agent_component(id: &str) -> Result<PathBuf> {
    let uuid = Uuid::parse_str(id).context("invalid stored Agent ID")?;
    ensure!(uuid.to_string() == id, "invalid stored Agent ID format");
    Ok(PathBuf::from(id))
}

pub(super) fn key_hash(key: &str) -> Result<String> {
    ensure!(
        (16..=512).contains(&key.len())
            && !key.chars().any(|ch| ch.is_control() || ch.is_whitespace()),
        "registration key must be a high-entropy secret of 16 to 512 bytes without whitespace"
    );
    let mut digest = Sha256::new();
    digest.update(b"AgentSpaces Bernard registration key v1\0");
    digest.update(key.as_bytes());
    Ok(format!("{:x}", digest.finalize()))
}

fn authorize_resume(
    connection: &rusqlite::Connection,
    agent: &agents::Agent,
    key: &str,
    before_sequence: Option<i64>,
) -> Result<()> {
    let previous = agents::run_for_key(connection, &key_hash(key)?)?;
    if before_sequence.is_none() {
        let current:bool=connection.query_row("SELECT EXISTS(SELECT 1 FROM agents a JOIN runs r ON r.id=a.current_run_id WHERE a.id=?1 AND r.retry_key_hash=?2 AND NOT EXISTS(SELECT 1 FROM runs WHERE agent_id=a.id AND sequence>r.sequence))",params![agent.id,key_hash(key)?],|r|r.get(0))?;
        ensure!(current, "Only the current Run can authorize a new Run");
    }
    ensure!(
        previous.is_some_and(|run| run.ready
            && run.agent_id == agent.id
            && before_sequence.is_none_or(|sequence| run.sequence < sequence)),
        "previous Run credential does not authorize this resume"
    );
    Ok(())
}
