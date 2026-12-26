//! Rule authority is separate from the size of the code it governs.
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
enum Layer {
    Language,
    Framework,
    Repository,
}

impl Layer {
    fn schema(self) -> (char, &'static [&'static str]) {
        match self {
            Self::Language => (
                'L',
                &["line", "expression", "statement", "type", "function"],
            ),
            Self::Framework => ('F', &["function", "hook", "component", "file", "folder"]),
            Self::Repository => (
                'R',
                &[
                    "file",
                    "folder",
                    "module",
                    "dependency",
                    "flow",
                    "architecture",
                ],
            ),
        }
    }
}

#[derive(Serialize)]
struct Rule<'a> {
    id: &'a str,
    subject: &'a str,
    unit: &'a str,
    target: &'a str,
    require: &'a str,
    avoid: &'a str,
    evidence: &'a str,
    check: &'a str,
}

#[derive(Default, Serialize)]
pub(super) struct Rules<'a> {
    language: Vec<Rule<'a>>,
    framework: Vec<Rule<'a>>,
    repository: Vec<Rule<'a>>,
    exemptions: BTreeMap<Layer, &'a str>,
}

pub(crate) fn file_path(path: &str) -> Result<()> {
    ensure!(
        !path.is_empty()
            && !path.contains(['\\', ':', '*', '?'])
            && !path.chars().any(char::is_control)
            && path.split('/').all(|p| !matches!(p, "" | "." | "..")),
        "Expected a repository-relative file path using /"
    );
    Ok(())
}

fn contains(target: &str, path: &str) -> bool {
    target == "." || target == path || (target.ends_with('/') && path.starts_with(target))
}

fn matches_language(subject: &str, path: &str) -> bool {
    let Some((_, ext)) = path.rsplit('/').next().unwrap_or("").rsplit_once('.') else {
        return false;
    };
    match ext {
        "ts" | "mts" | "cts" => subject == "typescript",
        "js" | "jsx" | "mjs" | "cjs" => subject == "javascript",
        "py" | "pyi" => subject == "python",
        "rs" => subject == "rust",
        "go" | "java" => subject == ext,
        "cs" => subject == "csharp",
        "tsx" => matches!(subject, "typescript" | "tsx"),
        _ => subject.strip_prefix("ext:") == Some(ext),
    }
}

fn filled(value: &str) -> bool {
    !value.is_empty() && !value.starts_with('<') && !matches!(value, "TBD" | "..." | "?" | "N/A")
}

impl<'a> Rules<'a> {
    fn group(&mut self, layer: Layer) -> &mut Vec<Rule<'a>> {
        match layer {
            Layer::Language => &mut self.language,
            Layer::Framework => &mut self.framework,
            Layer::Repository => &mut self.repository,
        }
    }
    pub(super) fn for_paths(&mut self, paths: &BTreeSet<String>) {
        self.language.retain(|r| {
            paths
                .iter()
                .any(|path| contains(r.target, path) && matches_language(r.subject, path))
        });
        self.framework
            .retain(|r| paths.iter().any(|path| contains(r.target, path)));
        self.repository
            .retain(|r| paths.iter().any(|path| contains(r.target, path)));
    }
    pub(super) fn citations(&self) -> BTreeMap<&'a str, &'a str> {
        self.language
            .iter()
            .chain(&self.framework)
            .chain(&self.repository)
            .map(|rule| (rule.id, rule.evidence))
            .collect()
    }
    pub(super) fn parse(body: &'a str) -> Result<Self> {
        let mut result = Self::default();
        let mut sections = BTreeSet::new();
        let mut layer = None;
        let mut ids = BTreeSet::new();
        let mut lines = body.lines().map(str::trim).filter(|s| !s.is_empty());
        while let Some(line) = lines.next() {
            if let Some(section) = line.strip_prefix("## ") {
                ensure!(
                    sections.insert(section),
                    "Duplicate Order section {section}"
                );
                layer = match section {
                    "Language" => Some(Layer::Language),
                    "Framework" => Some(Layer::Framework),
                    "Repository" => Some(Layer::Repository),
                    "Observations" => None,
                    _ => anyhow::bail!("Unexpected Order section {section}"),
                };
                continue;
            }
            let Some(layer) = layer else {
                ensure!(
                    !(line.starts_with("- ") && line.contains(" | ")),
                    "Rule outside its layer"
                );
                continue;
            };
            let fields = line
                .strip_prefix("- ")
                .context("Expected a rule bullet")?
                .split(" | ")
                .map(str::trim)
                .collect::<Vec<_>>();
            ensure!(
                !result.exemptions.contains_key(&layer),
                "Do not mix rules and exemptions in {layer:?}"
            );
            if let ["N/A", reason] = fields.as_slice() {
                ensure!(
                    layer != Layer::Repository && result.group(layer).is_empty() && filled(reason),
                    "Invalid {layer:?} exemption"
                );
                result.exemptions.insert(layer, reason);
                continue;
            }
            let [id, subject, unit, target] = fields[..] else {
                anyhow::bail!("{layer:?} expects ID | subject | unit | target")
            };
            let (prefix, units) = layer.schema();
            ensure!(
                id.strip_prefix(prefix)
                    .and_then(|s| s.parse::<u32>().ok())
                    .is_some_and(|n| n > 0)
                    && ids.insert(id),
                "Wrong layer or duplicate ID: {id}"
            );
            ensure!(
                units.contains(&unit),
                "{id}: {layer:?} cannot govern {unit}. Choose {}",
                units.join(", ")
            );
            ensure!(
                filled(subject) && filled(target),
                "{id}: name the subject and target"
            );
            if target != "." {
                file_path(target.strip_suffix('/').unwrap_or(target))?;
            }
            match unit {
                "folder" => ensure!(target.ends_with('/'), "{id}: a folder target ends with /"),
                "file" => ensure!(
                    target != "." && !target.ends_with('/'),
                    "{id}: name a single file"
                ),
                "architecture" | "module" => ensure!(
                    target == "." || target.ends_with('/'),
                    "{id}: use a directory or . for an architecture or module rule"
                ),
                _ => {}
            }
            let mut field = |key: &str| -> Result<&'a str> {
                lines
                    .next()
                    .and_then(|s| s.strip_prefix(key))
                    .map(str::trim)
                    .filter(|s| filled(s))
                    .with_context(|| format!("{id}: expected a filled {key} line"))
            };
            let rule = Rule {
                id,
                subject,
                unit,
                target,
                require: field("Require:")?,
                avoid: field("Avoid:")?,
                evidence: field("Evidence:")?,
                check: field("Check:")?,
            };
            ensure!(
                rule.require != rule.avoid,
                "{id}: required and forbidden patterns are identical"
            );
            let (source, _) = rule
                .evidence
                .rsplit_once(':')
                .context("Expected path:start-end@blob")?;
            file_path(source)?;
            ensure!(
                contains(target, source),
                "{id}: evidence {source} is outside {target}"
            );
            if layer == Layer::Language {
                ensure!(
                    matches_language(subject, source),
                    "{id}: {source} does not match language {subject}"
                );
            }
            // Compare only explicit alternatives in the same decision context.
            // Preserve case and internal whitespace: either may be significant in code.
            let group = result.group(layer);
            for prior in group.iter().filter(|p| {
                p.subject == subject
                    && p.unit == unit
                    && (contains(p.target, target) || contains(target, p.target))
            }) {
                ensure!(
                    prior.require != rule.require || prior.avoid != rule.avoid,
                    "{id} duplicates {} on overlapping paths. Reuse the existing rule ID.",
                    prior.id
                );
                ensure!(
                    prior.require != rule.avoid || prior.avoid != rule.require,
                    "{id} reverses {} on overlapping paths. Ask the owner to resolve the conflict.",
                    prior.id
                );
            }
            group.push(rule);
        }
        for layer in [Layer::Language, Layer::Framework, Layer::Repository] {
            ensure!(
                !result.group(layer).is_empty() || result.exemptions.contains_key(&layer),
                "Missing {layer:?} rules or reason"
            );
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULES: &str = "## Language
- L1 | typescript | expression | .
  Require: narrow before use
  Avoid: unchecked casts
  Evidence: web/app/page.tsx:2-4@abc
  Check: typecheck
## Framework
- F1 | next | folder | web/app/
  Require: route segments
  Avoid: page in the wrong segment
  Evidence: web/app/page.tsx:2-4@abc
  Check: route smoke test
## Repository
- R1 | checkout | file | web/app/page.tsx
  Require: call checkout
  Avoid: accessing storage
  Evidence: web/app/page.tsx:2-4@abc
  Check: checkout test
- R2 | billing | architecture | .
  Require: use public APIs
  Avoid: internal packages
  Evidence: server/api.go:1-4@def
  Check: dependency test
## Observations";

    #[test]
    fn match_overlapping_scopes_without_leaking_to_sibling_paths() {
        for (path, ids) in [
            ("web/app/page.tsx", vec!["F1", "L1", "R1", "R2"]),
            ("web/app/nested/page.tsx", vec!["F1", "L1", "R2"]),
            ("web/application/app.ts", vec!["L1", "R2"]),
            ("server/api.go", vec!["R2"]),
        ] {
            let mut rules = Rules::parse(RULES).unwrap();
            rules.for_paths(&BTreeSet::from([path.to_owned()]));
            assert_eq!(rules.citations().into_keys().collect::<Vec<_>>(), ids);
        }
    }
    #[test]
    fn repeated_or_reversed_decisions_report_both_ids() {
        for (require, avoid, message) in [
            ("narrow before use", "unchecked casts", "duplicates"),
            ("unchecked casts", "narrow before use", "reverses"),
        ] {
            for target in [".", "web/app/"] {
                let body = RULES.replace("## Framework", &format!(
                    "- L2 | typescript | expression | {target}\n  Require: {require}\n  Avoid: {avoid}\n  Evidence: web/app/other.ts:1-3@other\n  Check: another check\n## Framework"
                ));
                let error = Rules::parse(&body).err().expect("reject overlapping pair");
                assert!(error.to_string().contains(&format!("L2 {message} L1")));
            }
        }
    }

    #[test]
    fn sibling_paths_and_distinct_decisions_are_independent() {
        let first = RULES.replace(
            "typescript | expression | .",
            "typescript | expression | web/app/",
        );
        let body = first.replace("## Framework",
            "- L2 | typescript | expression | web/application/\n  Require: narrow before use\n  Avoid: unchecked casts\n  Evidence: web/application/page.ts:1-2@next\n  Check: check casts\n- L3 | typescript | expression | web/app/\n  Require: narrow before use\n  Avoid: implicit any\n  Evidence: web/app/page.tsx:2-4@abc\n  Check: check types\n## Framework");
        assert!(Rules::parse(&body).is_ok());
    }

    #[test]
    fn scope_and_unit_validation_is_fail_closed() {
        for (from, to) in [
            ("typescript | expression", "typescript | module"),
            ("next | folder", "next | line"),
            ("billing | architecture", "billing | hook"),
            ("folder | web/app/", "folder | web/app"),
            ("architecture | .", "architecture | server/api.go"),
            (
                "checkout | file | web/app/page.tsx",
                "checkout | file | web/app/other.tsx",
            ),
            ("Evidence: web", "Evidence: ../web"),
            ("Avoid:", "Require:"),
            ("- R2", "- R1"),
        ] {
            assert!(
                Rules::parse(&RULES.replace(from, to)).is_err(),
                "{from} -> {to}"
            );
        }
    }
}
