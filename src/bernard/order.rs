//! Order evidence belongs to the upstream repository, not to a particular checkout.
//! The inventory describes committed Git objects. Only explicit reads count as source evidence.
mod fingerprints;
mod onboarding;
pub(crate) mod rules;
use crate::{Bernard, Repository, workflow::repositories::git, workspace::files};
use anyhow::{Context, Result, ensure};
use rusqlite::OptionalExtension;
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, path::PathBuf, time::Duration};

struct Inventory {
    db: Connection,
    checkout: PathBuf,
    commit: String,
    order: PathBuf,
    reused: bool,
}

fn output(checkout: &std::path::Path, args: &[&str]) -> Result<Vec<u8>> {
    let out = git(checkout)
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .env("GIT_NO_LAZY_FETCH", "1")
        .args(args)
        .output()?;
    ensure!(
        out.status.success(),
        "Cannot inspect committed Order evidence with git {}",
        args[0]
    );
    Ok(out.stdout)
}

// One source sample per area (first two directories) and language. Keep manifests separate.
// Other paths remain in the inventory, even when no representative is required.
fn group(path: &str) -> Option<String> {
    let name = path.rsplit('/').next()?;
    if matches!(
        name,
        "Cargo.toml"
            | "package.json"
            | "go.mod"
            | "pyproject.toml"
            | "pom.xml"
            | "build.gradle"
            | "tsconfig.json"
            | "AGENTS.md"
            | "CLAUDE.md"
            | "Makefile"
            | "Dockerfile"
            | "build.gradle.kts"
    ) || name.ends_with(".csproj")
    {
        return Some(format!("policy:{path}"));
    }
    let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
    if !matches!(
        ext.as_str(),
        "rs" | "ts"
            | "js"
            | "tsx"
            | "jsx"
            | "mjs"
            | "cjs"
            | "go"
            | "py"
            | "java"
            | "kt"
            | "cs"
            | "c"
            | "cpp"
            | "h"
            | "hpp"
            | "scala"
            | "php"
            | "rb"
            | "swift"
            | "dart"
            | "vue"
            | "svelte"
            | "sql"
            | "sh"
            | "ps1"
            | "ex"
            | "zig"
    ) {
        return None;
    }
    let parent = path.rsplit_once('/').map_or(".", |(dir, _)| dir);
    let area = parent.split('/').take(2).collect::<Vec<_>>().join("/");
    Some(format!("{area}/*.{ext}"))
}

impl Inventory {
    fn open(b: &Bernard, repo: &Repository) -> Result<Self> {
        let order = repo
            .order_path
            .clone()
            .context("Order location unavailable")?;
        let parent = order
            .parent()
            .context("Missing Order folder")?
            .canonicalize()?;
        files::directory(b.root(), &parent, false)?;
        let path = parent.join("order-evidence.sqlite3");
        for suffix in ["", "-journal", "-wal", "-shm"] {
            files::ordinary_file(
                b.root(),
                &parent.join(format!("order-evidence.sqlite3{suffix}")),
                true,
            )?;
        }
        let commit = String::from_utf8(output(
            &repo.path,
            &["rev-parse", "--verify", "HEAD^{commit}"],
        )?)?
        .trim()
        .to_owned();
        let mut db = Connection::open(path)?;
        db.busy_timeout(Duration::from_secs(5))?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS inventory(
            revision TEXT,path TEXT,blob TEXT,mode TEXT,bytes INTEGER,area TEXT,
            PRIMARY KEY(revision,path)) WITHOUT ROWID;
            CREATE TABLE IF NOT EXISTS checks(
              revision TEXT,order_digest TEXT,order_revision INTEGER,rules TEXT,
              checked_at TEXT DEFAULT CURRENT_TIMESTAMP,PRIMARY KEY(revision,order_digest));
            CREATE INDEX IF NOT EXISTS by_area ON inventory(revision,area,path);
            CREATE TABLE IF NOT EXISTS range_hashes(
              blob TEXT,first_line INTEGER,last_line INTEGER,sha256 TEXT NOT NULL,
              PRIMARY KEY(blob,first_line,last_line)) WITHOUT ROWID;
            CREATE TABLE IF NOT EXISTS snapshots(revision TEXT PRIMARY KEY);
            CREATE TABLE IF NOT EXISTS reads(
            revision TEXT,path TEXT,blob TEXT,first_line INTEGER,last_line INTEGER,
            space TEXT,task TEXT,reported_agent TEXT,served_at TEXT DEFAULT CURRENT_TIMESTAMP);
            CREATE INDEX IF NOT EXISTS by_source ON reads(path,blob,first_line,last_line);",
        )?;
        let reused: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM snapshots WHERE revision=?1)",
            [&commit],
            |r| r.get(0),
        )?;
        if !reused {
            let tree = output(&repo.path, &["ls-tree", "-rlz", "--full-tree", &commit])?;
            let tx = db.transaction()?;
            {
                let mut insert =
                    tx.prepare("INSERT OR IGNORE INTO inventory VALUES(?1,?2,?3,?4,?5,?6)")?;
                for record in tree.split(|b| *b == 0).filter(|s| !s.is_empty()) {
                    let (meta, file) = std::str::from_utf8(record)
                        .context("Git path is not UTF-8. Inventory incomplete")?
                        .split_once('\t')
                        .context("Malformed Git tree")?;
                    let parts: Vec<_> = meta.split_whitespace().collect();
                    ensure!(parts.len() == 4, "Malformed Git metadata");
                    let size = parts[3].parse::<u64>().ok();
                    let area = if matches!(parts[0], "100644" | "100755")
                        && size.is_some_and(|s| s > 0 && s <= 2_097_152)
                    {
                        group(file)
                    } else {
                        None
                    };
                    insert.execute(params![commit, file, parts[2], parts[0], size, area])?;
                }
            }
            tx.execute("INSERT OR IGNORE INTO snapshots VALUES(?1)", [&commit])?;
            tx.commit()?;
        }
        Ok(Self {
            checkout: repo.path.clone(),
            db,
            commit,
            order,
            reused,
        })
    }

    fn coverage(&self) -> Result<Value> {
        let (tracked,eligible,served):(usize,usize,usize)=self.db.query_row(
            "SELECT count(*),count(area),count(CASE WHEN EXISTS(SELECT 1 FROM reads r WHERE r.path=i.path AND r.blob=i.blob) THEN 1 END)
            FROM inventory i WHERE revision=?1",[&self.commit],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
        let mut q=self.db.prepare("SELECT area,min(path),count(*) FROM inventory i WHERE revision=?1 AND area IS NOT NULL
            GROUP BY area HAVING max(EXISTS(SELECT 1 FROM reads r WHERE r.path=i.path AND r.blob=i.blob))=0 ORDER BY area")?;
        let gaps=q.query_map([&self.commit],|r|Ok(json!({"area":r.get::<_,String>(0)?,"example":r.get::<_,String>(1)?,"files":r.get::<_,usize>(2)?})))?.collect::<rusqlite::Result<Vec<_>>>()?;
        let mut missing = Vec::new();
        let mut reused_samples = Vec::new();
        for gap in gaps {
            let area = gap["area"].as_str().context("Invalid inventory group")?;
            if let Some(sample) = self.reusable_sample(area, None)? {
                reused_samples.push(sample);
            } else {
                missing.push(gap);
            }
        }
        Ok(
            json!({"commit":self.commit,"cached":self.reused,"tracked":tracked,"sampling_candidates":eligible,"files_served":served,"missing_groups":missing.len(),"gaps":missing,"reused_samples":reused_samples,"evidence":self.order.with_file_name("order-evidence.sqlite3")}),
        )
    }

    fn source(&self, citation: &str) -> Result<Source> {
        let (path, range) = citation
            .rsplit_once(':')
            .context("Expected path:start-end")?;
        let (start, end) = range
            .split_once('-')
            .context("Expected inclusive start-end")?;
        let first: usize = start.parse()?;
        let last: usize = end.parse()?;
        ensure!(
            first > 0 && last >= first && last - first < 200,
            "Select 1 to 200 lines starting at line 1 or later"
        );
        let blob:String=self.db.query_row("SELECT blob FROM inventory WHERE revision=?1 AND path=?2 AND mode IN ('100644','100755') AND bytes BETWEEN 1 AND 2097152",params![self.commit,path],|r|r.get(0)).context("Expected a nonempty committed regular file up to 2 MiB")?;
        ensure!(
            matches!(blob.len(), 40 | 64) && blob.bytes().all(|b| b.is_ascii_hexdigit()),
            "Invalid Git blob"
        );
        Ok(Source {
            path: path.into(),
            first,
            last,
            blob,
        })
    }
}
struct Source {
    path: String,
    first: usize,
    last: usize,
    blob: String,
}

impl Inventory {
    fn path_coverage(&self, paths: &BTreeSet<String>) -> Result<Value> {
        let mut gaps = Vec::new();
        let mut samples = Vec::new();
        let mut files = Vec::new();
        let mut served = 0;
        for path in paths {
            rules::file_path(path)?;
            let entry:Option<(Option<String>,bool)>=self.db.query_row(
                "SELECT area, EXISTS(SELECT 1 FROM reads r WHERE r.path=i.path AND r.blob=i.blob)
                 FROM inventory i WHERE i.revision=?1 AND i.path=?2",
                params![self.commit,path],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
            let state = match entry {
                None => "absent_at_head",
                Some((_, true)) => {
                    served += 1;
                    "recorded"
                }
                Some((None, false)) => "not_sampled_by_index",
                Some((Some(area), false)) => {
                    if let Some(sample) = self.reusable_sample(&area, Some(path))? {
                        samples.push(sample);
                        "unchanged_sample"
                    } else {
                        gaps.push(path);
                        "needs_read"
                    }
                }
            };
            files.push(json!({"path":path,"evidence":state}));
        }
        Ok(
            json!({"commit":self.commit,"files":files,"files_served":served,
            "gaps":gaps,"missing_groups":gaps.len(),"reused_samples":samples}),
        )
    }

    fn verify(&self, paths: Option<&BTreeSet<String>>) -> Result<Value> {
        self.verify_coverage(paths, true)
    }

    fn verify_coverage(
        &self,
        paths: Option<&BTreeSet<String>>,
        require_samples: bool,
    ) -> Result<Value> {
        let text = std::fs::read_to_string(&self.order)?;
        let text = text.trim_start_matches('\u{feff}');
        let violations = crate::documents::validate("order", text);
        ensure!(violations.is_empty(), "{}", violations.join(", "));
        let (header, body) = text
            .strip_prefix("---")
            .context("Order header missing")?
            .split_once("\n---")
            .context("Order header incomplete")?;
        ensure!(
            header.lines().any(|s| s.trim() == "format: layered-v2"),
            "Expected format: layered-v2"
        );
        ensure!(
            !header
                .lines()
                .any(|x| x.contains(": <") || x.contains("order-<")),
            "Fill in all Order metadata"
        );
        let revision = header
            .lines()
            .find_map(|line| line.strip_prefix("revision:"))
            .and_then(|v| v.trim().parse::<u64>().ok())
            .filter(|r| *r > 0)
            .context("Expected a positive Order revision")?;
        let mut rules = rules::Rules::parse(body)?;
        // Every rule in a proposed draft must have real evidence. For a
        // previously approved Order only the matching subset gates this work.
        let approved = header.lines().any(|s| s.trim() == "status: approved");
        if let Some(selected) = paths
            && approved
        {
            rules.for_paths(selected);
        }
        let citations = rules.citations();
        let mut reused_rules = Vec::new();
        for (id, reference) in &citations {
            let (location, expected) = reference
                .rsplit_once('@')
                .context("Use the citation returned by order-read, including @blob")?;
            let s = self.source(location)?;
            let served:bool=self.db.query_row("SELECT EXISTS(SELECT 1 FROM reads WHERE path=?1 AND blob=?2 AND first_line<=?3 AND last_line>=?4)",params![s.path,expected,s.first,s.last],|r|r.get(0))?;
            ensure!(served, "{id}: missing order-read receipt for {location}");
            if s.blob != expected {
                let (hash, mapped) = self.unchanged_range(expected, &s)?.with_context(|| {
                    format!("{id}: evidence changed at {location}. Review the source again")
                })?;
                reused_rules.push(
                    json!({"id":id,"citation":reference,"current_blob":s.blob,"current_start":mapped,"current_end":mapped+(s.last-s.first),"range_sha256":hash}),
                );
            }
        }
        let summary = if let Some(selected) = paths {
            let coverage = self.path_coverage(selected)?;
            ensure!(
                !require_samples || coverage["missing_groups"] == 0,
                "Missing order-read for declared paths: {}",
                coverage["gaps"]
            );
            coverage
        } else {
            self.coverage()?
        };
        ensure!(
            (!require_samples && paths.is_some()) || summary["missing_groups"] == 0,
            "{} unsampled groups. Use task order-scan for the remaining paths",
            summary["missing_groups"]
        );
        if let Some(selected) = paths
            && !approved
        {
            rules.for_paths(selected);
        }
        let digest = format!("{:x}", Sha256::digest(text.as_bytes()));
        if paths.is_none() {
            self.db.execute("INSERT OR IGNORE INTO checks(revision,order_digest,order_revision,rules) VALUES(?1,?2,?3,?4)",params![self.commit,digest,revision,serde_json::to_string(&citations)?])?;
        }
        Ok(
            json!({"commit":self.commit,"order_sha256":digest,"reused_rules":reused_rules,"verified_rules":citations.len(),"matched_rules":rules.citations().len(),"layers":rules,"files_served":summary["files_served"]}),
        )
    }
}

impl Bernard {
    fn order_repo(&self, space: &str, task: &str, name: &str) -> Result<Repository> {
        self.task_repositories(space, task)?
            .into_iter()
            .find(|r| r.name == name)
            .context("Unknown Task repository")
    }
    pub fn order_scan(&self, space: &str, task: &str, name: &str, offset: usize) -> Result<Value> {
        let repo = self.order_repo(space, task, name)?;
        let inventory = Inventory::open(self, &repo)?;
        let mut report = inventory.coverage()?;
        let mut q=inventory.db.prepare("SELECT r.revision,r.path,r.blob,r.first_line,r.last_line,r.space,r.task,r.reported_agent,r.served_at,
        EXISTS(SELECT 1 FROM inventory i WHERE i.revision=?1 AND i.path=r.path AND i.blob=r.blob)
        FROM reads r ORDER BY r.rowid DESC LIMIT 101 OFFSET ?2")?;
        let mut receipts=q.query_map(params![inventory.commit,offset],|r|Ok(json!({
            "commit":r.get::<_,String>(0)?, "path":r.get::<_,String>(1)?, "blob":r.get::<_,String>(2)?,
            "start":r.get::<_,usize>(3)?,"end":r.get::<_,usize>(4)?,"space":r.get::<_,String>(5)?,
            "task":r.get::<_,String>(6)?,"reported_agent":r.get::<_,Option<String>>(7)?,
            "served_at_utc":r.get::<_,String>(8)?,"current":r.get::<_,bool>(9)?
        })))?.collect::<rusqlite::Result<Vec<_>>>()?;
        report["more_reads"] = json!(receipts.len() > 100);
        receipts.truncate(100);
        report["reads"] = json!(receipts);
        if let Some((revision,digest,rules,at))=inventory.db.query_row(
            "SELECT order_revision,order_digest,rules,checked_at FROM checks WHERE revision=?1 ORDER BY rowid DESC LIMIT 1",
            [&inventory.commit],|r|Ok((r.get::<_,u64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?))).optional()? {
            report["last_check_for_commit"]=json!({"revision":revision,"order_sha256":digest,"citations":serde_json::from_str::<Value>(&rules)?,"checked_at_utc":at});
        }
        report["order_path"] = json!(inventory.order);
        report["template"] = json!(include_str!("../../templates/order.md"));
        Ok(report)
    }
    pub fn order_read(
        &self,
        space: &str,
        task: &str,
        name: &str,
        citation: &str,
        agent: Option<&str>,
    ) -> Result<Value> {
        let repo = self.order_repo(space, task, name)?;
        let reported = agent
            .map(|id| -> Result<String> {
                let a = self.inspect_agent(id)?.context("Unknown agent")?;
                ensure!(
                    a.space_slug == space && a.task_slug == task,
                    "Agent belongs to a different Task"
                );
                Ok(a.agent_id)
            })
            .transpose()?;
        let inv = Inventory::open(self, &repo)?;
        let s = inv.source(citation)?;
        let bytes = output(&repo.path, &["cat-file", "blob", &s.blob])?;
        ensure!(!bytes.contains(&0), "Binary content is not Order evidence");
        let text = std::str::from_utf8(&bytes)?;
        let lines: Vec<_> = text
            .lines()
            .skip(s.first - 1)
            .take(s.last - s.first + 1)
            .collect();
        ensure!(
            lines.len() == s.last - s.first + 1,
            "Range extends past end of file. File has {} lines",
            text.lines().count()
        );
        ensure!(
            lines.iter().any(|l| !l.trim().is_empty()),
            "Empty source range"
        );
        let range_sha256 = inv.remember_range(&s, &lines)?;
        inv.db.execute("INSERT INTO reads(revision,path,blob,first_line,last_line,space,task,reported_agent) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",params![inv.commit,s.path,s.blob,s.first,s.last,space,task,reported])?;
        Ok(
            json!({"commit":inv.commit,"citation":format!("{citation}@{}",s.blob),"first_line":s.first,"range_sha256":range_sha256,"lines":lines}),
        )
    }
    pub fn order_check(&self, space: &str, task: &str, name: &str) -> Result<Value> {
        let repo = self.order_repo(space, task, name)?;
        Inventory::open(self, &repo)?.verify(None)
    }
    /// Return the applicable rules without guessing from an agent's task description.
    pub fn order_for(
        &self,
        space: &str,
        task: &str,
        name: &str,
        file: &str,
        draft: bool,
    ) -> Result<Value> {
        let repo = self.order_repo(space, task, name)?;
        ensure!(
            draft || repo.approved_revision.is_some(),
            "No approved Order. Use --draft only to preview a proposed Order"
        );
        rules::file_path(file)?;
        let mut result =
            Inventory::open(self, &repo)?.verify(Some(&BTreeSet::from([file.to_owned()])))?;
        result["approved_revision"] = json!(repo.approved_revision);
        result["target"] = json!(file);
        Ok(result)
    }
    pub(crate) fn prepare_order(&self, repo: &mut Repository, paths: Option<&BTreeSet<String>>) {
        let review = (|| -> Result<Value> {
            let inv = Inventory::open(self, repo)?;
            if repo.approved_revision.is_some() {
                let text = std::fs::read_to_string(&inv.order)?;
                if !text.lines().any(|l| l.trim() == "format: layered-v2") {
                    repo.approved_revision = None;
                    return Ok(json!({"status":"legacy_unverified","commit":inv.commit}));
                }
                let mut verified = inv.verify(paths)?;
                verified["status"] = json!("evidence_checked");
                return Ok(verified);
            }
            let mut summary = if let Some(paths) = paths {
                inv.path_coverage(paths)?
            } else {
                inv.coverage()?
            };
            summary["status"] = json!("unapproved");
            if let Some(gaps) = summary["gaps"].as_array_mut() {
                gaps.truncate(5);
            }
            Ok(summary)
        })();
        repo.order_review = Some(review.unwrap_or_else(|err| {
            repo.approved_revision = None;
            json!({"status":"review_required","reason":err.to_string()})
        }));
    }
}
