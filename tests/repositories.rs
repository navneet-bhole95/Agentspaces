use anyhow::Result;
use bernard::{Bernard, RegisterAgent};
use std::{fs, path::Path, process::Command};

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
fn source(path: &Path) {
    fs::create_dir_all(path).unwrap();
    git(path, &["init", "-q"]);
    fs::write(path.join("README.md"), "committed").unwrap();
    git(path, &["add", "README.md"]);
    git(
        path,
        &[
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "initial",
        ],
    );
    fs::write(path.join("README.md"), "local changes").unwrap();
}
fn tracker(root: &Path) -> Result<Bernard> {
    let b = Bernard::init(root)?;
    b.create_space("demo", "Demo")?;
    for task in ["one", "two", "plan"] {
        b.create_task("demo", task, task, task == "plan")?;
    }
    Ok(b)
}
#[test]
fn clone_separates_tasks_and_resume_uses_the_selected_checkout() -> Result<()> {
    let d = tempfile::tempdir()?;
    let src = d.path().join("local source");
    source(&src);
    let b = tracker(&d.path().join("workspace"))?;
    let one = b.attach_repository("demo", "one", "app", Some(&src))?;
    let two = b.attach_repository("demo", "two", "app", Some(&src))?;
    assert!(
        b.attach_repository("demo", "one", "duplicate", Some(&src))
            .is_err()
    );
    assert!(!one.path.with_file_name("duplicate").exists());
    assert_eq!(one.repo_key, two.repo_key);
    assert_ne!(one.path, two.path);
    fs::write(one.path.join("README.md"), "first task")?;
    assert_eq!(fs::read_to_string(two.path.join("README.md"))?, "committed");
    assert_eq!(fs::read_to_string(src.join("README.md"))?, "local changes");
    assert!(
        b.attach_repository("demo", "one", "app", Some(&src))
            .is_err()
    );
    assert_eq!(
        b.attach_repository("demo", "one", "app", None)?.repo_key,
        one.repo_key
    );
    assert_eq!(
        fs::read_to_string(one.path.join("README.md"))?,
        "first task"
    );
    let reg = b.register_agent(RegisterAgent {
        space: "demo".into(),
        task: "one".into(),
        activity: "Work".into(),
        role: None,
        parent_agent_id: None,
        provider: Some("codex".into()),
        surface: None,
        native_session_ref: Some("example-id".into()),
        registration_key: uuid::Uuid::new_v4().to_string(),
        resume_agent_id: None,
        previous_run_key: None,
    })?;
    assert_eq!(reg.repositories[0].path, one.path);
    assert_eq!(one.order_path, two.order_path);
    b.create_space("other", "Other")?;
    b.create_task("other", "review", "Review", false)?;
    let third = b.attach_repository("other", "review", "alias", Some(&src))?;
    assert_eq!(third.order_path, one.order_path);
    let order = "---\ntype: order\nrevision: 2\nstatus: draft\n---\n# Rules";
    fs::write(one.order_path.as_ref().unwrap(), order)?;
    assert_eq!(
        b.task_repositories("other", "review")?[0].approved_revision,
        None
    );
    fs::write(
        one.order_path.as_ref().unwrap(),
        order.replace("draft", "approved"),
    )?;
    assert_eq!(
        b.task_repositories("other", "review")?[0].approved_revision,
        Some(2)
    );
    let cli = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_agentspaces"))
            .current_dir(d.path())
            .arg("--workspace")
            .arg(b.root())
            .args(args)
            .output()
            .unwrap()
    };
    let opened = cli(&["task", "open", "demo", "one"]);
    assert!(opened.status.success());
    assert_eq!(
        String::from_utf8(opened.stdout)?.trim(),
        one.path.to_str().unwrap()
    );
    let resumed = cli(&["agent", "resume", &reg.agent_id[..8], "--print"]);
    assert!(resumed.status.success());
    assert!(String::from_utf8(resumed.stderr)?.contains(one.path.to_str().unwrap()));
    let other = d.path().join("lib");
    source(&other);
    b.attach_repository("demo", "one", "lib", Some(&other))?;
    assert!(
        !cli(&["agent", "resume", &reg.agent_id, "--print"])
            .status
            .success()
    );
    assert!(
        cli(&["agent", "resume", &reg.agent_id, "--repo", "app", "--print"])
            .status
            .success()
    );
    assert!(b.select_checkout("demo", "one", None).is_err());
    assert_eq!(
        b.select_checkout("demo", "one", Some("app"))?,
        Some(one.path)
    );
    Ok(())
}

#[test]
fn adoption_checks_origin_and_bad_attachments_are_rejected() -> Result<()> {
    let d = tempfile::tempdir()?;
    let b = tracker(d.path())?;
    let base = d.path().join("spaces/demo/tasks/one/repos");
    let app = base.join("app");
    source(&app);
    git(
        &app,
        &["remote", "add", "origin", "git@example.org:team/app.git"],
    );
    let attached = b.attach_repository("demo", "one", "app", None)?;
    git(
        &app,
        &[
            "remote",
            "set-url",
            "origin",
            "https://example.org/team/app.git",
        ],
    );
    assert_eq!(b.select_checkout("demo", "one", None)?, Some(attached.path));
    git(
        &app,
        &[
            "remote",
            "set-url",
            "origin",
            "https://example.org/team/other.git",
        ],
    );
    assert!(b.select_checkout("demo", "one", None).is_err());
    assert!(b.attach_repository("demo", "one", "app", None).is_err());
    assert!(
        b.attach_repository("demo", "one", "../outside", None)
            .is_err()
    );
    assert!(
        b.attach_repository("demo", "plan", "app", Some(&app))
            .is_err()
    );
    fs::create_dir(base.join("plain"))?;
    assert!(b.attach_repository("demo", "one", "plain", None).is_err());
    assert!(b.task_repositories("demo", "one").is_err());
    git(
        &app,
        &[
            "remote",
            "set-url",
            "origin",
            "https://example.org/team/app.git",
        ],
    );
    assert_eq!(b.task_repositories("demo", "one")?.len(), 1);
    Ok(())
}

#[test]
fn v3_upgrade_keeps_existing_tasks() -> Result<()> {
    let d = tempfile::tempdir()?;
    tracker(d.path())?;
    let db = rusqlite::Connection::open(d.path().join("state.sqlite3"))?;
    db.execute_batch("DROP TABLE task_repositories; PRAGMA user_version=3;")?;
    drop(db);
    assert!(Bernard::open(d.path()).is_err());
    Bernard::init(d.path())?;
    let b = Bernard::init(d.path())?;
    assert!(b.task_repositories("demo", "one")?.is_empty());
    Ok(())
}

#[test]
fn detach_protects_uncommitted_work_and_cleans_up() -> Result<()> {
    let root = tempfile::tempdir()?;
    let origin = tempfile::tempdir()?;
    source(origin.path());
    let b = tracker(root.path())?;
    let repo = b.attach_repository("demo", "one", "app", Some(origin.path()))?;
    assert!(repo.path.is_dir());

    // Unknown names are refused.
    assert!(
        b.detach_repository("demo", "one", "missing", false, false)
            .is_err()
    );

    // Uncommitted work blocks detachment without --force.
    fs::write(repo.path.join("README.md"), "dirty")?;
    let error = b
        .detach_repository("demo", "one", "app", false, false)
        .expect_err("dirty checkout must block detach");
    assert!(error.to_string().contains("Uncommitted work"));

    // Forced detach removes the registration but keeps the folder.
    let removed = b.detach_repository("demo", "one", "app", false, true)?;
    assert_eq!(removed.name, "app");
    assert!(repo.path.is_dir());
    assert!(b.task_repositories("demo", "one")?.is_empty());

    // The retained checkout can be re-attached in place.
    b.attach_repository("demo", "one", "app", None)?;
    assert_eq!(b.task_repositories("demo", "one")?.len(), 1);

    // A clean checkout detaches with --delete removing the folder.
    git(&repo.path, &["checkout", "--", "README.md"]);
    fs::write(repo.path.join(".git/info/exclude"), "local.tmp\n")?;
    fs::write(repo.path.join("local.tmp"), "private")?;
    assert!(
        b.detach_repository("demo", "one", "app", true, true)
            .is_err()
    );
    fs::remove_file(repo.path.join("local.tmp"))?;
    git(
        &repo.path,
        &[
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.org",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "--allow-empty",
            "-qm",
            "unpublished",
        ],
    );
    assert!(
        b.detach_repository("demo", "one", "app", true, false)
            .is_err()
    );
    assert_eq!(b.task_repositories("demo", "one")?.len(), 1);
    git(&repo.path, &["reset", "--soft", "HEAD~1"]);
    let clean = b.detach_repository("demo", "one", "app", true, false)?;
    assert_eq!(clean.name, "app");
    assert!(!repo.path.exists());
    assert_eq!(fs::read_dir(root.path().join("recovery"))?.count(), 1);
    assert!(b.task_repositories("demo", "one")?.is_empty());
    Ok(())
}

#[test]
fn local_clones_share_upstream_order_without_collapsing_other_repos() -> Result<()> {
    let root = tempfile::tempdir()?;
    let b = tracker(root.path())?;
    let mut paths = vec![];
    for (i, url) in [
        "https://example.org/team/app.git",
        "git@example.org:team/app.git",
        "https://example.org/team/api",
    ]
    .iter()
    .enumerate()
    {
        let src = root.path().join(format!("source{i}"));
        source(&src);
        git(&src, &["remote", "add", "origin", url]);
        paths.push(
            b.attach_repository("demo", "one", &format!("repo{i}"), Some(&src))?
                .order_path,
        );
    }
    assert_eq!(paths[0], paths[1]);
    assert_ne!(paths[1], paths[2]);
    Ok(())
}

#[test]
fn git_links_clone_register_and_retry_without_network() -> Result<()> {
    let t = tempfile::tempdir()?;
    let b = tracker(&t.path().join("workspace"))?;
    let origin = t.path().join("local origin");
    let url = "https://example.invalid/team/My_App.test.git";
    let attach = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_agentspaces"))
            .arg("--workspace")
            .arg(b.root())
            .args(["task", "attach", "demo"])
            .args(args)
            .env("GIT_CONFIG_COUNT", "1")
            .env(
                "GIT_CONFIG_KEY_0",
                format!(
                    "url.{}.insteadOf",
                    origin.to_string_lossy().replace('\\', "/")
                ),
            )
            .env("GIT_CONFIG_VALUE_0", args[1])
            .output()
            .unwrap()
    };
    assert!(!attach(&["one", url]).status.success());
    assert!(b.task_repositories("demo", "one")?.is_empty());
    source(&origin);
    let result = attach(&["one", url]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let app = b.select_checkout("demo", "one", None)?.unwrap();
    assert!(app.ends_with("my-app-test"));
    assert_eq!(fs::read_to_string(app.join("README.md"))?, "committed");
    assert!(
        !attach(&["one", url, "--name", "different"])
            .status
            .success()
    );
    let ssh = attach(&[
        "two",
        "git@example.invalid:team/My_App.test.git",
        "--name",
        "alias",
    ]);
    assert!(
        ssh.status.success(),
        "{}",
        String::from_utf8_lossy(&ssh.stderr)
    );
    assert_eq!(
        b.task_repositories("demo", "one")?[0].order_path,
        b.task_repositories("demo", "two")?[0].order_path
    );
    assert!(!attach(&["plan", url]).status.success());
    for bad in [
        "https://token@example.invalid/a.git",
        "https://example.invalid/a?token",
        "file:///tmp/foo",
        "ssh://git@-bad/foo",
    ] {
        let result = attach(&["two", bad]);
        assert!(!result.status.success());
        assert!(!String::from_utf8_lossy(&result.stderr).contains("token"));
    }
    Ok(())
}

#[test]
fn order_inventory_crosses_task_scope_and_reuses_only_unchanged_sources() -> Result<()> {
    let d = tempfile::tempdir()?;
    let src = d.path().join("app");
    source(&src);
    let commit = |dir: &Path| {
        git(dir, &["add", "."]);
        git(
            dir,
            &[
                "-c",
                "user.name=test",
                "-c",
                "user.email=test@example.com",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-qm",
                "change",
            ],
        );
    };
    for path in [
        "src/pay/entry.rs",
        "src/auth/guard.rs",
        "src/pay/other.rs",
        "tests/my test.rs",
        "Cargo.toml",
    ] {
        let file = src.join(path);
        fs::create_dir_all(file.parent().unwrap())?;
        fs::write(file, format!("// {path}\nsecond line\n"))?;
    }
    commit(&src);
    let b = tracker(&d.path().join("workspace"))?;
    let one = b.attach_repository("demo", "one", "app", Some(&src))?;
    let other = b.attach_repository("demo", "two", "other", Some(&src))?;
    assert_eq!(one.order_review.as_ref().unwrap()["tracked"], 6);
    assert_eq!(other.order_review.as_ref().unwrap()["cached"], true);
    let scan = || b.order_scan("demo", "one", "app", 0);
    let check = || b.order_check("demo", "one", "app");
    let read = |p: &str| b.order_read("demo", "one", "app", p, None);
    let register = |task: &str| {
        b.register_agent(RegisterAgent {
            space: "demo".into(),
            task: task.into(),
            role: None,
            parent_agent_id: None,
            provider: None,
            surface: None,
            native_session_ref: None,
            registration_key: uuid::Uuid::new_v4().to_string(),
            resume_agent_id: None,
            previous_run_key: None,
            activity: "Inspect evidence".into(),
        })
    };
    let before = scan()?;
    assert_eq!(before["missing_groups"], 4);
    fs::write(one.path.join("src/pay/entry.rs"), "uncommitted")?;
    assert!(read("../outside:1-1").is_err());
    assert!(read("src/pay/entry.rs:1-3").is_err());
    let first = read("src/pay/entry.rs:1-1")?;
    assert_eq!(first["lines"][0], "// src/pay/entry.rs");
    let citation = first["citation"].as_str().unwrap();
    let rules = format!(
        "---\nid: order-app\ntype: order\nformat: layered-v2\nowner: test\ncreated: 2026-12-18\nrevision: 1\nstatus: approved\nlinks: order-evidence.sqlite3\n---\n# Rules\n## Language\n- L1 | rust | function | .\n  Require: prefer Result\n  Avoid: panic\n  Evidence: {citation}\n  Check: cargo test\n## Framework\n- N/A | no framework\n## Repository\n- R1 | payments | flow | src/pay/\n  Require: reuse entry\n  Avoid: direct calls\n  Evidence: {citation}\n  Check: exercise entry\n## Observations\n"
    );
    let path = one.order_path.as_ref().unwrap();
    fs::write(
        path,
        "---\ntype: order\nrevision: 1\nstatus: approved\n---\n# Legacy",
    )?;
    let legacy = register("one")?;
    assert_eq!(
        legacy.repositories[0].order_review.as_ref().unwrap()["status"],
        "legacy_unverified"
    );
    assert!(legacy.repositories[0].order_path.is_none());
    assert_eq!(legacy.order_actions[0]["order_ready"], false);
    fs::write(path, &rules)?;
    assert!(check().unwrap_err().to_string().contains("unsampled"));
    assert!(register("one")?.repositories[0].order_path.is_none());
    read("src/auth/guard.rs:1-2")?;
    read("tests/my test.rs:1-2")?;
    read("Cargo.toml:1-2")?;
    let summary = scan()?;
    assert_eq!(summary["files_served"], 4);
    assert_eq!(summary["reads"].as_array().unwrap().len(), 4);
    assert_eq!(summary["reads"][0]["current"], true);
    assert_eq!(check()?["verified_rules"], 2);
    assert_eq!(
        scan()?["last_check_for_commit"]["citations"]["R1"],
        citation
    );
    assert!(register("two")?.repositories[0].order_path.is_some());
    let scoped=rules.replace("- N/A | no framework",&format!("- F1 | axum | function | src/pay/\n  Require: typed extractor\n  Avoid: global state\n  Evidence: {citation}\n  Check: send request"));
    let resolve = |p: &str| b.order_for("demo", "one", "app", p, false);
    for (from, to) in [
        ("rust | function", "rust | folder"),
        ("rust | function", "typescript | function"),
        ("axum | function", "axum | architecture"),
        ("payments | flow", "payments | expression"),
        ("flow | src/pay/", "flow | src/auth/"),
        ("axum | function | src/pay/", "axum | file | src/pay/"),
        ("F1 |", "L2 |"),
        ("src/pay/\n  Require:", "../\n  Require:"),
    ] {
        let invalid = scoped.replace(from, to);
        assert_ne!(invalid, scoped);
        fs::write(path, invalid)?;
        assert!(check().is_err(), "accepted {to}");
    }
    fs::write(path, scoped.replace("status: approved", "status: draft"))?;
    assert!(resolve("src/pay/new.rs").is_err());
    let preview = b.order_for("demo", "one", "app", "src/pay/new.rs", true)?;
    assert_eq!(preview["layers"]["framework"][0]["id"], "F1");
    assert!(preview["approved_revision"].is_null());
    fs::write(path, &scoped)?;
    let current = || b.agent_workflow(&legacy.agent_id);
    let ready = current()?;
    assert_eq!(ready["order_actions"][0]["order_ready"], true);
    assert_eq!(ready["order_actions"][0]["action"], "apply_approved");
    let result = resolve("src/pay/new.rs")?;
    for (layer, id) in [
        ("language", "L1"),
        ("framework", "F1"),
        ("repository", "R1"),
    ] {
        assert_eq!(result["layers"][layer][0]["id"], id);
    }
    assert_eq!(
        register("two")?.repositories[0]
            .order_review
            .as_ref()
            .unwrap()["layers"],
        result["layers"]
    );
    let other = resolve("src/payment/guard.rs")?;
    assert_eq!(other["layers"]["language"][0]["id"], "L1");
    assert_eq!(other["layers"]["framework"], serde_json::json!([]));
    assert_eq!(other["layers"]["repository"], serde_json::json!([]));
    assert_eq!(
        resolve("src/auth/login.ts")?["layers"]["language"],
        serde_json::json!([])
    );
    assert!(resolve("../entry.rs").is_err());
    fs::write(path, rules.replace(":1-1@", ":1-2@"))?;
    assert!(
        check()
            .unwrap_err()
            .to_string()
            .contains("missing order-read")
    );
    fs::write(path, &rules)?;
    let entry = one.path.join("src/pay/entry.rs");
    let old_reads = scan()?["reads"].as_array().unwrap().len();
    let old_digest = first["range_sha256"].as_str().unwrap();
    assert_eq!(old_digest.len(), 64);
    // Emulate an existing database containing reads from before range hashing.
    let evidence_path = scan()?["evidence"].as_str().unwrap().to_owned();
    rusqlite::Connection::open(&evidence_path)?.execute_batch("DROP TABLE range_hashes")?;
    fs::write(&entry, "// src/pay/entry.rs\nunrelated helper\n")?;
    commit(&one.path);
    assert_eq!(current()?["order_actions"][0]["order_ready"], true);
    let checked = check()?;
    assert_eq!(checked["reused_rules"].as_array().unwrap().len(), 2);
    assert_eq!(checked["reused_rules"][0]["range_sha256"], old_digest);
    let reused = scan()?;
    assert_eq!(reused["missing_groups"], 0);
    assert_eq!(reused["files_served"], 3);
    assert_eq!(reused["reused_samples"][0]["path"], "src/pay/entry.rs");
    assert_eq!(reused["reads"].as_array().unwrap().len(), old_reads);
    assert_eq!(fs::read_to_string(path)?, rules);
    assert_eq!(resolve("src/pay/new.rs")?["matched_rules"], 2);
    // A line inserted before the sample changes its location but not its contents.
    fs::write(
        &entry,
        "// inserted\n// src/pay/entry.rs\nunrelated helper\n",
    )?;
    commit(&one.path);
    assert_eq!(check()?["reused_rules"][0]["current_start"], 2);
    assert_eq!(scan()?["reused_samples"][0]["current_end"], 2);
    assert_eq!(fs::read_to_string(path)?, rules);
    fs::write(&entry, "uncommitted")?;
    commit(&one.path);
    let stale = current()?;
    assert_eq!(stale["order_actions"][0]["order_ready"], false);
    assert_eq!(stale["order_actions"][0]["action"], "review_required");
    assert!(
        stale["order_actions"][0]["next_step"]
            .as_str()
            .unwrap()
            .contains("scoped evidence first")
    );
    assert_eq!(scan()?["files_served"], 3);
    assert!(
        check()
            .unwrap_err()
            .to_string()
            .contains("evidence changed")
    );
    assert_eq!(b.order_check("demo", "two", "other")?["verified_rules"], 2);
    Ok(())
}

#[test]
fn repo_first_assigns_one_writer_across_tasks_and_preserves_existing_drafts() -> Result<()> {
    let d = tempfile::tempdir()?;
    let src = d.path().join("repo");
    source(&src);
    let b = tracker(&d.path().join("workspace"))?;
    let one = b.attach_repository("demo", "one", "app", Some(&src))?;
    let path = one.order_path.unwrap();
    assert!(!path.exists());
    b.attach_repository("demo", "two", "alias", Some(&src))?;
    let req = |task: &str, role: &str| RegisterAgent {
        space: "demo".into(),
        task: task.into(),
        role: Some(role.into()),
        parent_agent_id: None,
        provider: None,
        surface: None,
        native_session_ref: None,
        registration_key: uuid::Uuid::new_v4().to_string(),
        resume_agent_id: None,
        previous_run_key: None,
        activity: "Plan change".into(),
    };
    let reviewer = b.register_agent(req("one", "reviewer"))?;
    assert_eq!(reviewer.order_actions[0]["action"], "await_author");
    assert!(!path.exists());
    let mut child = req("one", "developer");
    child.parent_agent_id = Some(reviewer.agent_id);
    assert_eq!(
        b.register_agent(child)?.order_actions[0]["action"],
        "await_author"
    );
    let planner = b.register_agent(req("two", "planner"))?;
    assert_eq!(planner.order_actions[0]["action"], "author_draft");
    let next = planner.order_actions[0]["next_step"].as_str().unwrap();
    assert!(next.contains("order-read") && next.contains("request review once"));
    assert!(next.contains("order-for --draft") && !next.contains("order-check"));
    assert!(next.contains("Read-only discovery") && next.contains("Before code"));
    assert!(planner.repositories[0].order_path.is_none());
    let original = fs::read(&path)?;
    let other = b.register_agent(req("one", "developer"))?;
    assert_eq!(other.order_actions[0]["action"], "coordinate");
    assert_eq!(other.order_actions[0]["order_ready"], false);
    assert_eq!(other.order_actions[0]["author_agent"], planner.agent_id);
    assert!(
        other.order_actions[0]["next_step"]
            .as_str()
            .unwrap()
            .contains("wait")
    );
    assert_eq!(fs::read(&path)?, original);
    fs::write(&path, "# Prior manual draft")?;
    assert_eq!(
        b.agent_workflow(&other.agent_id)?["order_actions"][0]["action"],
        "preserve_existing"
    );
    assert_eq!(fs::read_to_string(path)?, "# Prior manual draft");
    Ok(())
}
