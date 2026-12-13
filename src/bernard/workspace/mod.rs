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

pub(crate) fn initialize(root: &Path) -> Result<()> {
    for name in ["instructions", "spaces", "skills", "learnings", "orders"] {
        files::directory(root, &root.join(name), true)?;
    }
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
    ] {
        files::write_new(root, &instructions.join(name), contents.as_bytes())?;
    }
    Ok(())
}
