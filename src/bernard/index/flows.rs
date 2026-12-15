//! Product statements are authored claims. Only source witnesses and revision
//! checks are derived mechanically. Never execute an evidence string.
use super::{Mode, Query, Report, retrieve::terms};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub path: String,
    pub symbol: String,
    pub behavior: String,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Flow {
    pub id: String,
    pub expected_revision: i64,
    pub summary: String,
    pub steps: Vec<Step>,
    pub evidence: String,
    #[serde(default)]
    pub retire: bool,
}

#[derive(Serialize)]
pub struct Summary {
    pub id: String,
    pub revision: i64,
    pub summary: String,
    pub status: &'static str,
    pub author: String,
    pub head: Option<String>,
    pub shared: bool,
    pub published_revision: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Flow>,
    pub changed_paths: Vec<String>,
}
type Anchors = BTreeMap<String, String>;

fn fingerprint(db: &Connection, path: &str) -> Result<Option<String>> {
    Ok(db
        .query_row(
            "SELECT digest FROM fingerprints WHERE path=?1",
            [path],
            |r| r.get(0),
        )
        .optional()?)
}
fn changes(db: &Connection, anchors: &Anchors) -> Result<Vec<String>> {
    let mut changed = vec![];
    for (path, hash) in anchors {
        if fingerprint(db, path)?.as_ref() != Some(hash) {
            changed.push(path.clone());
        }
    }
    Ok(changed)
}
fn pin(db: &Connection, view: &str, id: &str, revision: i64) -> Result<()> {
    db.execute(
        "INSERT INTO knowledge.pins VALUES(?1,?2,?3)
        ON CONFLICT(checkout,flow) DO UPDATE SET revision=excluded.revision",
        params![view, id, revision],
    )?;
    Ok(())
}
fn revision(db: &Connection, view: &str, id: &str) -> Result<i64> {
    Ok(db
        .query_row(
            "SELECT revision FROM knowledge.pins WHERE checkout=?1 AND flow=?2",
            params![view, id],
            |r| r.get(0),
        )
        .optional()?
        .unwrap_or(0))
}

// A published revision can initialize a matching checkout. Never replace another
// Task's independent draft. Nobody inherits a draft merely by sharing a Git URL.
pub(super) fn inherit(db: &Connection, view: &str) -> Result<()> {
    let mut q = db.prepare(
        "SELECT s.flow,s.revision,r.anchors FROM knowledge.shared s
      JOIN knowledge.revisions r ON r.revision=s.revision
      LEFT JOIN knowledge.pins p ON p.checkout=?1 AND s.flow=p.flow
      WHERE p.revision IS NULL OR p.revision=r.parent",
    )?;
    let rows = q
        .query_map([view], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (id, rev, data) in rows {
        if changes(db, &serde_json::from_str(&data)?)?.is_empty() {
            pin(db, view, &id, rev)?;
        }
    }
    Ok(())
}

fn valid(s: &str, max: usize) -> bool {
    !s.trim().is_empty() && s.len() <= max && !s.chars().any(char::is_control)
}

pub(super) fn record(
    db: &Connection,
    view: &str,
    flow: &Flow,
    author: &str,
    head: Option<&str>,
) -> Result<i64> {
    ensure!(
        valid(&flow.id, 64)
            && flow
                .id
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-'),
        "Use a lowercase flow id"
    );
    let prior = revision(db, view, &flow.id)?;
    ensure!(
        flow.expected_revision == prior,
        "Revision changed. Read flow {} at revision {prior} first",
        flow.id
    );
    ensure!(
        valid(&flow.summary, 360) && valid(&flow.evidence, 1000),
        "Provide a summary and review evidence"
    );
    ensure!(
        if flow.retire {
            prior != 0 && flow.steps.is_empty()
        } else {
            (1..=16).contains(&flow.steps.len())
        },
        "Provide 1–16 ordered steps or retire an existing flow with empty steps"
    );
    let mut hashes = Anchors::new();
    for step in &flow.steps {
        ensure!(
            valid(&step.behavior, 420) && valid(&step.symbol, 256) && valid(&step.path, 512),
            "Invalid step"
        );
        let count:i64=db.query_row("SELECT count(*) FROM paths p JOIN facts f USING(hash) JOIN blobs USING(hash)
            WHERE checkout=?1 AND path=?2 AND name=?3 AND kind IN ('def','type','field') AND syntax_error=0",
            params![view,step.path,step.symbol],|r|r.get(0))?;
        ensure!(
            count == 1,
            "Need one indexed declaration in a parseable file for {} / {} (found {count})",
            step.path,
            step.symbol
        );
        hashes.insert(
            step.path.clone(),
            fingerprint(db, &step.path)?.context("Missing source")?,
        );
    }
    db.execute(
        "INSERT INTO knowledge.revisions(flow,parent,checkout,author,head,payload,anchors)
        VALUES(?1,?2,?3,?4,?5,?6,?7)",
        params![
            flow.id,
            prior,
            view,
            author,
            head,
            serde_json::to_string(flow)?,
            serde_json::to_string(&hashes)?
        ],
    )?;
    let rev = db.last_insert_rowid();
    pin(db, view, &flow.id, rev)?;
    Ok(rev)
}

pub(super) fn publish(
    db: &Connection,
    view: &str,
    id: &str,
    rev: i64,
    expected_shared: i64,
) -> Result<()> {
    ensure!(
        rev > 0 && revision(db, view, id)? == rev,
        "Share only the current checkout revision"
    );
    let anchors: String = db.query_row(
        "SELECT anchors FROM knowledge.revisions WHERE revision=?1",
        [rev],
        |r| r.get(0),
    )?;
    ensure!(
        changes(db, &serde_json::from_str(&anchors)?)?.is_empty(),
        "Review changed sources before sharing"
    );
    let prior: i64 = db
        .query_row(
            "SELECT revision FROM knowledge.shared WHERE flow=?1",
            [id],
            |r| r.get(0),
        )
        .optional()?
        .unwrap_or(0);
    ensure!(
        prior == expected_shared,
        "Published revision changed to {prior}"
    );
    db.execute("INSERT INTO knowledge.shared VALUES(?1,?2) ON CONFLICT(flow) DO UPDATE SET revision=excluded.revision",params![id,rev])?;
    Ok(())
}

pub(super) fn list(
    db: &Connection,
    view: &str,
    query: Option<&Query>,
    report: &mut Report,
) -> Result<()> {
    let mut stmt=db.prepare("SELECT p.flow,r.revision,r.author,r.head,r.payload,r.anchors,s.revision FROM knowledge.pins p
      JOIN knowledge.revisions r ON r.revision=p.revision LEFT JOIN knowledge.shared s ON s.flow=p.flow
      WHERE p.checkout=?1 ORDER BY p.flow")?;
    let mut rows = stmt.query([view])?;
    let words = query.map(|q| terms(&q.search)).unwrap_or_default();
    let mut matches = vec![];
    while let Some(r) = rows.next()? {
        let flow: Flow = serde_json::from_str(&r.get::<_, String>(4)?)?;
        let changed = changes(db, &serde_json::from_str(&r.get::<_, String>(5)?)?)?;
        if !changed.is_empty() {
            report.pending_reviews += 1;
        }
        let Some(q) = query else { continue };
        let full = q.mode == Mode::Flows && q.search == flow.id;
        if flow.retire && !full {
            continue;
        }
        let key = q.search.to_lowercase();
        if q.mode == Mode::Flows && !q.search.is_empty() && !full {
            continue;
        }
        let mut score = if full || key == flow.id { 1000 } else { 0 };
        for step in &flow.steps {
            if step.symbol == q.search || step.path == q.search {
                score += 100;
            }
            if q.mode == Mode::Plan
                && report
                    .facts
                    .iter()
                    .any(|h| h.path == step.path && h.name == step.symbol)
            {
                score += 20;
            }
        }
        let text = format!(
            "{} {} {}",
            flow.id,
            flow.summary,
            flow.steps
                .iter()
                .map(|s| s.symbol.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        )
        .to_lowercase();
        score += words.iter().filter(|w| text.contains(*w)).count();
        if !changed.is_empty() && q.mode == Mode::Plan {
            score += 200;
        }
        if !key.is_empty() && score == 0 {
            continue;
        }
        let rev = r.get(1)?;
        let shared = r.get::<_, Option<i64>>(6)? == Some(rev);
        matches.push((
            std::cmp::Reverse(score),
            Summary {
                id: flow.id.clone(),
                revision: rev,
                summary: flow.summary.clone(),
                status: if flow.retire {
                    "retired"
                } else if !changed.is_empty() {
                    "needs_review"
                } else {
                    "source_matches"
                },
                author: r.get(2)?,
                head: r.get(3)?,
                shared,
                published_revision: r.get(6)?,
                changed_paths: if full { changed } else { vec![] },
                detail: full.then_some(flow),
            },
        ));
    }
    matches.sort_by_key(|m| m.0);
    if let Some(q) = query {
        let (skip, cap) = if q.mode == Mode::Flows {
            (q.offset, q.limit.min(30))
        } else {
            (0, 2)
        };
        report.more_flows = matches.len() > skip + cap;
        report.flows = matches
            .into_iter()
            .skip(skip)
            .take(cap)
            .map(|(_, s)| s)
            .collect();
    }
    Ok(())
}
