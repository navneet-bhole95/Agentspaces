pub(crate) mod files;

use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::Result;

pub(crate) fn canonicalize_for_init(root: &Path) -> Result<PathBuf> {
    fs::create_dir_all(root)?;
    Ok(root.canonicalize()?)
}

fn entry(root: &Path, path: &Path, context: &str) -> Result<()> {
    let body = format!(
        "{}\n\n{}",
        context.trim_end(),
        include_str!("../../../templates/agent-start.md")
    );
    files::write_new(root, &path.join("AGENTS.md"), body.as_bytes())?;
    files::write_new(
        root,
        &path.join("CLAUDE.md"),
        include_bytes!("../../../templates/claude-entry.md"),
    )
}

pub(crate) fn task_entry(root: &Path, path: &Path, space: &str, task: &str) -> Result<()> {
    let body = include_str!("../../../templates/task-agents.md")
        .replace("{space}", space)
        .replace("{task}", task);
    entry(root, path, &body)
}

pub(crate) fn space_entry(root: &Path, path: &Path, space: &str) -> Result<()> {
    let body = include_str!("../../../templates/space-agents.md").replace("{space}", space);
    entry(root, path, &body)
}

fn backfill_tasks(root: &Path) -> Result<()> {
    use crate::workflow::projects::validate_slug;
    let db = crate::store::connect(root)?;
    let mut active =
        db.prepare("SELECT slug FROM spaces WHERE ready_at IS NOT NULL AND archived_at IS NULL")?;
    for row in active.query_map([], |r| r.get::<_, String>(0))? {
        let slug = row?;
        validate_slug(&slug)?;
        let path = root.join("spaces").join(&slug);
        files::directory(root, &path, false)?;
        space_entry(root, &path, &slug)?;
    }
    let mut q=db.prepare("SELECT s.slug,t.slug FROM tasks t JOIN spaces s ON s.id=t.space_id WHERE t.ready_at IS NOT NULL AND t.archived_at IS NULL AND s.archived_at IS NULL")?;
    let mut rows = q.query([])?;
    while let Some(row) = rows.next()? {
        let space: String = row.get(0)?;
        let task: String = row.get(1)?;
        validate_slug(&space)?;
        validate_slug(&task)?;
        let mut path = root.join("spaces");
        for part in [&space[..], "tasks", &task[..]] {
            path.push(part);
            files::directory(root, &path, false)?;
        }
        task_entry(root, &path, &space, &task)?;
    }
    Ok(())
}

/// Share optional document prompts without creating empty artifacts per Task.
pub(crate) fn document_templates(root: &Path) -> Result<PathBuf> {
    let dir = root.join("instructions").join("templates");
    files::directory(root, &dir, true)?;
    for (name, body) in [
        ("SPEC.md", include_str!("../../../templates/spec.md")),
        ("PLAN.md", include_str!("../../../templates/plan.md")),
        (
            "EVIDENCE.md",
            include_str!("../../../templates/evidence.md"),
        ),
        (
            "FINDINGS.md",
            include_str!("../../../templates/findings.md"),
        ),
        ("FLOWS.md", include_str!("../../../templates/flows.md")),
        ("HANDOFF.md", include_str!("../../../templates/handoff.md")),
        (
            "AMENDMENT.md",
            include_str!("../../../templates/amendment.md"),
        ),
        (
            "PRODUCT.md",
            include_str!("../../../templates/space-docs/product/PRODUCT.md"),
        ),
        (
            "DECISIONS.md",
            include_str!("../../../templates/space-docs/product/DECISIONS.md"),
        ),
        (
            "ARCHITECTURE.md",
            include_str!("../../../templates/space-docs/engineering/ARCHITECTURE.md"),
        ),
    ] {
        files::write_new(root, &dir.join(name), body.as_bytes())?;
    }
    Ok(dir)
}

pub(crate) fn initialize(root: &Path) -> Result<()> {
    for name in ["instructions", "spaces", "skills", "learnings", "orders"] {
        files::directory(root, &root.join(name), true)?;
    }
    document_templates(root)?;
    backfill_tasks(root)?;
    // One copy per workspace. No generated files in attached repositories.
    entry(
        root,
        root,
        include_str!("../../../templates/workspace-agents.md"),
    )?;
    let instructions = root.join("instructions");
    for (name, contents) in [
        ("QA.md", include_str!("../../../instructions/QA.md")),
        ("PACT.md", include_str!("../../../instructions/PACT.md")),
        (
            "ENGINEERING.md",
            include_str!("../../../instructions/ENGINEERING.md"),
        ),
        (
            "DEVELOPER.md",
            include_str!("../../../instructions/DEVELOPER.md"),
        ),
        (
            "PLANNER.md",
            include_str!("../../../instructions/PLANNER.md"),
        ),
        (
            "REVIEWER.md",
            include_str!("../../../instructions/REVIEWER.md"),
        ),
        (
            "WORKFLOW.md",
            include_str!("../../../instructions/WORKFLOW.md"),
        ),
        ("DOCS.md", include_str!("../../../instructions/DOCS.md")),
        (
            "ORDER-LIFECYCLE.md",
            include_str!("../../../instructions/ORDER-LIFECYCLE.md"),
        ),
    ] {
        files::write_new(root, &instructions.join(name), contents.as_bytes())?;
    }
    Ok(())
}
