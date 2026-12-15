use anyhow::Result;
use bernard::Bernard;
use std::{fs, process::Command};

#[test]
fn incremental_facts_are_isolated_and_prior_locations_expire() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let source = temp.path().join("source");
    fs::create_dir(&source)?;
    let git = |args: &[&str]| {
        let run = Command::new("git")
            .current_dir(&source)
            .args(args)
            .output()
            .unwrap();
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
    };
    git(&["init", "-q"]);
    fs::write(
        source.join("service.rs"),
        "struct Run { native_session_ref: String }\nfn resume(run: Run) { capture_sync(run.native_session_ref); }\nfn show(run: Run) { format!(\"{} row.decoy\", inspect(&run.session_key)); }",
    )?;
    fs::write(
        source.join("routes.js"),
        "import express from 'express'; const app = express(); app.get('/a', resume); cache.get('/b', resume);",
    )?;
    git(&["add", "."]);
    git(&[
        "-c",
        "user.name=fixture",
        "-c",
        "user.email=test@example.org",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "-qm",
        "fixture",
    ]);
    let b = Bernard::init(&temp.path().join("workspace"))?;
    for space in ["alpha", "beta"] {
        b.create_space(space, space)?;
        b.create_task(space, "work", "Work", false)?;
        b.attach_repository(space, "work", "app", Some(&source))?;
    }
    let search = |space: &str, term: &str| b.repository_graph(space, "work", "app", term, 100);
    let initial = search("alpha", "")?;
    assert_eq!((initial.parsed, initial.reused), (0, 2));
    assert!(
        initial
            .facts
            .iter()
            .any(|f| f.kind == "reference" && f.name == "session_key" && f.owner == "show")
    );
    assert!(!initial.facts.iter().any(|f| f.name == "decoy"));
    assert_eq!(
        initial
            .facts
            .iter()
            .filter(|f| f.kind == "route_candidate")
            .count(),
        1
    );
    assert!(
        initial.facts.iter().any(|f| f.kind == "reference"
            && f.owner == "resume"
            && f.name == "native_session_ref")
    );
    assert!(
        initial
            .facts
            .iter()
            .any(|f| f.kind == "call" && f.owner == "resume" && f.name == "capture_sync")
    );
    let path = b.task_repositories("alpha", "work")?[0]
        .path
        .join("service.rs");
    fs::write(&path, "fn newer() { next(); }")?;
    let edited = search("alpha", "capture_sync")?;
    assert_eq!((edited.parsed, edited.reused), (1, 1));
    assert!(edited.facts.is_empty());
    assert_eq!(search("beta", "capture_sync")?.facts.len(), 1);
    fs::write(&path, "fn newer( {")?;
    assert_eq!(search("alpha", "")?.syntax_errors, 1);
    fs::remove_file(&path)?;
    assert!(search("alpha", "newer")?.facts.is_empty());
    assert!(b.repository_graph("alpha", "work", "app", "", 501).is_err());
    Ok(())
}
