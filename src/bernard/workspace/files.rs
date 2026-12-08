use std::{
    fs::{self, Metadata, OpenOptions},
    io::{ErrorKind, Write},
    path::Path,
};

use anyhow::{Context, Result, ensure};
use uuid::Uuid;

pub(crate) fn directory(root: &Path, path: &Path, create: bool) -> Result<()> {
    if create {
        match fs::create_dir(path) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => {
                return Err(error).with_context(|| format!("create directory {}", path.display()));
            }
        }
    }
    let metadata =
        fs::symlink_metadata(path).with_context(|| format!("read directory {}", path.display()))?;
    ensure!(
        metadata.is_dir() && !is_link(&metadata),
        "expected ordinary directory at {}",
        path.display()
    );
    let canonical = path.canonicalize()?;
    ensure!(
        canonical.starts_with(root),
        "directory lies outside workspace: {}",
        path.display()
    );
    Ok(())
}

pub(crate) fn ordinary_file(root: &Path, path: &Path, missing_ok: bool) -> Result<()> {
    let parent = path.parent().context("file has no parent directory")?;
    directory(root, parent, false)?;
    match fs::symlink_metadata(path) {
        Ok(metadata) => ensure!(
            metadata.is_file() && !is_link(&metadata),
            "expected ordinary file at {}",
            path.display()
        ),
        Err(error) if missing_ok && error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error).with_context(|| format!("read file {}", path.display())),
    }
    Ok(())
}

pub(crate) fn create_empty(root: &Path, path: &Path) -> Result<()> {
    ordinary_file(root, path, true)?;
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(_) => Ok(()),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => ordinary_file(root, path, false),
        Err(error) => Err(error).with_context(|| format!("create file {}", path.display())),
    }
}

pub(crate) fn write_new(root: &Path, path: &Path, contents: &[u8]) -> Result<()> {
    ordinary_file(root, path, true)?;
    if path.is_file() {
        return Ok(());
    }
    let temporary = path.with_file_name(format!(".agentspaces-{}.tmp", Uuid::new_v4()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let written = file.write_all(contents);
    drop(file);
    // A hard link exposes the completed file and leaves an existing author file in place.
    let result = written.and_then(|()| fs::hard_link(&temporary, path));
    let cleanup = fs::remove_file(&temporary);
    match result {
        Ok(()) => Ok(cleanup?),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            cleanup?;
            ordinary_file(root, path, false)
        }
        Err(error) => Err(error).with_context(|| format!("publish file {}", path.display())),
    }
}

fn is_link(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}
