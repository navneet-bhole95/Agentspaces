use std::{sync::Barrier, thread};

use anyhow::Result;
use bernard::{
    ApprovalDecision, Bernard, BernardError, CheckApproval, RegisterAgent, RequestApproval,
};
use rusqlite::Connection;
use tempfile::TempDir;
use uuid::Uuid;

fn fixture() -> Result<(TempDir, Bernard)> {
    let directory = tempfile::tempdir()?;
    let tracker = Bernard::init(directory.path())?;
    tracker.create_space("platform", "Platform")?;
    tracker.create_task("platform", "explore", "Explore", true)?;
    Ok((directory, tracker))
}

fn registration(key: &str) -> RegisterAgent {
    RegisterAgent {
        space: "platform".into(),
        task: "explore".into(),
        activity: "Read the Task brief".into(),
        registration_key: key.into(),
        parent_agent_id: None,
        role: None,
        provider: None,
        surface: None,
        native_session_ref: None,
        resume_agent_id: None,
        previous_run_key: None,
    }
}

fn request(run_id: &str, key: &str) -> RequestApproval {
    RequestApproval {
        run_id: run_id.into(),
        registration_key: key.into(),
        request_key: "fixture-approval".into(),
        scope: "Change the staging fixture".into(),
        rationale: "Exercise the new settings".into(),
    }
}

#[test]
fn requests_are_idempotent_and_decisions_are_visible_to_the_requester() -> Result<()> {
    let (directory, tracker) = fixture()?;
    let key = Uuid::new_v4().to_string();
    let agent = tracker.register_agent(registration(&key))?;
    let request = request(&agent.run_id, &key);
    assert_eq!(tracker.pending_approval_count()?, 0);
    let pending = tracker.request_approval(request.clone())?;
    assert_eq!(tracker.pending_approval_count()?, 1);
    assert_eq!(pending.status, "pending");
    assert_eq!(pending.task_id, agent.task_id);
    assert_eq!(pending.requester_agent_id, agent.agent_id);
    assert_eq!(pending.requester_run_id, agent.run_id);
    assert_eq!(pending.activity_version, 1);
    let activity = tracker.inspect_agent(&agent.agent_id)?.unwrap();
    assert_eq!(activity.activity_version, 1);
    assert_eq!(activity.activity, "Requested approval");

    let terminal = Bernard::open(directory.path())?;
    let reason = Some("Staging fixture is disposable");
    let decided = terminal.decide_approval(&pending.id, ApprovalDecision::Approve, reason)?;
    assert_eq!(terminal.pending_approval_count()?, 0);
    assert_eq!(decided.status, "approved");
    assert!(decided.decided_at.is_some());
    assert_eq!(decided.decision_reason.as_deref(), reason);
    let repeated = terminal.decide_approval(&pending.id, ApprovalDecision::Approve, reason)?;
    assert_eq!(decided.decided_at, repeated.decided_at);
    for (decision, reason) in [
        (ApprovalDecision::Reject, reason),
        (ApprovalDecision::Approve, None),
    ] {
        let conflict = terminal
            .decide_approval(&pending.id, decision, reason)
            .unwrap_err();
        assert!(matches!(
            conflict.downcast_ref::<BernardError>(),
            Some(BernardError::Conflict(_))
        ));
    }

    let reconnect = Bernard::open(directory.path())?;
    let checked = reconnect.check_approval(CheckApproval {
        run_id: agent.run_id,
        registration_key: key,
        approval_id: pending.id.clone(),
    })?;
    assert_eq!(checked.status, "approved");
    assert_eq!(checked.decision_reason.as_deref(), reason);
    let retry = reconnect.request_approval(request.clone())?;
    assert_eq!(retry.id, pending.id);
    assert_eq!(retry.status, "approved");
    let conflict = reconnect
        .request_approval(RequestApproval {
            rationale: "Different reason".into(),
            ..request
        })
        .unwrap_err();
    assert!(matches!(
        conflict.downcast_ref::<BernardError>(),
        Some(BernardError::Conflict(_))
    ));
    assert_eq!(
        reconnect
            .inspect_agent(&agent.agent_id)?
            .unwrap()
            .activity_version,
        1
    );
    Ok(())
}

#[test]
fn a_new_run_for_the_same_agent_cannot_read_an_older_run_approval() -> Result<()> {
    let (_directory, tracker) = fixture()?;
    let old_key = Uuid::new_v4().to_string();
    let old = tracker.register_agent(registration(&old_key))?;
    let pending = tracker.request_approval(request(&old.run_id, &old_key))?;
    let new_key = Uuid::new_v4().to_string();
    let mut resume = registration(&new_key);
    resume.resume_agent_id = Some(old.agent_id);
    resume.previous_run_key = Some(old_key.clone());
    let resumed = tracker.register_agent(resume)?;
    assert!(
        tracker
            .check_approval(CheckApproval {
                run_id: resumed.run_id.clone(),
                registration_key: new_key.clone(),
                approval_id: pending.id.clone(),
            })
            .is_err()
    );
    assert!(
        tracker
            .check_approval(CheckApproval {
                run_id: old.run_id.clone(),
                registration_key: new_key.clone(),
                approval_id: pending.id.clone(),
            })
            .is_err()
    );
    assert!(
        tracker
            .request_approval(request(&old.run_id, &new_key))
            .is_err()
    );
    let new_pending = tracker.request_approval(request(&resumed.run_id, &new_key))?;
    assert_ne!(pending.id, new_pending.id);
    tracker.decide_approval(&pending.id, ApprovalDecision::Reject, None)?;
    let checked = tracker.check_approval(CheckApproval {
        run_id: old.run_id,
        registration_key: old_key,
        approval_id: pending.id.clone(),
    })?;
    assert_eq!(checked.status, "rejected");
    let listed = tracker.list_approvals()?;
    assert_eq!(listed[0].id, new_pending.id);
    assert_eq!(listed[1].id, pending.id);
    Ok(())
}

#[test]
fn competing_owner_decisions_commit_one_answer() -> Result<()> {
    let (directory, tracker) = fixture()?;
    let key = Uuid::new_v4().to_string();
    let agent = tracker.register_agent(registration(&key))?;
    let approval = tracker.request_approval(request(&agent.run_id, &key))?;
    let gate = Barrier::new(2);
    let (first, second) = thread::scope(|scope| {
        let approve = scope.spawn(|| {
            gate.wait();
            Bernard::open(directory.path())?.decide_approval(
                &approval.id,
                ApprovalDecision::Approve,
                None,
            )
        });
        let reject = scope.spawn(|| {
            gate.wait();
            Bernard::open(directory.path())?.decide_approval(
                &approval.id,
                ApprovalDecision::Reject,
                Some("Keep the existing fixture"),
            )
        });
        (approve.join().unwrap(), reject.join().unwrap())
    });
    let (winner, loser) = match (first, second) {
        (Ok(winner), Err(loser)) | (Err(loser), Ok(winner)) => (winner, loser),
        outputs => panic!("expected one decision to win: {outputs:?}"),
    };
    assert!(matches!(
        loser.downcast_ref::<BernardError>(),
        Some(BernardError::Conflict(_))
    ));
    let observed = tracker.check_approval(CheckApproval {
        run_id: agent.run_id,
        registration_key: key,
        approval_id: approval.id,
    })?;
    assert_eq!(observed.status, winner.status);
    assert_eq!(observed.decision_reason, winner.decision_reason);
    Ok(())
}

#[test]
fn explicit_init_upgrades_a_v1_workspace_and_preserves_registered_runs() -> Result<()> {
    let (directory, tracker) = fixture()?;
    let key = Uuid::new_v4().to_string();
    let agent = tracker.register_agent(registration(&key))?;
    let database = directory.path().join("state.sqlite3");
    let sqlite = Connection::open(&database)?;
    sqlite.execute_batch("DROP TABLE task_repositories; DROP TABLE transcript_messages; DROP TABLE capture_sources; DROP TABLE approvals; PRAGMA user_version = 1;")?;
    let error = match Bernard::open(directory.path()) {
        Ok(_) => panic!("ordinary open unexpectedly accepted v1"),
        Err(error) => error,
    };
    assert!(error.to_string().contains("agentspaces init"));
    let version = sqlite.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))?;
    assert_eq!(version, 1);
    drop(sqlite);
    Bernard::init(directory.path())?;
    let upgraded = Bernard::open(directory.path())?;
    let approval = upgraded.request_approval(request(&agent.run_id, &key))?;
    assert_eq!(approval.requester_agent_id, agent.agent_id);
    assert_eq!(approval.status, "pending");
    let initialized_again = Bernard::init(directory.path())?;
    assert_eq!(initialized_again.list_approvals()?[0].id, approval.id);
    Ok(())
}
