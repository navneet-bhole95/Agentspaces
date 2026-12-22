use anyhow::Result;
use bernard::{
    Bernard, RegisterAgent,
    index::{Flow, Mode, Query, Step},
};
use std::{fs, process::Command};

fn fixture() -> Result<(tempfile::TempDir, Bernard, bernard::Registration, String)> {
    let root = tempfile::tempdir()?;
    let b = Bernard::init(root.path())?;
    b.create_space("demo", "Demo")?;
    let task = b.create_task("demo", "edit", "Fix duplicate charge", false)?;
    let checkout = root.path().join("spaces/demo/tasks/edit/repos/shop");
    fs::create_dir_all(&checkout)?;
    assert!(
        Command::new("git")
            .current_dir(&checkout)
            .args(["init", "-q"])
            .status()?
            .success()
    );
    fs::write(
        checkout.join("lib.rs"),
        "fn charge(){ gateway.pay(); }\nfn submit(){ charge(); }\nfn retry(){ submit(); }",
    )?;
    b.attach_repository("demo", "edit", "shop", None)?;
    let key = uuid::Uuid::new_v4().to_string();
    let reg = b.register_agent(RegisterAgent {
        space: "demo".into(),
        task: task.slug,
        activity: "Fix duplicate charge".into(),
        registration_key: key.clone(),
        parent_agent_id: None,
        role: None,
        provider: None,
        surface: None,
        native_session_ref: None,
        resume_agent_id: None,
        previous_run_key: None,
    })?;
    Ok((root, b, reg, key))
}

#[test]
fn planning_and_bounded_traversal_prioritize_real_declarations() -> Result<()> {
    let (_root, b, reg, key) = fixture()?;
    let plan = b.planning_context(&reg, "Fix duplicate charge");
    assert!(plan.to_string().len() < 8192);
    assert_eq!(
        plan["repositories"][0]["context"]["facts"][0]["name"],
        "charge"
    );
    assert_eq!(
        plan["repositories"][0]["example_graph_query"],
        serde_json::json!({
            "repository":"shop", "mode":"impact", "search":"charge", "limit":5
        })
    );
    assert!(!plan.to_string().contains(&key));
    let lookup = |mode, term: &str, depth| {
        b.graph_for_run(
            &reg.run_id,
            &key,
            "shop",
            &Query {
                mode,
                search: term.to_string(),
                limit: 10,
                depth,
                offset: 0,
            },
        )
    };
    let impact = lookup(Mode::Impact, "pay", 3)?;
    assert_eq!(
        impact
            .facts
            .iter()
            .map(|f| (f.owner.as_str(), f.distance))
            .collect::<Vec<_>>(),
        [("charge", 1), ("submit", 2), ("retry", 3)]
    );
    assert_eq!(lookup(Mode::Expand, "charge", 1)?.facts.len(), 1);
    assert!(lookup(Mode::Impact, "charge", 4).is_err());
    assert!(lookup(Mode::Impact, "", 1).is_err());
    Ok(())
}

#[test]
fn flow_witnesses_are_checked_and_revision_changes_require_review() -> Result<()> {
    let (_root, b, reg, key) = fixture()?;
    let mut flow = Flow {
        id: "purchase".into(),
        expected_revision: 0,
        summary: "Submit payment".into(),
        steps: vec![Step {
            path: "lib.rs".into(),
            symbol: "charge".into(),
            behavior: "Request payment".into(),
        }],
        evidence: "Read lib.rs".into(),
        retire: false,
    };
    let record = |f: &Flow| b.flow_for_run(&reg.run_id, &key, "shop", f);
    assert!(
        b.flow_for_run(&reg.run_id, "unrelated-key-0123456789", "shop", &flow)
            .is_err()
    );
    let rev = record(&flow)?.revision.unwrap();
    assert!(record(&flow).is_err());
    flow.expected_revision = rev;
    fs::write(
        reg.repositories[0].path.join("lib.rs"),
        "fn charge(){ gateway.retry(); }",
    )?;
    let report = b.repository_graph("demo", "edit", "shop", "charge", 5)?;
    assert_eq!(report.pending_reviews, 1);
    assert_eq!(report.flows[0].status, "needs_review");
    assert!(
        b.share_flow("demo", "edit", "shop", "purchase", rev, 0)
            .is_err()
    );
    flow.evidence = "Checked changed call in lib.rs".into();
    assert_eq!(record(&flow)?.pending_reviews, 0);
    Ok(())
}
