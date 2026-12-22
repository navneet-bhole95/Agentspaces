//! Local graph with a disposable syntax index and durable product knowledge. Facts describe syntax, not runtime behaviour.
pub(crate) mod extract;
mod flows;
mod retrieve;
pub use flows::{Flow, Step, Summary};
pub use retrieve::{Mode, Query};
enum Action<'a> {
    Refresh,
    Read(&'a Query),
    Record(&'a Flow, &'a str),
    Share(&'a str, i64, i64),
}
use crate::{Bernard, Repository, workflow::repositories::git, workspace::files};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{fs, path::Path, time::Duration};

const MAX_BYTES: u64 = 2 * 1024 * 1024;
const SCHEMA: &str = include_str!("schema.sql");

#[derive(Default, Serialize)]
pub struct Report {
    pub head: Option<String>,
    pub parsed: usize,
    pub reused: usize,
    pub unsupported: usize,
    pub skipped: usize,
    pub syntax_errors: usize,
    pub truncated: bool,
    pub facts: Vec<Hit>,
    pub pending_reviews: usize,
    pub flows: Vec<Summary>,
    pub more_flows: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<i64>,
    pub frontier_capped: bool,
}
#[derive(Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hit {
    pub path: String,
    pub line: usize,
    pub provider: String,
    pub kind: String,
    pub owner: String,
    pub name: String,
    #[serde(skip_serializing_if = "is_zero")]
    pub distance: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

fn database(root: &Path, repo: &Repository) -> Result<Connection> {
    // Use the same normalized upstream identity as Order, including local --from clones.
    let key = repo
        .order_path
        .as_deref()
        .and_then(Path::parent)
        .and_then(Path::file_name)
        .context("Missing upstream key")?;
    let graphs = root.join("graphs");
    files::directory(root, &graphs, true)?;
    let dir = graphs.join(key);
    files::directory(root, &dir, true)?;
    let path = dir.join("graph.sqlite3");
    for suffix in ["", "-wal", "-shm", "-journal"] {
        files::ordinary_file(root, &dir.join(format!("graph.sqlite3{suffix}")), true)?;
    }
    let db = Connection::open(path)?;
    db.busy_timeout(Duration::from_secs(10))?;
    db.execute_batch(SCHEMA)?;
    // Durable product knowledge survives deletion of the rebuildable file index.
    let knowledge = dir.join("knowledge.sqlite3");
    for suffix in ["", "-wal", "-shm", "-journal"] {
        files::ordinary_file(root, &dir.join(format!("knowledge.sqlite3{suffix}")), true)?;
    }
    db.execute(
        "ATTACH DATABASE ?1 AS knowledge",
        [knowledge.to_str().context("Invalid graph path")?],
    )?;
    db.execute_batch(include_str!("knowledge.sql"))?;
    Ok(db)
}

fn head(repo: &Repository) -> Result<Option<String>> {
    let output = git(&repo.path)
        .args(["rev-parse", "--verify", "HEAD"])
        .output()?;
    Ok(output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned()))
}

impl Bernard {
    pub fn repository_graph(
        &self,
        space: &str,
        task: &str,
        name: &str,
        search: &str,
        limit: usize,
    ) -> Result<Report> {
        let repo = self.graph_repo(space, task, name)?;
        self.lookup(
            &repo,
            &Query {
                mode: Mode::Raw,
                search: search.into(),
                limit,
                depth: 1,
                offset: 0,
            },
        )
    }
    fn graph_repo(&self, space: &str, task: &str, name: &str) -> Result<Repository> {
        self.task_repositories(space, task)?
            .into_iter()
            .find(|r| r.name == name)
            .context("Repository not attached to this Task")
    }
    fn lookup(&self, repo: &Repository, q: &Query) -> Result<Report> {
        q.validate()?;
        index(self.root(), repo, Action::Read(q))
    }
    pub fn query_graph(&self, space: &str, task: &str, name: &str, q: &Query) -> Result<Report> {
        self.lookup(&self.graph_repo(space, task, name)?, q)
    }
    pub(crate) fn record_flow(
        &self,
        agent: &crate::AgentRow,
        name: &str,
        flow: &Flow,
    ) -> Result<Report> {
        let repo = self.graph_repo(&agent.space_slug, &agent.task_slug, name)?;
        index(self.root(), &repo, Action::Record(flow, &agent.run_id))
    }
    pub fn share_flow(
        &self,
        space: &str,
        task: &str,
        repo: &str,
        id: &str,
        revision: i64,
        expected_shared: i64,
    ) -> Result<Report> {
        let repo = self.graph_repo(space, task, repo)?;
        index(
            self.root(),
            &repo,
            Action::Share(id, revision, expected_shared),
        )
    }
    pub(crate) fn check_flow_reviews(&self, agent: &crate::AgentRow) -> Result<()> {
        for repo in self.task_repositories(&agent.space_slug, &agent.task_slug)? {
            let result = index(self.root(), &repo, Action::Refresh)?;
            ensure!(
                result.pending_reviews == 0,
                "{} has {} product flows needing review. Query flows and revise or retire them before completion.",
                repo.name,
                result.pending_reviews
            );
        }
        Ok(())
    }
    pub fn planning_context(
        &self,
        registration: &crate::Registration,
        activity: &str,
    ) -> serde_json::Value {
        use serde_json::json;
        use std::io::Read;
        let mut brief = String::new();
        if let Ok(file) = fs::File::open(&registration.task_brief_path) {
            let mut bytes = vec![];
            if file.take(4096).read_to_end(&mut bytes).is_ok() {
                let text = String::from_utf8_lossy(&bytes);
                let objective = text.split_once("## Objective").map_or_else(
                    || {
                        text.lines()
                            .filter(|s| !s.trim().is_empty() && !s.starts_with('#'))
                            .take(3)
                            .collect::<Vec<_>>()
                            .join(" ")
                    },
                    |(_, x)| x.split("## ").next().unwrap_or("").to_owned(),
                );
                if !objective.trim().starts_with('<') {
                    brief = objective.trim().chars().take(420).collect();
                }
            }
        }
        let search = format!("{} {} {}", registration.task_title, activity, brief)
            .chars()
            .take(1024)
            .collect();
        let query = Query {
            mode: Mode::Plan,
            search,
            limit: 10,
            offset: 0,
            depth: 1,
        };
        let mut results = vec![];
        let available = self.task_repositories(&registration.space_slug, &registration.task_slug);
        let mut remaining = 7500usize;
        for repo in registration.repositories.iter().take(3) {
            let item = match available
                .as_ref()
                .ok()
                .and_then(|all| all.iter().find(|r| r.name == repo.name))
                .context("Repository unavailable")
                .and_then(|resolved| self.lookup(resolved, &query))
            {
                Ok(report) => {
                    // Show one bounded example. Only the agent selects the real entry point.
                    let example = report.facts.iter().find(|hit| !hit.name.trim().is_empty() && hit.name.len() <= 128)
                        .map(|hit| json!({"repository":repo.name,"mode":"impact","search":hit.name,"limit":5}));
                    json!({"repository":repo.name,"context":report,"example_graph_query":example})
                }
                Err(_) => json!({"repository":repo.name,"unavailable":true}),
            };
            let size = item.to_string().len();
            if size > remaining {
                break;
            }
            remaining -= size;
            results.push(item);
        }
        json!({"omitted_repositories":registration.repositories.len()-results.len(),"repositories":results})
    }

    pub(crate) fn index_attached(&self, repo: &Repository) {
        if let Err(err) = index(self.root(), repo, Action::Refresh) {
            eprintln!("Repository index incomplete for {}: {err:#}", repo.name);
        }
    }

    pub fn refresh_graphs(&self, space: &str, task: &str) -> Result<()> {
        for repo in self.task_repositories(space, task)? {
            self.index_attached(&repo);
        }
        Ok(())
    }
}

fn index(root: &Path, repo: &Repository, action: Action<'_>) -> Result<Report> {
    let mut db = database(root, repo)?;
    let mut registry = extract::Registry::new();
    let root_dir = repo.path.canonicalize()?;
    let view = root_dir
        .strip_prefix(root)?
        .to_str()
        .context("Non-UTF8 checkout")?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut report = Report {
        head: head(repo)?,
        ..Default::default()
    };
    let output = git(&repo.path)
        .args([
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
        ])
        .output()?;
    ensure!(output.status.success(), "Git file inventory failed");
    let version = registry.version();
    let mut seen = std::collections::BTreeSet::new();
    for raw in output.stdout.split(|&b| b == 0).filter(|p| !p.is_empty()) {
        let Ok(path) = std::str::from_utf8(raw) else {
            report.skipped += 1;
            continue;
        };
        if !seen.insert(path) {
            continue;
        }
        let ext = Path::new(path)
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        let Some(lang) = registry.language(ext) else {
            report.unsupported += 1;
            continue;
        };
        let full = root_dir.join(path);
        if !full.starts_with(&root_dir)
            || files::ordinary_file(&root_dir, &full, false).is_err()
            || fs::metadata(&full)?.len() > MAX_BYTES
        {
            report.skipped += 1;
            continue;
        }
        let bytes = fs::read(&full)?;
        if bytes.contains(&0) || std::str::from_utf8(&bytes).is_err() {
            report.skipped += 1;
            continue;
        }
        tx.prepare_cached("INSERT INTO fingerprints VALUES(?1,?2)")?
            .execute(params![path, format!("{:x}", Sha256::digest(&bytes))])?;
        let hash = format!(
            "{:x}",
            Sha256::new()
                .chain_update(version)
                .chain_update(lang)
                .chain_update(&bytes)
                .finalize()
        );
        let cached = tx
            .prepare_cached("SELECT syntax_error FROM blobs WHERE hash=?1")?
            .query_row([&hash], |r| r.get::<_, bool>(0))
            .optional()?;
        let error = if let Some(error) = cached {
            report.reused += 1;
            error
        } else {
            let (facts, error) = registry
                .parse(lang, &bytes)
                .with_context(|| format!("parse {path}"))?;
            tx.execute("INSERT INTO blobs VALUES(?1,?2)", params![hash, error])?;
            let mut insert = tx.prepare_cached("INSERT INTO facts VALUES(?1,?2,?3,?4,?5,?6)")?;
            for f in facts {
                insert.execute(params![hash, f.line, f.kind, f.owner, f.name, f.provider])?;
            }
            report.parsed += 1;
            error
        };
        report.syntax_errors += usize::from(error);
        tx.prepare_cached("INSERT INTO inventory VALUES(?1,?2)")?
            .execute(params![path, hash])?;
    }
    ensure!(
        report.head == head(repo)?,
        "HEAD changed during indexing. Retry."
    );
    tx.execute(
        "DELETE FROM paths WHERE checkout=?1 AND path NOT IN (SELECT path FROM inventory)",
        [view],
    )?;
    tx.execute(
        "INSERT INTO paths SELECT ?1,path,hash FROM inventory WHERE true
        ON CONFLICT(checkout,path) DO UPDATE SET hash=excluded.hash WHERE hash<>excluded.hash",
        [view],
    )?;
    tx.execute(
        "DELETE FROM blobs WHERE NOT EXISTS (SELECT 1 FROM paths WHERE paths.hash=blobs.hash)",
        [],
    )?;
    flows::inherit(&tx, view)?;
    let query = match action {
        Action::Refresh => None,
        Action::Read(q) => Some(q),
        Action::Record(flow, author) => {
            report.revision = Some(flows::record(
                &tx,
                view,
                flow,
                author,
                report.head.as_deref(),
            )?);
            None
        }
        Action::Share(id, rev, prior) => {
            flows::publish(&tx, view, id, rev, prior)?;
            report.revision = Some(rev);
            None
        }
    };
    if let Some(q) = query
        && q.mode != Mode::Raw
    {
        retrieve::retrieve(&tx, view, q, &mut report)?;
    } else if let Some(query) = query {
        let search = &query.search;
        let limit = query.limit;
        let mut q=tx.prepare("SELECT path,line,provider,kind,owner,name FROM paths JOIN facts USING(hash)
        WHERE checkout=?1 AND (instr(lower(name),lower(?2)) OR instr(lower(owner),lower(?2)) OR instr(lower(path),lower(?2)))
        ORDER BY path,line,provider,kind,owner,name LIMIT ?3 OFFSET ?4")?;
        report.facts = q
            .query_map(params![view, search, limit + 1, query.offset], |r| {
                Ok(Hit {
                    path: r.get(0)?,
                    line: r.get(1)?,
                    provider: r.get(2)?,
                    kind: r.get(3)?,
                    owner: r.get(4)?,
                    name: r.get(5)?,
                    distance: 0,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        report.truncated = report.facts.len() > limit;
        report.facts.truncate(limit);
    }
    flows::list(&tx, view, query, &mut report)?;
    tx.commit()?;
    Ok(report)
}
