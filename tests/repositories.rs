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
