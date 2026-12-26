use std::{
    fs,
    sync::{Arc, Barrier},
    thread,
};

use anyhow::Result;
use bernard::{Bernard, BernardError, RegisterAgent, ReportActivity};
use rusqlite::Connection;
use tempfile::TempDir;
use uuid::Uuid;

fn fixture() -> Result<(TempDir, Bernard)> {
    let directory = tempfile::tempdir()?;
    let tracker = Bernard::init(directory.path())?;
    tracker.create_space("platform", "Platform")?;
    tracker.create_task("platform", "explore", "Explore", true)?;
    tracker.create_task("platform", "deliver", "Deliver", false)?;
    Ok((directory, tracker))
}

fn input(key: &str) -> RegisterAgent {
    RegisterAgent {
        space: "platform".into(),
        task: "explore".into(),
        activity: "Read the Task brief".into(),
        registration_key: key.into(),
        parent_agent_id: None,
        role: None,
        provider: Some("fixture".into()),
        surface: Some("test".into()),
        native_session_ref: Some("shared-display-reference".into()),
        resume_agent_id: None,
        previous_run_key: None,
    }
}

#[test]
fn reconnect_with_same_key_and_identity_reuses_first_run() -> Result<()> {
    let (_directory, tracker) = fixture()?;
    let key = Uuid::new_v4().to_string();
    let original = tracker.register_agent(input(&key))?;
    let mut retry = input(&key);
    retry.resume_agent_id = Some(original.agent_id.clone());
    let resumed = tracker.register_agent(retry.clone())?;
    assert_eq!(resumed.run_id, original.run_id);
    assert_eq!(resumed.agent_id, original.agent_id);
    retry.resume_agent_id = Some(Uuid::new_v4().to_string());
    assert!(tracker.register_agent(retry).is_err());
    Ok(())
}

#[test]
fn archive_leaves_the_overview_and_keeps_history() -> Result<()> {
    let (directory, tracker) = fixture()?;
    let key = Uuid::new_v4().to_string();
    let registration = tracker.register_agent(input(&key))?;
    let agent_id = registration.agent_id.clone();

    // A registered Agent is protected from accidental archiving.
    let error = tracker
        .archive_agent(&agent_id, false)
        .expect_err("active Agent must not archive without force");
    assert!(error.to_string().contains("pass --force"));

    // The working arm of the guard is pinned too, not just registered.
    tracker.report_activity(ReportActivity {
        run_id: registration.run_id.clone(),
        registration_key: key,
        expected_version: registration.activity_version,
        status: "working".into(),
        activity: "Now working".into(),
        reason: None,
    })?;
    let error = tracker
        .archive_agent(&agent_id, false)
        .expect_err("working Agent must not archive without force");
    assert!(error.to_string().contains("pass --force"));
    assert!(tracker.inspect_agent(&agent_id)?.is_some());

    // Forced archive hides the Agent but keeps its notes on disk.
    let row = tracker.archive_agent(&agent_id, true)?;
    assert_eq!(row.status, "working");
    assert!(tracker.inspect_agent(&agent_id)?.is_none());
    let folder = directory
        .path()
        .join("spaces")
        .join("platform")
        .join("tasks")
        .join("explore")
        .join("agents")
        .join(&agent_id);
    assert!(folder.join("ASSIGNMENT.md").is_file());
    Ok(())
}

#[test]
fn registration_delivers_the_space_order_and_its_revision() -> Result<()> {
    let (directory, tracker) = fixture()?;
    let registration = tracker.register_agent(input(&Uuid::new_v4().to_string()))?;
    assert!(
        registration.order_path.is_none(),
        "a Space without an Order must not deliver one"
    );

    let order = directory
        .path()
        .join("spaces")
        .join("platform")
        .join("ORDER.md");
    fs::write(
        &order,
        "---\nid: order-platform\ntype: order\nowner: owner\ncreated: 2026-12-14\nrevision: 1\nstatus: approved\nlinks: none\n---\n\n# Order\n\n## Stack and versions\nRust.\n",
    )?;
    let second = tracker.register_agent(RegisterAgent {
        task: "deliver".into(),
        ..input(&Uuid::new_v4().to_string())
    })?;
    let delivered = second
        .order_path
        .expect("the second Task must receive the Space Order");
    assert_eq!(fs::read_to_string(delivered)?, fs::read_to_string(&order)?);

    // An amendment promoted by its owner bumps the revision; a later Task
    // registration delivers the amended file without any manual linking.
    let amended = fs::read_to_string(&order)?.replacen("revision: 1", "revision: 2", 1);
    fs::write(&order, amended)?;
    let third = tracker.register_agent(input(&Uuid::new_v4().to_string()))?;
    let delivered = third
        .order_path
        .expect("the amended Order must be delivered");
    let text = fs::read_to_string(delivered)?;
    assert!(text.contains("revision: 2"));
    assert!(text.contains("## Stack and versions"));
    Ok(())
}

#[test]
fn overview_groups_spaces_then_tasks_before_activity() -> Result<()> {
    let (_directory, tracker) = fixture()?;
    tracker.create_space("alpha", "Alpha")?;
    tracker.create_task("alpha", "work", "Work", false)?;
    for (space, task) in [
        ("platform", "explore"),
        ("alpha", "work"),
        ("platform", "deliver"),
    ] {
        tracker.register_agent(RegisterAgent {
            space: space.into(),
            task: task.into(),
            ..input(&Uuid::new_v4().to_string())
        })?;
    }
    let groups: Vec<_> = tracker
        .overview()?
        .into_iter()
        .map(|row| (row.space_slug, row.task_slug))
        .collect();
    assert_eq!(
        groups,
        [
            ("alpha", "work"),
            ("platform", "deliver"),
            ("platform", "explore")
        ]
        .map(|(space, task)| (space.to_string(), task.to_string()))
    );
    Ok(())
}

#[test]
fn agent_inspection_accepts_short_ids() -> Result<()> {
    let (_directory, tracker) = fixture()?;
    let registered = tracker.register_agent(input(&Uuid::new_v4().to_string()))?;
    let row = tracker
        .inspect_agent(&registered.agent_id[..8])?
        .expect("short ID resolves registered agent");
    assert_eq!(row.agent_id, registered.agent_id);
    assert!(tracker.inspect_agent(&registered.agent_id[..7]).is_err());
    assert!(tracker.inspect_agent("%%%%%%%%").is_err());
    Ok(())
}

#[test]
fn explicit_init_and_repeat_registration_preserve_agent_files() -> Result<()> {
    let empty = tempfile::tempdir()?;
    assert!(Bernard::open(empty.path()).is_err());
    assert!(!empty.path().join("state.sqlite3").exists());
    let (directory, tracker) = fixture()?;
    let key = Uuid::new_v4().to_string();
    let registration = tracker.register_agent(input(&key))?;
    assert!(registration.pact_path.is_file());
    assert!(registration.role_path.is_file());
    assert!(registration.workflow_path.is_file());
    assert!(registration.docs_path.is_file());
    assert_eq!(registration.role, "planner");
    for path in [
        &registration.assignment_path,
        &registration.todo_path,
        &registration.memory_path,
    ] {
        assert!(fs::read_to_string(path)?.starts_with("# "));
        fs::write(path, "Agent-authored notes")?;
    }
    let reopened = Bernard::open(directory.path())?;
    let mut retry = input(&key);
    retry.space = registration.space_id.clone();
    retry.task = registration.task_id.clone();
    retry.activity = "Different retry summary".into();
    let retried = reopened.register_agent(retry)?;
    assert_eq!(registration.agent_id, retried.agent_id);
    assert_eq!(registration.run_id, retried.run_id);
    for path in [
        &retried.assignment_path,
        &retried.todo_path,
        &retried.memory_path,
    ] {
        assert_eq!(fs::read_to_string(path)?, "Agent-authored notes");
    }
    let rows = reopened.overview()?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].activity, "Read the Task brief");
    let database = fs::read(directory.path().join("state.sqlite3"))?;
    assert!(
        !database
            .windows(key.len())
            .any(|window| window == key.as_bytes())
    );
    Ok(())
}

#[test]
fn workspace_entry_rules_survive_repeat_init_and_missing_files_are_restored() -> Result<()> {
    let (dir, _) = fixture()?;
    let root = dir.path();
    let agents = root.join("AGENTS.md");
    let claude = root.join("CLAUDE.md");
    let guide = fs::read_to_string(&agents)?;
    for term in [
        "AGENTSPACES_TASK",
        "TASK.md",
        "register_agent",
        "ASSIGNMENT.md",
        "TODO.md",
        "MEMORY.md",
    ] {
        assert!(guide.contains(term), "missing {term}");
    }
    assert_eq!(
        fs::read_to_string(&claude)?.trim(),
        include_str!("../templates/claude-entry.md").trim()
    );
    fs::write(&agents, b"custom agent instructions")?;
    fs::remove_file(&claude)?;
    Bernard::init(root)?;
    assert_eq!(fs::read(&agents)?, b"custom agent instructions");
    assert_eq!(
        fs::read_to_string(&claude)?.trim(),
        include_str!("../templates/claude-entry.md").trim()
    );
    fs::write(&claude, b"custom Claude instructions")?;
    fs::remove_file(&agents)?;
    Bernard::init(root)?;
    assert_eq!(fs::read_to_string(agents)?, guide);
    assert_eq!(fs::read(claude)?, b"custom Claude instructions");
    Ok(())
}

#[test]
fn init_installs_runtime_instruction_files() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let _tracker = Bernard::init(directory.path())?;
    let instructions = directory.path().join("instructions");
    for name in [
        "PACT.md",
        "ENGINEERING.md",
        "PLANNER.md",
        "DEVELOPER.md",
        "REVIEWER.md",
        "WORKFLOW.md",
        "QA.md",
        "DOCS.md",
    ] {
        assert!(
            instructions.join(name).is_file(),
            "missing installed instruction {name}"
        );
    }
    Ok(())
}

#[test]
fn children_need_a_ready_parent_in_the_same_task() -> Result<()> {
    let (_directory, tracker) = fixture()?;
    let parent = tracker.register_agent(input(&Uuid::new_v4().to_string()))?;
    let key = Uuid::new_v4().to_string();
    let mut child = input(&key);
    child.parent_agent_id = Some(parent.agent_id.clone());
    child.task = "deliver".into();
    assert!(tracker.register_agent(child.clone()).is_err());
    child.task = "explore".into();
    child.role = Some("reviewer".into());
    let registration = tracker.register_agent(child.clone())?;
    assert_eq!(registration.role, "reviewer");
    child.role = Some("developer".into());
    assert!(tracker.register_agent(child).is_err());
    assert_ne!(parent.agent_id, registration.agent_id);
    assert_ne!(parent.run_id, registration.run_id);
    assert_eq!(
        registration.parent_agent_id.as_deref(),
        Some(parent.agent_id.as_str())
    );
    assert_eq!(
        registration.agent_path,
        parent
            .agent_path
            .join("subagents")
            .join(&registration.agent_id)
    );
    assert_eq!(tracker.overview()?.len(), 2);
    let conflict = tracker.register_agent(input(&key)).unwrap_err();
    assert!(matches!(
        conflict.downcast_ref::<BernardError>(),
        Some(BernardError::Conflict(_))
    ));
    Ok(())
}

#[test]
fn retries_finish_interrupted_provisioning_without_recreating_ready_files() -> Result<()> {
    let (directory, tracker) = fixture()?;
    let agents = tracker.root().join("spaces/platform/tasks/explore/agents");
    fs::remove_dir(&agents)?;
    fs::write(&agents, "obstruction")?;
    let key = Uuid::new_v4().to_string();
    let failure = tracker.register_agent(input(&key)).unwrap_err();
    assert!(matches!(
        failure.downcast_ref::<BernardError>(),
        Some(BernardError::Provisioning(_))
    ));
    assert!(tracker.overview()?.is_empty());
    let sqlite = Connection::open(directory.path().join("state.sqlite3"))?;
    let (agent_id, run_id): (String, String) = sqlite.query_row(
        "SELECT agent_id, id FROM runs WHERE ready_at IS NULL",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let mut child = input(&Uuid::new_v4().to_string());
    child.parent_agent_id = Some(agent_id.clone());
    assert!(tracker.register_agent(child).is_err());
    fs::remove_file(&agents)?;
    fs::create_dir(&agents)?;
    let reserved_directory = agents.join(&agent_id);
    fs::create_dir(&reserved_directory)?;
    fs::write(
        reserved_directory.join("ASSIGNMENT.md"),
        "Partial scaffold content",
    )?;
    let reopened = Bernard::open(directory.path())?;
    let registration = reopened.register_agent(input(&key))?;
    assert_eq!(registration.agent_id, agent_id);
    assert_eq!(registration.run_id, run_id);
    assert_eq!(
        fs::read_to_string(registration.assignment_path)?,
        "Partial scaffold content"
    );
    fs::remove_file(&registration.todo_path)?;
    let failure = reopened.register_agent(input(&key)).unwrap_err();
    assert!(matches!(
        failure.downcast_ref::<BernardError>(),
        Some(BernardError::WorkspaceIntegrity(_))
    ));
    assert!(!registration.todo_path.exists());
    Ok(())
}

#[test]
fn concurrent_registration_retries_share_one_agent_and_run() -> Result<()> {
    let (directory, tracker) = fixture()?;
    let execution_gate = Arc::new(Barrier::new(6));
    let key = Uuid::new_v4().to_string();
    let workers: Vec<_> = (0..6)
        .map(|_| {
            let path = directory.path().to_owned();
            let gate = execution_gate.clone();
            let payload = input(&key);
            thread::spawn(move || {
                gate.wait();
                for _ in 0..8 {
                    let attempt = Bernard::open(&path)
                        .and_then(|tracker| tracker.register_agent(payload.clone()));
                    if let Err(error) = &attempt
                        && matches!(
                            error.downcast_ref::<BernardError>(),
                            Some(BernardError::Busy)
                        )
                    {
                        continue;
                    }
                    return attempt;
                }
                anyhow::bail!("workspace remained busy after repeated attempts")
            })
        })
        .collect();
    let rows: Vec<_> = workers
        .into_iter()
        .map(|worker| worker.join().expect("worker panicked"))
        .collect::<Result<_>>()?;
    assert!(
        rows.iter()
            .all(|row| row.agent_id == rows[0].agent_id && row.run_id == rows[0].run_id)
    );
    assert_eq!(tracker.overview()?.len(), 1);
    Ok(())
}

#[test]
fn explicit_resume_requires_prior_authority_and_old_retries_keep_their_run() -> Result<()> {
    let (_directory, tracker) = fixture()?;
    let previous_key = Uuid::new_v4().to_string();
    let original = tracker.register_agent(input(&previous_key))?;
    fs::write(&original.memory_path, "Keep across Runs")?;
    let next_key = Uuid::new_v4().to_string();
    let mut resume = input(&next_key);
    resume.resume_agent_id = Some(original.agent_id.clone());
    assert!(tracker.register_agent(resume.clone()).is_err());
    resume.previous_run_key = Some(Uuid::new_v4().to_string());
    assert!(tracker.register_agent(resume.clone()).is_err());
    resume.previous_run_key = Some(previous_key.clone());
    let resumed = tracker.register_agent(resume.clone())?;
    assert_eq!(resumed.agent_id, original.agent_id);
    assert_eq!(resumed.task_brief_path, original.task_path.join("TASK.md"));
    assert_eq!(
        resumed.space_brief_path,
        original.space_path.join("SPACE.md")
    );
    assert_ne!(resumed.run_id, original.run_id);
    assert_eq!(fs::read_to_string(resumed.memory_path)?, "Keep across Runs");
    resume.previous_run_key = None;
    assert_eq!(tracker.register_agent(resume)?.run_id, resumed.run_id);
    assert_eq!(
        tracker.register_agent(input(&previous_key))?.run_id,
        original.run_id
    );
    assert_eq!(
        tracker.inspect_agent(&original.agent_id)?.unwrap().run_id,
        resumed.run_id
    );
    Ok(())
}

#[test]
fn activity_updates_require_the_run_credential_and_expected_version() -> Result<()> {
    let (_directory, tracker) = fixture()?;
    let key = Uuid::new_v4().to_string();
    let registration = tracker.register_agent(input(&key))?;
    let mut report = ReportActivity {
        run_id: registration.run_id,
        registration_key: Uuid::new_v4().to_string(),
        expected_version: registration.activity_version,
        status: "blocked".into(),
        activity: "Validation paused".into(),
        reason: Some("Awaiting fixture output".into()),
    };
    assert!(tracker.report_activity(report.clone()).is_err());
    report.registration_key = key;
    let updated = tracker.report_activity(report.clone())?;
    assert_eq!(updated.activity_version, 1);
    let failure = tracker.report_activity(report).unwrap_err();
    assert!(matches!(
        failure.downcast_ref::<BernardError>(),
        Some(BernardError::Conflict(_))
    ));
    let row = tracker.inspect_agent(&registration.agent_id)?.unwrap();
    assert_eq!(row.status, "blocked");
    assert_eq!(
        row.status_reason.as_deref(),
        Some("Awaiting fixture output")
    );
    assert_eq!(row.activity, "Validation paused");
    assert_eq!(row.activity_source, "caller_reported");
    Ok(())
}

#[test]
fn workspace_scaffolding_rejects_linked_agent_directories() -> Result<()> {
    let (_directory, tracker) = fixture()?;
    let outside = tempfile::tempdir()?;
    let agents = tracker.root().join("spaces/platform/tasks/explore/agents");
    fs::remove_dir(&agents)?;
    #[cfg(unix)]
    std::os::unix::fs::symlink(outside.path(), &agents)?;
    #[cfg(windows)]
    {
        let output = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "$ErrorActionPreference = 'Stop'; New-Item -ItemType Junction -Path $env:AGENTSPACES_TEST_LINK -Target $env:AGENTSPACES_TEST_OUTSIDE | Out-Null",
            ])
            .env("AGENTSPACES_TEST_LINK", agents.to_string_lossy().trim_start_matches(r"\\?\"))
            .env("AGENTSPACES_TEST_OUTSIDE", outside.path())
            .output()?;
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let error = tracker
        .register_agent(input(&Uuid::new_v4().to_string()))
        .unwrap_err();
    assert!(matches!(
        error.downcast_ref::<BernardError>(),
        Some(BernardError::Provisioning(_))
    ));
    assert!(outside.path().read_dir()?.next().is_none());
    assert!(tracker.overview()?.is_empty());
    Ok(())
}

#[test]
fn concurrent_project_creation_keeps_the_winning_title_and_brief_consistent() -> Result<()> {
    let (directory, tracker) = fixture()?;
    let gate = Barrier::new(2);
    let root = directory.path();
    let (first, second) = thread::scope(|scope| {
        let first = scope.spawn(|| {
            gate.wait();
            Bernard::open(root)?.create_space("shared", "First")
        });
        let second = scope.spawn(|| {
            gate.wait();
            Bernard::open(root)?.create_space("shared", "Second")
        });
        (first.join().unwrap(), second.join().unwrap())
    });
    let (winner, loser) = match (first, second) {
        (Ok(winner), Err(loser)) | (Err(loser), Ok(winner)) => (winner, loser),
        outcomes => panic!("exactly one title must claim the slug: {outcomes:?}"),
    };
    assert!(matches!(
        loser.downcast_ref::<BernardError>(),
        Some(BernardError::Conflict(_))
    ));
    let brief = fs::read_to_string(root.join("spaces/shared/SPACE.md"))?;
    assert_eq!(
        brief.lines().next(),
        Some(format!("# {}", winner.title).as_str())
    );
    assert_eq!(tracker.create_space("shared", &winner.title)?.id, winner.id);
    Ok(())
}

#[test]
fn owner_grant_binds_client_task_and_single_new_run() -> Result<()> {
    let (_d, b) = fixture()?;
    let original_key = Uuid::new_v4().to_string();
    let first = b.register_agent(input(&original_key))?;
    fs::write(&first.memory_path, "keep decision")?;
    let token = b.issue_takeover(&first.agent_id[..8], "opencode")?;
    let mut fresh = input(&Uuid::new_v4().to_string());
    assert!(b.register_with_grant(fresh.clone(), Some(&token)).is_err());
    fresh.provider = Some("opencode".into());
    fresh.task = "deliver".into();
    assert!(b.register_with_grant(fresh.clone(), Some(&token)).is_err());
    fresh.task = "explore".into();
    let second = b.register_with_grant(fresh.clone(), Some(&token))?;
    assert_eq!(first.agent_id, second.agent_id);
    assert_ne!(first.run_id, second.run_id);
    assert_eq!(fs::read_to_string(second.memory_path)?, "keep decision");
    assert_eq!(
        b.register_with_grant(fresh.clone(), Some(&token))?.run_id,
        second.run_id
    );
    fresh.registration_key = Uuid::new_v4().to_string();
    assert!(b.register_with_grant(fresh.clone(), Some(&token)).is_err());
    fresh.resume_agent_id = Some(first.agent_id);
    fresh.previous_run_key = Some(original_key);
    assert!(b.register_agent(fresh.clone()).is_err());
    b.revoke_takeover(&token)?;
    Ok(())
}

#[test]
fn reviewer_handoff_keeps_parent_and_explicit_completion() -> Result<()> {
    let (_d, b) = fixture()?;
    let parent = b.register_agent(input(&Uuid::new_v4().to_string()))?;
    let mut child = input(&Uuid::new_v4().to_string());
    child.parent_agent_id = Some(parent.agent_id.clone());
    child.role = Some("reviewer".into());
    let reviewer = b.register_agent(child.clone())?;
    assert_eq!(
        reviewer.parent_agent_id.as_deref(),
        Some(parent.agent_id.as_str())
    );
    assert!(reviewer.role_path.ends_with("REVIEWER.md"));
    assert!(b.archive_agent(&parent.agent_id, true).is_err());
    assert!(b.finish_agent(&reviewer.agent_id, "Premature").is_err());
    fs::write(
        &reviewer.assignment_path,
        "Outcome: review\nScope: login\nCheck: reproduce",
    )?;
    fs::write(&reviewer.todo_path, "- [x] verify login")?;
    fs::write(
        &reviewer.memory_path,
        "Evidence: login reproduced\nNext: none",
    )?;
    b.finish_agent(&reviewer.agent_id, "Verified reproduction and regression")?;
    assert_eq!(
        b.inspect_agent(&reviewer.agent_id)?.unwrap().status,
        "completed"
    );
    assert_ne!(
        b.inspect_agent(&parent.agent_id)?.unwrap().status,
        "completed"
    );
    Ok(())
}

#[test]
fn qa_guidance_reaches_existing_workspaces_and_preserves_owner_edits() -> Result<()> {
    let (dir, tracker) = fixture()?;
    let file = dir.path().join("instructions/QA.md");
    fs::remove_file(&file)?;
    let mut req = input(&Uuid::new_v4().to_string());
    req.role = Some("reviewer".into());
    let reg = tracker.register_agent(req.clone())?;
    assert_eq!(file.canonicalize()?, reg.qa_path.canonicalize()?);
    let qa = fs::read_to_string(&reg.qa_path)?;
    assert!(qa.contains("If only unit or integration tests ran, QA is BLOCKED"));
    assert!(fs::read_to_string(reg.role_path)?.contains("QA.md"));
    fs::write(&file, "Owner QA procedure")?;
    let again = tracker.register_agent(req)?;
    assert_eq!(fs::read_to_string(again.qa_path)?, "Owner QA procedure");
    Ok(())
}

#[test]
fn handoff_requires_real_fields_and_a_closed_checklist() -> Result<()> {
    let (_dir, b) = fixture()?;
    let key = Uuid::new_v4().to_string();
    let r = b.register_agent(input(&key))?;
    assert!(!r.document_issues.is_empty());
    let id = &r.agent_id[..8];
    for invalid in [
        "",
        "- [x] <next step>",
        "- [!] missing input",
        "- [ ] fix",
        "- [x] done\n- [z] bad",
        "- [>] first\n- [>] second",
    ] {
        fs::write(&r.todo_path, invalid)?;
        let issues = b.check_documents(id).unwrap_err().to_string();
        assert!(
            issues.contains("TODO.md")
                && issues.contains("ASSIGNMENT.md")
                && issues.contains("MEMORY.md")
        );
        if invalid.contains("second") {
            assert!(issues.contains("multiple active"));
        }
    }
    fs::write(&r.todo_path, "# TODO\r\n- [x] verified\r\n")?;
    fs::write(
        &r.assignment_path,
        "Outcome: Fix label\nScope: menu only\nCheck: open menu",
    )?;
    fs::write(&r.memory_path, "Evidence: none\nNext: none")?;
    assert!(b.check_documents(id).is_err());
    fs::write(
        &r.memory_path,
        "Evidence: checked menu\nNext: none\nNext: verify",
    )?;
    assert!(b.check_documents(id).is_err());
    fs::write(
        &r.memory_path,
        "Evidence: checked menu\nNext: none\n".to_owned() + &"a\n".repeat(79),
    )?;
    assert!(b.check_documents(id).is_err());
    fs::write(&r.memory_path, "Evidence: checked menu\nNext: none")?;
    assert!(b.register_agent(input(&key))?.document_issues.is_empty());
    b.check_documents(id)
}
