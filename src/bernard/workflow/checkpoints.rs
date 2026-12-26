//! The agent owns the path hypothesis. Git supplies a separate observation.
use super::repositories::git;
use crate::{
    AgentRow, Bernard, Registration, Repository, order::rules::file_path, store, workspace::files,
};
use anyhow::{Result, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::Path,
};

pub(crate) type Paths = BTreeMap<String, BTreeSet<String>>;
type Tree = BTreeMap<String, String>;

fn output(repo: &Repository, args: &[&str]) -> Result<Vec<u8>> {
    let result = git(&repo.path)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_NO_LAZY_FETCH", "1")
        .args(args)
        .output()?;
    ensure!(
        result.status.success(),
        "Cannot inspect {} for changes with git {}",
        repo.name,
        args[0]
    );
    Ok(result.stdout)
}

fn digest(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

fn changed(repo: &Repository, base: &str) -> Result<Tree> {
    let mut names = BTreeSet::new();
    let root = repo.path.canonicalize()?;
    let commands = if base.is_empty() {
        vec![vec![
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
        ]]
    } else {
        vec![
            vec![
                "diff",
                "--no-ext-diff",
                "--no-textconv",
                "--no-renames",
                "--name-only",
                "-z",
                base,
                "--",
            ],
            vec![
                "diff",
                "--cached",
                "--no-renames",
                "--name-only",
                "-z",
                base,
                "--",
            ],
            vec!["ls-files", "--others", "--exclude-standard", "-z"],
        ]
    };
    for args in commands {
        let raw = output(repo, &args)?;
        for path in std::str::from_utf8(&raw)?
            .split('\0')
            .filter(|s| !s.is_empty())
        {
            file_path(path)?;
            names.insert(path.to_owned());
        }
    }
    let mut tree = Tree::new();
    for name in names {
        let path = repo.path.join(&name);
        let hash = if !path.try_exists()? && !path.is_symlink() {
            "deleted".to_owned()
        } else if path.is_symlink() {
            digest(&fs::read_link(&path)?.to_string_lossy())
        } else if path.is_dir() {
            "directory".to_owned()
        } else {
            ensure!(
                path.canonicalize()?.starts_with(&root) && path.is_file(),
                "Unsafe path in checkout"
            );
            let mut h = Sha256::new();
            std::io::copy(&mut fs::File::open(&path)?, &mut h)?;
            format!("{:x}", h.finalize())
        };
        tree.insert(name, hash);
    }
    Ok(tree)
}

fn baseline(repo: &Repository) -> Result<(String, String)> {
    let result = git(&repo.path)
        .args(["rev-parse", "--quiet", "--verify", "HEAD^{commit}"])
        .output()?;
    let head = if result.status.success() {
        String::from_utf8(result.stdout)?.trim().to_owned()
    } else {
        // An unborn branch still has a usable index and working tree.
        let branch = String::from_utf8(output(repo, &["symbolic-ref", "HEAD"])?)?;
        ensure!(
            git(&repo.path)
                .args(["show-ref", "--verify", "--quiet", branch.trim()])
                .status()?
                .code()
                == Some(1),
            "Cannot resolve HEAD"
        );
        String::new()
    };
    let dirty = serde_json::to_string(&changed(repo, &head)?)?;
    Ok((head, dirty))
}

pub(super) fn attach_baseline(db: &Connection, task: &str, repo: &Repository) -> Result<()> {
    let active: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM agents WHERE task_id=?1 AND current_run_id IS NOT NULL)",
        [task],
        |r| r.get(0),
    )?;
    if active {
        let (head, dirty) = baseline(repo)?;
        db.execute("INSERT OR REPLACE INTO run_baselines SELECT current_run_id,?1,?2,?3,?4 FROM agents WHERE task_id=?5 AND current_run_id IS NOT NULL",
            params![repo.name,repo.repo_key,head,dirty,task])?;
    }
    Ok(())
}

fn note(root: &Path, dir: &Path, name: &str) -> Result<String> {
    let path = dir.join(name);
    files::ordinary_file(root, &path, false)?;
    let mut bytes = Vec::new();
    fs::File::open(path)?.take(65537).read_to_end(&mut bytes)?;
    // The document validator reports invalid encoding or size separately.
    if bytes.len() > 65536 {
        return Ok(String::new());
    }
    Ok(String::from_utf8(bytes).unwrap_or_default())
}

// Only an explicit, unambiguous flow declaration opts into lightweight review.
fn lightweight_flow(assignment: &str) -> bool {
    let mut scopes = assignment
        .lines()
        .filter_map(|s| s.trim().strip_prefix("Scope:"));
    let flow = scopes
        .next()
        .and_then(|s| s.trim().split([' ', ',', ':', ';', '\t']).next());
    matches!(flow, Some("Quick" | "Bounded")) && scopes.next().is_none()
}

struct Scope {
    lightweight: bool,
    paths: Paths,
    problems: Vec<String>,
}
impl Scope {
    fn read(root: &Path, dir: &Path) -> Result<Self> {
        let assignment = note(root, dir, "ASSIGNMENT.md")?;
        let mut paths = Paths::new();
        let mut problems = Vec::new();
        for line in assignment
            .lines()
            .filter_map(|s| s.trim().strip_prefix("Path:"))
        {
            let Some((repo, path)) = line.trim().split_once(' ') else {
                problems.push("ASSIGNMENT.md needs Path: <repository> <relative-file>".into());
                continue;
            };
            let path = path.trim();
            if file_path(path).is_err() || path.split('/').any(|p| p.eq_ignore_ascii_case(".git")) {
                problems.push("ASSIGNMENT.md needs a repository-relative file path".into());
                continue;
            }
            paths
                .entry(repo.to_owned())
                .or_default()
                .insert(path.to_owned());
        }
        Ok(Self {
            lightweight: lightweight_flow(&assignment),
            paths,
            problems,
        })
    }
}

pub(super) struct Work {
    pub lightweight: bool,
    pub paths: Paths,
    pub changed: Paths,
    pub issues: Vec<String>,
}

impl Bernard {
    pub(super) fn start_baseline(&self, reg: &Registration) -> Result<()> {
        let mut db = store::connect(self.root())?;
        // Git may be slow or the checkout may be large. Do not hold the
        // workspace writer lock while preparing a registration baseline.
        let mut pending = Vec::new();
        for repo in &reg.repositories {
            if !db.query_row("SELECT EXISTS(SELECT 1 FROM run_baselines WHERE run_id=?1 AND repository=?2 AND repo_key=?3)",
                params![reg.run_id,repo.name,repo.repo_key],|r|r.get::<_,bool>(0))?{
                pending.push((repo,baseline(repo)?));
            }
        }
        let tx = store::write(&mut db)?;
        for (repo, (head, dirty)) in pending {
            tx.execute(
                "INSERT OR IGNORE INTO run_baselines VALUES(?1,?2,?3,?4,?5)",
                params![reg.run_id, repo.name, repo.repo_key, head, dirty],
            )?;
        }
        store::commit(tx)
    }

    pub(crate) fn declared_paths(&self, dir: &Path) -> Result<Paths> {
        Ok(Scope::read(self.root(), dir)?.paths)
    }

    pub(super) fn work_state(&self, db: &Connection, row: &AgentRow, dir: &Path) -> Result<Work> {
        let Scope {
            lightweight,
            paths: declared,
            problems: mut issues,
        } = Scope::read(self.root(), dir)?;
        let mut changes = Paths::new();
        let repos = self.task_repositories(&row.space_slug, &row.task_slug)?;
        for repo in declared.keys() {
            if !repos.iter().any(|r| &r.name == repo) {
                issues.push(format!(
                    "ASSIGNMENT.md references unattached repository {repo}"
                ));
            }
        }
        for repo in repos {
            let base=db.query_row("SELECT base_commit,dirty FROM run_baselines WHERE run_id=?1 AND repository=?2 AND repo_key=?3",
                params![row.run_id,repo.name,repo.repo_key],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?))).optional()?;
            let Some((head, dirty)) = base else {
                issues.push(format!(
                    "Re-register to establish a baseline for {}",
                    repo.name
                ));
                continue;
            };
            let original: Tree = serde_json::from_str(&dirty)?;
            let now = changed(&repo, &head)?;
            let paths: BTreeSet<_> = original
                .keys()
                .chain(now.keys())
                .filter(|path| original.get(*path) != now.get(*path))
                .cloned()
                .collect();
            if !paths.is_empty() {
                let outside = paths
                    .iter()
                    .filter(|p| !declared.get(&repo.name).is_some_and(|s| s.contains(*p)))
                    .take(5)
                    .cloned()
                    .collect::<Vec<_>>();
                if !outside.is_empty() {
                    issues.push(format!("ASSIGNMENT.md: review changes outside declared scope in {}: {}. Add Path: {} <file> for owned changes or isolate unrelated work.",repo.name,outside.join(", "),repo.name));
                }
                changes.insert(repo.name, paths);
            }
        }
        Ok(Work {
            lightweight,
            paths: declared,
            changed: changes,
            issues,
        })
    }
}
