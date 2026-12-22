use super::projects::{resolve_space, resolve_task, validate_slug};
use crate::{Bernard, Repository, model::now, store, workspace::files};
use anyhow::{Context, Result, ensure};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

// Git for Windows and some client CLIs do not accept verbatim drive paths.
fn client_path(p: &Path) -> PathBuf {
    #[cfg(windows)]
    if let Some(s) = p.to_str().and_then(|s| s.strip_prefix(r"\\?\"))
        && s.as_bytes().get(1) == Some(&b':')
    {
        return PathBuf::from(s);
    }
    p.to_path_buf()
}

pub(crate) fn git(dir: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_COMMON_DIR")
        .env("GIT_TERMINAL_PROMPT", "0");
    cmd
}

fn checkout(path: &Path) -> Result<()> {
    let result = git(path)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .context("Run Git to check the checkout")?;
    ensure!(
        result.status.success()
            && Path::new(std::str::from_utf8(&result.stdout)?.trim_end()).canonicalize()?
                == path.canonicalize()?,
        "Expected the root of a Git checkout at {}",
        path.display()
    );
    Ok(())
}

fn remote_location(url: &str) -> String {
    let host_path = url.split_once("://").map_or(url, |(_, tail)| tail);
    let host_path = host_path.rsplit('@').next().unwrap_or_default();
    let host_path = host_path
        .split(['?', '#'])
        .next()
        .unwrap_or_default()
        .trim_end_matches('/')
        .trim_end_matches(".git");
    if let Some((host, repo)) = host_path.split_once(['/', ':']) {
        format!("{}/{}", host.to_ascii_lowercase(), repo)
    } else {
        host_path.to_owned()
    }
}

// Only network Git transports. Reject credentials before Git can persist them in .git/config.
fn parse_remote(url: &str) -> Result<String> {
    ensure!(
        !url.chars().any(|c| c.is_control() || c.is_whitespace())
            && !url.contains(['?', '#', '\\']),
        "Use a clean Git clone URL without query parameters, fragments or spaces"
    );
    let (host, path) = if let Some(rest) = url.strip_prefix("https://") {
        rest.split_once('/')
    } else if let Some(rest) = url.strip_prefix("ssh://") {
        rest.strip_prefix("git@").unwrap_or(rest).split_once('/')
    } else {
        url.strip_prefix("git@").and_then(|v| v.split_once(':'))
    }
    .context("Use an HTTPS or SSH Git clone URL such as https://github.com/org/project.git")?;
    let (hostname, port) = host
        .split_once(':')
        .map_or((host, None), |(h, p)| (h, Some(p)));
    ensure!(
        !hostname.is_empty()
            && !hostname.starts_with('-')
            && hostname
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b))
            && port.is_none_or(|p| p.parse::<u16>().is_ok()),
        "Invalid Git host. Use Git credentials or SSH keys instead of embedding credentials in the URL"
    );
    let path = path.trim_end_matches('/');
    ensure!(
        path.split('/').all(|part| !matches!(part, "" | "." | "..")),
        "Invalid repository path"
    );
    let leaf = path.rsplit('/').next().unwrap_or_default();
    let leaf = leaf.strip_suffix(".git").unwrap_or(leaf);
    Ok(leaf
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .to_ascii_lowercase())
}

// Never persist a raw remote URL in the tracker database.

fn identity(path: &Path) -> Result<String> {
    checkout(path)?;
    let origin = git(path)
        .args(["config", "--get", "remote.origin.url"])
        .output()?;
    let location = if origin.status.success() {
        let url = std::str::from_utf8(&origin.stdout)?.trim();
        ensure!(!url.is_empty(), "Empty origin URL");
        let local = path.join(url);
        if !url.contains("://") && local.is_dir() {
            local.canonicalize()?.to_string_lossy().into_owned()
        } else {
            remote_location(url)
        }
    } else {
        ensure!(origin.status.code() == Some(1), "Cannot read origin");
        let common = git(path).args(["rev-parse", "--git-common-dir"]).output()?;
        ensure!(common.status.success(), "Cannot locate Git repository");
        path.join(std::str::from_utf8(&common.stdout)?.trim_end())
            .canonicalize()?
            .to_string_lossy()
            .into_owned()
    };
    Ok(format!("{:x}", Sha256::digest(location.as_bytes())))
}

// Deliberately narrow front matter. Ambiguous approval or revision fails closed.
pub(super) fn approved_revision(root: &Path, path: &Path) -> Result<Option<u64>> {
    files::ordinary_file(root, path, true)?;
    if !path.try_exists()? {
        return Ok(None);
    }
    let body = std::fs::read_to_string(path)?;
    let mut lines = body.trim_start_matches('\u{feff}').lines();
    if lines.next() != Some("---") {
        return Ok(None);
    }
    let mut fields = std::collections::HashMap::new();
    for line in lines.by_ref() {
        if line == "---" {
            if fields.get("type") != Some(&"order")
                || fields.get("status") != Some(&"approved")
                || !lines.any(|l| !l.trim().is_empty())
            {
                return Ok(None);
            }
            return Ok(fields
                .get("revision")
                .and_then(|v| v.parse::<u64>().ok())
                .filter(|v| *v > 0));
        }
        if line.trim().is_empty() {
            continue;
        }
        let Some((k, v)) = line.split_once(':') else {
            return Ok(None);
        };
        if fields.insert(k.trim(), v.trim()).is_some() {
            return Ok(None);
        }
    }
    Ok(None)
}

impl Bernard {
    fn repository(&self, name: String, repo_key: String, path: PathBuf) -> Result<Repository> {
        let orders = self.root().join("orders");
        files::directory(self.root(), &orders, true)?;
        // A --from clone points to a local folder. Use its source's normalized
        // upstream identity when recorded, without changing the attachment key.
        let mut key = repo_key.clone();
        if path.is_dir() && files::directory(self.root(), &path, false).is_ok() {
            let setting = git(&path)
                .args(["config", "--local", "--get", "agentspaces.orderkey"])
                .output()?;
            if setting.status.success() {
                let candidate = std::str::from_utf8(&setting.stdout)?.trim();
                ensure!(
                    candidate.len() == 64 && candidate.bytes().all(|b| b.is_ascii_hexdigit()),
                    "Invalid Order key"
                );
                key = candidate.to_owned();
            }
        }
        ensure!(
            key.len() == 64 && key.bytes().all(|b| b.is_ascii_hexdigit()),
            "Invalid repository identity"
        );
        let dir = orders.join(key);
        files::directory(self.root(), &dir, true)?;
        let file = dir.join("ORDER.md");
        let revision = approved_revision(self.root(), &file)?;
        Ok(Repository {
            name,
            repo_key,
            path: client_path(&path),
            order_path: Some(client_path(&file)),
            approved_revision: revision,
            order_review: None,
        })
    }

    fn repo_dir(&self, space: &str, task: &str, create: bool) -> Result<PathBuf> {
        validate_slug(space)?;
        validate_slug(task)?;
        let mut dir = self.root().to_owned();
        for part in ["spaces", space, "tasks", task] {
            dir.push(part);
            files::directory(self.root(), &dir, false)?;
        }
        dir.push("repos");
        files::directory(self.root(), &dir, create)?;
        Ok(dir)
    }

    /// A network failure never leaves an attachment or a partial checkout at the final name.
    pub fn attach_remote(
        &self,
        space: &str,
        task: &str,
        url: &str,
        alias: Option<&str>,
    ) -> Result<Repository> {
        let inferred = parse_remote(url)?;
        let name = alias.unwrap_or(&inferred);
        validate_slug(name).context("Use --name with a short lowercase repository name")?;
        let mut conn = store::connect(self.root())?;
        let space = resolve_space(&conn, space)?;
        let task = resolve_task(&conn, &space, task)?;
        ensure!(
            task.kind == "delivery",
            "Discovery Tasks do not have repositories"
        );
        let dir = self.repo_dir(&space.slug, &task.slug, true)?;
        let path = client_path(&dir.join(name));
        let key = format!("{:x}", Sha256::digest(remote_location(url).as_bytes()));
        let exists = |db: &rusqlite::Connection| -> Result<bool> {
            Ok(db.query_row("SELECT EXISTS(SELECT 1 FROM task_repositories WHERE task_id=?1 AND (name=?2 OR repo_key=?3))",params![task.id,name,key],|r|r.get(0))?)
        };
        ensure!(
            !exists(&conn)? && !path.try_exists()?,
            "Repository or name already in use. Check task repos or choose --name for another repository"
        );
        let stage = tempfile::Builder::new()
            .prefix(".clone-")
            .tempdir_in(&dir)?;
        let clone = client_path(stage.path()).join("checkout");
        let result = git(&client_path(stage.path()))
            .args(["clone", "--quiet", "--", url, "checkout"])
            .output()
            .context("Start Git to clone repository")?;
        ensure!(
            result.status.success(),
            "Git clone failed. Check the clone URL, network and Git credentials or SSH key, then retry"
        );
        ensure!(
            identity(&clone)? == key,
            "Cloned repository origin differs from requested URL"
        );
        let mut repo = self.repository(name.into(), key.clone(), clone.clone())?;
        let tx = store::write(&mut conn)?;
        ensure!(
            !exists(&tx)? && !path.try_exists()?,
            "Repository or checkout was attached during clone"
        );
        store::sql(tx.execute(
            "INSERT INTO task_repositories(task_id,name,repo_key,attached_at) VALUES(?1,?2,?3,?4)",
            params![task.id, name, key, now()?],
        ))?;
        super::checkpoints::attach_baseline(&tx, &task.id, &repo)?;
        std::fs::rename(&clone, &path).context("Move completed clone to the Task checkout")?;
        if let Err(error) = store::commit(tx) {
            std::fs::rename(&path, &clone)
                .with_context(|| format!("Registration failed. Inspect {}", path.display()))?;
            return Err(error);
        }
        repo.path = path;
        self.index_attached(&repo);
        self.attach_order(&task.id, &mut repo);
        Ok(repo)
    }

    /// Adopt an existing Task checkout or make an isolated copy of a local HEAD.
    pub fn attach_repository(
        &self,
        space: &str,
        task: &str,
        name: &str,
        from: Option<&Path>,
    ) -> Result<Repository> {
        validate_slug(name)?;
        let mut conn = store::connect(self.root())?;
        let space = resolve_space(&conn, space)?;
        let task = resolve_task(&conn, &space, task)?;
        ensure!(
            task.kind == "delivery",
            "Discovery Tasks do not have repositories"
        );
        let dir = self.repo_dir(&space.slug, &task.slug, true)?;
        let path = dir.join(name);
        if let Some(source) = from {
            let source = client_path(&source.canonicalize()?);
            checkout(&source)?;
            let upstream = git(&source)
                .args(["config", "--get", "remote.origin.url"])
                .output()?;
            let order_key = if upstream.status.success() {
                Some(identity(&source)?)
            } else {
                None
            };
            let key = format!(
                "{:x}",
                Sha256::digest(source.canonicalize()?.to_string_lossy().as_bytes())
            );
            let duplicate:bool=conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM task_repositories WHERE task_id=?1 AND (name=?2 OR repo_key=?3))",
                params![task.id,name,key],|r|r.get(0))?;
            ensure!(
                !duplicate,
                "This name or source is already attached. Use task repos to see the registered paths"
            );
            ensure!(
                !path.try_exists()?,
                "Destination already exists. Omit --from to attach an existing checkout"
            );
            ensure!(
                !dir.starts_with(source.canonicalize()?),
                "Cannot clone inside the source checkout"
            );
            let result = git(&dir)
                .args([
                    "clone",
                    "--no-hardlinks",
                    "--single-branch",
                    "--no-tags",
                    "--",
                ])
                .arg(&source)
                .arg(name)
                .output()?;
            ensure!(
                result.status.success(),
                "Could not clone the local checkout. Inspect {} before retrying",
                path.display()
            );
            if let Some(key) = order_key {
                ensure!(
                    git(&client_path(&path))
                        .args(["config", "--local", "agentspaces.orderkey", &key])
                        .output()?
                        .status
                        .success(),
                    "Cannot save upstream Order identity"
                );
            }
        }
        files::directory(self.root(), &path, false)?;
        let path = client_path(&path);
        let repo_key = identity(&path)?;
        let mut repo = self.repository(name.into(), repo_key.clone(), path)?;
        let tx = store::write(&mut conn)?;
        let existing: Option<(String, String)> = {
            let mut q=tx.prepare("SELECT name,repo_key FROM task_repositories WHERE task_id=?1 AND (name=?2 OR repo_key=?3)")?;
            q.query_map(params![task.id, name, repo_key], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })?
            .next()
            .transpose()?
        };
        if let Some((old_name, old_key)) = existing {
            ensure!(
                old_name == name && old_key == repo_key,
                "Repository name or identity already in use for this Task"
            );
        } else {
            tx.execute("INSERT INTO task_repositories(task_id,name,repo_key,attached_at) VALUES(?1,?2,?3,?4)",params![task.id,name,repo_key,now()?])?;
            super::checkpoints::attach_baseline(&tx, &task.id, &repo)?;
        }
        store::commit(tx)?;
        self.index_attached(&repo);
        self.attach_order(&task.id, &mut repo);
        Ok(repo)
    }

    /// Safely remove a repository registration from this Task. Uncommitted
    /// work in the checkout blocks detachment unless forced; `delete` also
    /// moves clean checkouts to recovery before committing the change.
    pub fn detach_repository(
        &self,
        space: &str,
        task: &str,
        name: &str,
        delete: bool,
        force: bool,
    ) -> Result<Repository> {
        validate_slug(name)?;
        let mut conn = store::connect(self.root())?;
        let space = resolve_space(&conn, space)?;
        let task = resolve_task(&conn, &space, task)?;
        let row: Option<(String, String)> = store::sql(
            conn.query_row(
                "SELECT name,repo_key FROM task_repositories WHERE task_id=?1 AND name=?2",
                params![task.id, name],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional(),
        )?;
        let (name, repo_key) =
            row.with_context(|| format!("No repository named {name} is attached to this Task"))?;
        let dir = self.repo_dir(&space.slug, &task.slug, false)?;
        let path = dir.join(&name);
        // --force bypasses checks only for metadata removal so a replaced
        // folder can still be detached by its owner.
        let repo = self.repository(name.clone(), repo_key.clone(), path.clone())?;
        let present = path.try_exists()?;
        if present && (!force || delete) {
            files::directory(self.root(), &path, false)?;
            ensure!(
                identity(&client_path(&path))? == repo_key,
                "Checkout identity changed"
            );
            let checkout_path = path.canonicalize()?;
            checkout(&checkout_path)?;
            if delete {
                files::directory(self.root(), &path.join(".git"), false)?;
                let unpublished = git(&checkout_path)
                    .args([
                        "rev-list",
                        "--max-count=1",
                        "HEAD",
                        "--branches",
                        "--tags",
                        "--not",
                        "--remotes",
                    ])
                    .output()?;
                ensure!(
                    unpublished.status.success() && unpublished.stdout.is_empty(),
                    "Unpublished commits or unverifiable history. Keep the checkout or publish your work first"
                );
                for args in [
                    &["stash", "list"][..],
                    &["ls-files", "--others", "--ignored", "--exclude-standard"],
                ] {
                    let result = git(&checkout_path).args(args).output()?;
                    ensure!(
                        result.status.success() && result.stdout.is_empty(),
                        "Stashes or ignored files may contain local work. Detach without --delete"
                    );
                }
            }
            let status = git(&checkout_path)
                .args(["status", "--porcelain"])
                .output()?;
            ensure!(
                status.status.success(),
                "Could not inspect the checkout at {}",
                path.display()
            );
            ensure!(
                status.stdout.is_empty(),
                "Uncommitted work in {}. Preserve it or detach without deletion using --force",
                path.display()
            );
        }
        let tx = store::write(&mut conn)?;
        ensure!(
            store::sql(tx.execute(
                "DELETE FROM task_repositories WHERE task_id=?1 AND name=?2 AND repo_key=?3",
                params![task.id, name, repo_key],
            ))? == 1,
            "Attachment changed during detach"
        );
        if delete && present {
            let recovery = self.root().join("recovery");
            files::directory(self.root(), &recovery, true)?;
            let saved = recovery.join(format!("{}-{}", name, uuid::Uuid::new_v4()));
            std::fs::rename(&path, &saved)?;
            if let Err(err) = store::commit(tx) {
                std::fs::rename(&saved, &path)
                    .with_context(|| format!("Restore checkout from {}", saved.display()))?;
                return Err(err);
            }
            eprintln!("Checkout retained at {}", client_path(&saved).display());
        } else {
            store::commit(tx)?;
        }
        Ok(repo)
    }

    pub fn task_repositories(&self, space: &str, task: &str) -> Result<Vec<Repository>> {
        let conn = store::connect(self.root())?;
        let space = resolve_space(&conn, space)?;
        let task = resolve_task(&conn, &space, task)?;
        let mut q = conn.prepare(
            "SELECT name,repo_key FROM task_repositories WHERE task_id=?1 ORDER BY name",
        )?;
        let mut repos = Vec::new();
        for row in q.query_map([task.id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })? {
            let (name, repo_key) = row?;
            validate_slug(&name)?;
            let path = self.repo_dir(&space.slug, &task.slug, false)?.join(&name);
            files::directory(self.root(), &path, false)?;
            ensure!(
                identity(&client_path(&path))? == repo_key,
                "Checkout {name} no longer matches the registered repository"
            );
            repos.push(self.repository(name, repo_key, path)?);
        }
        Ok(repos)
    }

    pub fn select_checkout(
        &self,
        space: &str,
        task: &str,
        name: Option<&str>,
    ) -> Result<Option<PathBuf>> {
        let repos = self.task_repositories(space, task)?;
        if repos.is_empty() && name.is_none() {
            return Ok(None);
        }
        ensure!(
            name.is_some() || repos.len() == 1,
            "Multiple repositories attached. Select one with --repo"
        );
        let repo = repos
            .into_iter()
            .find(|r| name.is_none_or(|n| n == r.name))
            .context("No matching Task repository")?;
        Ok(Some(repo.path))
    }
}
