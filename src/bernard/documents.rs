//! Deterministic structure validation for AgentSpaces documents.
//!
//! Compact agent notes use labeled lines. Shared documents use front matter and headings. `validate`
//! reports structural violations only: it never calls a model and never
//! interprets prose.

use std::collections::BTreeMap;

/// Keys every document must declare, in this order.
pub const FRONT_MATTER_KEYS: [&str; 7] = [
    "id", "type", "owner", "created", "revision", "status", "links",
];

/// Document kinds, matching the template file names.
pub const KINDS: [&str; 12] = [
    "spec",
    "plan",
    "order",
    "amendment",
    "task",
    "flows",
    "assignment",
    "todo",
    "memory",
    "handoff",
    "findings",
    "evidence",
];

struct Spec {
    headings: &'static [&'static str],
    max_body_lines: usize,
    max_entries: usize,
    capped_sections: &'static [(&'static str, usize)],
}

const ORDER_CAPS: &[(&str, usize)] = &[("Observations", 10)];
const AMENDMENT_CAPS: &[(&str, usize)] = &[("Additions", 4), ("Overrides", 4), ("Removals", 4)];
const MEMORY_CAPS: &[(&str, usize)] = &[("Changes since last run", 5)];
const HANDOFF_CAPS: &[(&str, usize)] = &[("Completed", 8)];
const FINDINGS_CAPS: &[(&str, usize)] = &[("Findings", 10)];

fn spec(kind: &str) -> Option<Spec> {
    let (headings, max_body_lines, max_entries, capped_sections): (
        &'static [&'static str],
        usize,
        usize,
        &'static [(&'static str, usize)],
    ) = match kind {
        "spec" => (
            &[
                "Outcome",
                "Data shapes",
                "Transitions",
                "Acceptance scenarios",
                "Exclusions",
                "Decisions and open questions",
            ],
            60,
            20,
            &[],
        ),
        "plan" => (
            &[
                "Boundaries",
                "Slices",
                "Risks and recovery",
                "Integration and QA",
                "Rollout and rollback",
            ],
            60,
            20,
            &[],
        ),
        "order" => (
            &["Language", "Framework", "Repository", "Observations"],
            90,
            40,
            ORDER_CAPS,
        ),
        "amendment" => (
            &[
                "Scope",
                "Additions",
                "Overrides",
                "Removals",
                "Reason and owner",
                "Promotion",
            ],
            36,
            14,
            AMENDMENT_CAPS,
        ),
        "task" => (
            &[
                "Flow",
                "Objective",
                "Scope",
                "Acceptance criteria",
                "Repositories and guide",
                "Context and plan",
                "Review target",
                "Agents and results",
            ],
            50,
            16,
            &[],
        ),
        "flows" => (
            &[
                "Actors",
                "Entry points",
                "Happy path",
                "Failure and recovery",
                "Rules and invariants",
                "Out of scope",
            ],
            36,
            16,
            &[],
        ),
        "assignment" => (
            &[
                "Outcome",
                "In scope",
                "Out of scope",
                "Acceptance checks",
                "Governing decisions",
                "Assumptions and open questions",
                "Read-back",
            ],
            40,
            12,
            &[],
        ),
        "todo" => (
            &[
                "Current slice",
                "Dependencies and touch limits",
                "State",
                "Verification",
                "Next action",
            ],
            28,
            12,
            &[],
        ),
        "memory" => (
            &[
                "Last verified revision",
                "Changes since last run",
                "Next action",
                "Evidence",
                "Risks and open decisions",
            ],
            24,
            8,
            MEMORY_CAPS,
        ),
        "handoff" => (
            &[
                "State",
                "Completed",
                "Remaining",
                "Verification",
                "Revisions",
                "Risks",
                "First action",
            ],
            28,
            10,
            HANDOFF_CAPS,
        ),
        "findings" => (
            &["Target revision", "Findings", "Recheck"],
            36,
            14,
            FINDINGS_CAPS,
        ),
        "evidence" => (
            &["Command", "Environment", "Result", "Gap", "Digest"],
            24,
            6,
            &[],
        ),
        _ => return None,
    };
    Some(Spec {
        headings,
        max_body_lines,
        max_entries,
        capped_sections,
    })
}

/// Validate a document of `kind` against its template's structure and budgets.
///
/// Returns one message per violation. An unknown kind is itself a violation.
pub fn validate(kind: &str, text: &str) -> Vec<String> {
    if matches!(kind, "assignment" | "todo" | "memory")
        && !text.trim_start_matches('\u{feff}').starts_with("---")
    {
        return agent_issues(kind, text, false);
    }
    let Some(spec) = spec(kind) else {
        return vec![format!("unknown document kind: {kind}")];
    };
    let lines: Vec<&str> = text.lines().collect();
    let mut violations = Vec::new();

    let (front, body_start) = match lines.first().map(|line| line.trim()) {
        Some("---") => match lines.iter().skip(1).position(|line| line.trim() == "---") {
            Some(offset) => (&lines[1..=offset], offset + 2),
            None => {
                violations.push("front matter is missing its closing ---".to_owned());
                (&lines[1..], lines.len())
            }
        },
        _ => {
            violations.push("front matter must start with --- on line 1".to_owned());
            (&lines[..0], 0)
        }
    };

    let mut values: BTreeMap<&str, &str> = BTreeMap::new();
    for line in front {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        match line.split_once(':') {
            Some((key, value)) => {
                let key = key.trim();
                if FRONT_MATTER_KEYS.contains(&key) {
                    values.insert(key, value.trim());
                }
            }
            None => violations.push(format!("invalid front-matter line: {line}")),
        }
    }
    for key in FRONT_MATTER_KEYS {
        match values.get(key) {
            None => violations.push(format!("missing front-matter key: {key}")),
            Some(&"") => {
                violations.push(format!("empty front-matter key: {key}"));
            }
            Some(_) => {}
        }
    }
    if let Some(value) = values.get("type")
        && !value.is_empty()
        && *value != kind
    {
        violations.push(format!("front-matter type is '{value}', expected '{kind}'"));
    }

    let body = &lines[body_start..];
    let max_body = spec.max_body_lines;
    let max_entries = spec.max_entries;

    for heading in spec.headings {
        let expected = format!("## {heading}");
        if !body.iter().any(|line| line.trim() == expected.as_str()) {
            violations.push(format!("missing heading: {expected}"));
        }
    }

    let mut entries = 0;
    let mut section = "";
    let mut section_entries: BTreeMap<&str, usize> = BTreeMap::new();
    let mut body_lines = 0;
    for line in body {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        body_lines += 1;
        if let Some(heading) = line.strip_prefix("## ") {
            section = heading.trim();
        } else if line.starts_with("- ") {
            entries += 1;
            *section_entries.entry(section).or_default() += 1;
        }
    }

    if body_lines > max_body {
        violations.push(format!(
            "over budget: {body_lines} body lines (max {max_body})"
        ));
    }
    if entries > max_entries {
        violations.push(format!(
            "over budget: {entries} list entries (max {max_entries})"
        ));
    }
    for (heading, max) in spec.capped_sections {
        let count = section_entries.get(heading).copied().unwrap_or(0);
        if count > *max {
            violations.push(format!(
                "over budget: {heading} has {count} entries (max {max})"
            ));
        }
    }

    violations
}

fn filled(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && !value.starts_with('<')
        && !matches!(
            value.to_ascii_lowercase().as_str(),
            "tbd" | "todo" | "..." | "-" | "?" | "pending"
        )
}

/// Drafts may contain prompts and open steps. A handoff must resolve both.
pub(crate) fn agent_issues(kind: &str, text: &str, completing: bool) -> Vec<String> {
    let text = text.trim_start_matches('\u{feff}');
    let (fields, limit): (&[&str], usize) = match kind {
        "assignment" => (&["Outcome:", "Scope:", "Check:"], 40),
        "memory" => (&["Evidence:", "Next:"], 20),
        "todo" => (&[], 28),
        _ => return vec![format!("unknown agent document kind: {kind}")],
    };
    let mut errors = Vec::new();
    if text.lines().count() > limit {
        errors.push(format!(
            "over budget: max {limit} body lines including headings"
        ));
    }
    if kind == "todo" {
        check_todo(text, completing, &mut errors);
    }
    for field in fields {
        let mut values = text
            .lines()
            .filter_map(|line| line.trim().strip_prefix(field));
        let valid = values.next().is_some_and(|v| {
            !v.trim().is_empty()
                && (!completing
                    || (filled(v)
                        && (*field == "Next:"
                            || !matches!(v.trim().to_ascii_lowercase().as_str(), "none" | "n/a"))))
        });
        if !valid || values.next().is_some() {
            errors.push(format!("needs one filled {field} line"));
        }
    }
    errors
}

// Existing agents keep their original prompt across upgrades. Only skip known
// prompt lines so a malformed or unfinished step cannot hide inside a comment.
fn todo_prompt(line: &str) -> bool {
    const ORIGINAL: &str = "<!-- Agent prompt: Replace the example with one step per line. Use [ ] pending, [>] active (at most one), [!] blocked with reason, [x] verified. Update as each step changes. -->";
    line == ORIGINAL || include_str!("../../templates/todo.md").lines().nth(1) == Some(line)
}

fn check_todo(text: &str, completing: bool, errors: &mut Vec<String>) {
    let mut total = 0;
    let mut active = 0;
    let mut open = 0;
    for (index, line) in text.lines().enumerate() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with("# ") || line.starts_with("## ") || todo_prompt(line)
        {
            continue;
        }
        total += 1;
        let Some(state) = ["[x]", "[X]", "[ ]", "[>]", "[!]"]
            .iter()
            .find_map(|state| {
                let step = line
                    .strip_prefix("- ")?
                    .strip_prefix(state)?
                    .strip_prefix(' ')?;
                (!step.trim().is_empty() && (!completing || filled(step))).then_some(*state)
            })
        else {
            errors.push(format!(
                "line {} needs a step with - [ ], - [>], - [!] or - [x]",
                index + 1
            ));
            return;
        };
        match state {
            "[x]" | "[X]" => (),
            "[>]" => {
                active += 1;
                open += 1;
            }
            _ => open += 1,
        }
    }
    if total == 0 {
        errors.push("needs at least one step".into());
    }
    if active > 1 {
        errors.push("has multiple active steps".into());
    }
    if completing && open > 0 {
        errors.push(format!("has {open} unfinished steps"));
    }
}
