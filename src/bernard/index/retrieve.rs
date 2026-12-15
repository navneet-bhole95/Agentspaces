//! Bounded retrieval of syntactic candidates. A name match never proves binding.
use super::{Hit, Report};
use anyhow::{Result, ensure};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::{cmp::Reverse, collections::BTreeSet};

#[derive(Clone, Copy, Default, Debug, Deserialize, Serialize, PartialEq, Eq, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Raw,
    #[default]
    Ranked,
    Plan,
    Impact,
    Expand,
    Flows,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Query {
    #[serde(default)]
    pub mode: Mode,
    #[serde(default)]
    pub search: String,
    #[serde(default = "default_limit")]
    pub limit: usize,
    #[serde(default)]
    pub offset: usize,
    #[serde(default = "default_depth")]
    pub depth: usize,
}
fn default_depth() -> usize {
    1
}
fn default_limit() -> usize {
    16
}

impl Query {
    pub(super) fn validate(&self) -> Result<()> {
        ensure!(
            (1..=500).contains(&self.limit)
                && self.offset <= 10000
                && (1..=3).contains(&self.depth),
            "limit 1..500, offset 0..10000, depth 1..3"
        );
        ensure!(self.search.len() <= 4096, "Search is too long");
        if matches!(self.mode, Mode::Impact | Mode::Expand) {
            ensure!(!self.search.trim().is_empty(), "Specify a symbol to trace");
        }
        Ok(())
    }
}

pub(super) fn terms(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|s| s.len() >= 3)
        .map(str::to_lowercase)
        .filter(|s| {
            !matches!(
                s.as_str(),
                "after"
                    | "before"
                    | "using"
                    | "check"
                    | "please"
                    | "under"
                    | "make"
                    | "through"
                    | "update"
                    | "implementing"
                    | "built"
                    | "build"
                    | "our"
                    | "all"
                    | "any"
                    | "and"
                    | "the"
                    | "with"
                    | "for"
                    | "from"
                    | "that"
                    | "this"
                    | "task"
                    | "work"
                    | "fix"
                    | "add"
                    | "use"
                    | "when"
                    | "how"
                    | "into"
                    | "new"
                    | "should"
                    | "implement"
                    | "agent"
                    | "agentspaces"
            )
        })
        .map(|s| {
            for ending in ["ion", "ing", "ed", "es", "s"] {
                if let Some(stem) = s.strip_suffix(ending)
                    && stem.len() >= 5
                {
                    return stem.to_owned();
                }
            }
            s
        })
        .take(24)
        .collect()
}
fn rank(hit: &Hit, phrase: &str, words: &BTreeSet<String>, plan: bool) -> usize {
    let name = hit.name.to_lowercase();
    let owner = hit.owner.to_lowercase();
    let path = hit.path.to_lowercase();
    let mut score: usize = if !phrase.is_empty() && name == phrase {
        5000
    } else if !phrase.is_empty() && name.contains(phrase) {
        1000
    } else if !phrase.is_empty() && owner == phrase {
        500
    } else if !phrase.is_empty() && (owner.contains(phrase) || path.contains(phrase)) {
        100
    } else if plan || phrase.contains(' ') {
        words
            .iter()
            .map(|w| {
                if name.contains(w) {
                    50
                } else if owner.contains(w) {
                    20
                } else if path.contains(w) {
                    5
                } else {
                    0
                }
            })
            .sum()
    } else if phrase.is_empty() && !plan {
        1
    } else {
        0
    };
    if score == 0 {
        return 0;
    }
    score += match hit.kind.as_str() {
        "def" | "type" | "field" => 80,
        "route_candidate" => 65,
        "call" => 20,
        "reference" => 10,
        _ => 0,
    };
    if path.starts_with("tests/") {
        score = score.saturating_sub(8);
    }
    score
}

pub(super) fn retrieve(db: &Connection, view: &str, q: &Query, report: &mut Report) -> Result<()> {
    if q.mode == Mode::Flows {
        return Ok(());
    }
    let phrase = q.search.trim().to_lowercase();
    let words = terms(&phrase);
    let trace = matches!(q.mode, Mode::Impact | Mode::Expand);
    let mut frontier = BTreeSet::from([q.search.trim().to_owned()]);
    let mut visited = BTreeSet::new();
    let mut best = BTreeSet::new();
    let mut stmt = db.prepare(
        "SELECT path,line,provider,kind,owner,name FROM paths JOIN facts USING(hash)
        WHERE checkout=?1 ORDER BY path,line,provider,owner,name,kind",
    )?;
    let cap = q.offset + q.limit + 1;
    for level in 1..=if trace { q.depth } else { 1 } {
        let mut next = BTreeSet::new();
        let mut rows = stmt.query([view])?;
        let mut last_call: Option<(String, usize, String, String)> = None;
        while let Some(row) = rows.next()? {
            let mut hit = Hit {
                path: row.get(0)?,
                line: row.get(1)?,
                provider: row.get(2)?,
                kind: row.get(3)?,
                owner: row.get(4)?,
                name: row.get(5)?,
                distance: 0,
            };
            // Rust method calls may also appear as field reads. Prefer the call
            // at that location. Keep the original unfiltered facts for raw queries.
            if hit.kind == "reference"
                && last_call.as_ref().is_some_and(|(path, line, owner, name)| {
                    path == &hit.path
                        && *line == hit.line
                        && owner == &hit.owner
                        && name == &hit.name
                })
            {
                continue;
            }
            if hit.kind == "call" {
                last_call = Some((
                    hit.path.clone(),
                    hit.line,
                    hit.owner.clone(),
                    hit.name.clone(),
                ));
            }
            let score = if trace {
                let (key, target) = match q.mode {
                    Mode::Impact
                        if matches!(
                            hit.kind.as_str(),
                            "call" | "reference" | "route_candidate"
                        ) =>
                    {
                        (&hit.name, &hit.owner)
                    }
                    Mode::Expand if matches!(hit.kind.as_str(), "call" | "reference") => {
                        (&hit.owner, &hit.name)
                    }
                    _ => continue,
                };
                if !frontier.contains(key) {
                    continue;
                }
                if !target.is_empty()
                    && hit.kind != "route_candidate"
                    && !visited.contains(target)
                    && !frontier.contains(target)
                {
                    if next.len() < 256 {
                        next.insert(target.clone());
                    } else if level < q.depth {
                        report.frontier_capped = true;
                    }
                }
                hit.distance = level;
                10 - level
            } else {
                rank(&hit, &phrase, &words, q.mode == Mode::Plan)
            };
            if score == 0 {
                continue;
            }
            best.insert((Reverse(score), hit));
            if best.len() > cap {
                best.pop_last();
            }
        }
        visited.extend(frontier);
        frontier = next;
        if frontier.is_empty() {
            break;
        }
    }
    let mut remaining = if q.mode == Mode::Plan { 2200 } else { 24000 };
    for (_, hit) in best.into_iter().skip(q.offset) {
        let cost = serde_json::to_vec(&hit)?.len() + 1;
        if report.facts.len() == q.limit || cost > remaining {
            report.truncated = true;
            break;
        }
        remaining -= cost;
        report.facts.push(hit);
    }
    Ok(())
}
