use std::path::PathBuf;

use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    Bernard, BernardError, RegisterAgent, Registration, Space, Task,
    store::{self, agents},
    workspace::files,
};

use super::projects::{resolve_space, resolve_task, validate_slug, validate_text};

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
    pub fn register_agent(&self, input: RegisterAgent) -> Result<Registration> {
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
                let key = input
                    .previous_run_key
                    .as_deref()
                    .context("resume requires a previous Run credential")?;
                authorize_resume(&transaction, &agent, key, None)?;
                agent
            } else {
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
        let pact_path = instructions.join("PACT.md");
        let role_file = match agent.role.as_str() {
            "planner" => "PLANNER.md",
            "developer" => "DEVELOPER.md",
            "reviewer" => "REVIEWER.md",
            _ => anyhow::bail!("unknown Agent role"),
        };
        let role_path = instructions.join(role_file);
        let workflow_path = instructions.join("WORKFLOW.md");
        let docs_path = instructions.join("DOCS.md");
        for path in [&pact_path, &role_path, &workflow_path, &docs_path] {
            files::ordinary_file(self.root(), path, false)?;
        }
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
        for path in [&assignment_path, &todo_path, &memory_path] {
            if create {
                files::create_empty(self.root(), path)?;
            } else {
                files::ordinary_file(self.root(), path, false)?;
            }
        }
        Ok(Registration {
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
            agent_path,
            assignment_path,
            todo_path,
            memory_path,
            pact_path,
            role_path,
            workflow_path,
            docs_path,
        })
    }
}

fn agent_component(id: &str) -> Result<PathBuf> {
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
    ensure!(
        previous.is_some_and(|run| run.ready
            && run.agent_id == agent.id
            && before_sequence.is_none_or(|sequence| run.sequence < sequence)),
        "previous Run credential does not authorize this resume"
    );
    Ok(())
}
