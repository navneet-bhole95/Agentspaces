use anyhow::{Result, ensure};
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::{Language, Parser, Query, QueryCursor, StreamingIterator, Tree};

struct Rule {
    name: &'static str,
    grammar: Option<Language>,
    targets: &'static [&'static str],
    source: &'static str,
}
struct Analyzer {
    parser: Parser,
    queries: Vec<(&'static str, Query)>,
}
pub(crate) struct Registry {
    rules: Vec<Rule>,
    analyzers: BTreeMap<&'static str, Analyzer>,
}
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Fact {
    pub kind: &'static str,
    pub owner: String,
    pub name: String,
    pub line: usize,
    pub provider: &'static str,
}

impl Registry {
    pub fn new() -> Self {
        Self {
            rules: include!(concat!(env!("OUT_DIR"), "/providers.rs")),
            analyzers: BTreeMap::new(),
        }
    }
    pub fn version(&self) -> [u8; 32] {
        use sha2::{Digest, Sha256};
        Sha256::new()
            .chain_update(include_bytes!("extract.rs"))
            .chain_update(include_bytes!(concat!(env!("OUT_DIR"), "/providers.rs")))
            .chain_update(include_bytes!("../../../Cargo.lock"))
            .finalize()
            .into()
    }
    pub fn language(&self, ext: &str) -> Option<&'static str> {
        self.rules
            .iter()
            .find(|r| r.grammar.is_some() && r.targets.contains(&ext))
            .map(|r| r.name)
    }
    pub(super) fn parse(
        &mut self,
        lang: &'static str,
        bytes: &[u8],
    ) -> Result<(BTreeSet<Fact>, bool)> {
        if !self.analyzers.contains_key(lang) {
            let grammar = self
                .rules
                .iter()
                .find(|r| r.name == lang)
                .unwrap()
                .grammar
                .as_ref()
                .unwrap();
            let mut parser = Parser::new();
            parser.set_language(grammar)?;
            let mut queries = vec![];
            for rule in &self.rules {
                if rule.name == lang || (rule.grammar.is_none() && rule.targets.contains(&lang)) {
                    queries.push((rule.name, Query::new(grammar, rule.source)?));
                }
            }
            self.analyzers.insert(lang, Analyzer { parser, queries });
        }
        let a = self.analyzers.get_mut(lang).unwrap();
        let tree = a
            .parser
            .parse(bytes, None)
            .ok_or_else(|| anyhow::anyhow!("parse interrupted"))?;
        let mut facts = BTreeSet::new();
        for (name, query) in &a.queries {
            collect(&tree, bytes, name, query, *name != lang, &mut facts)?;
        }
        Ok((facts, tree.root_node().has_error()))
    }
}

// A file-local call site is evidence of a reference by spelling only.
// The nearest enclosing definition supplies the caller, never the target identity.
fn collect(
    tree: &Tree,
    bytes: &[u8],
    provider: &'static str,
    q: &Query,
    framework: bool,
    out: &mut BTreeSet<Fact>,
) -> Result<()> {
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(q, tree.root_node(), bytes);
    let mut scopes = BTreeMap::new();
    let mut evidence = false;
    let mut routes = vec![];
    let mut factories = BTreeSet::new();
    let mut instances = BTreeSet::new();
    let mut calls = vec![];
    while let Some(m) = matches.next() {
        let get = |tag: &str| {
            m.captures
                .iter()
                .find(|c| q.capture_names()[c.index as usize] == tag)
                .map(|c| c.node)
        };
        let text = |tag: &str| {
            get(tag)
                .and_then(|n| n.utf8_text(bytes).ok())
                .unwrap_or("")
                .trim_matches(['"', '\''])
        };
        if framework {
            evidence |= get("evidence").is_some();
            if get("factory").is_some() {
                factories.insert(text("factory"));
            }
            if get("instance").is_some() {
                instances.insert((text("instance"), text("constructor")));
            }
            if let Some(handler) = get("handler") {
                if text("path").len() > 1024 {
                    continue;
                }
                routes.push((
                    text("receiver"),
                    Fact {
                        kind: "route_candidate",
                        owner: format!("{} {}", text("verb").to_ascii_uppercase(), text("path"))
                            .trim()
                            .to_owned(),
                        name: text("handler").into(),
                        line: handler.start_position().row + 1,
                        provider,
                    },
                ));
            }
            continue;
        }
        for kind in ["def", "type", "import", "field"] {
            if let Some(node) = get(kind) {
                let name = text(kind);
                if name.len() > 1024 {
                    continue;
                }
                if let Some(scope) = get("scope") {
                    scopes.insert(scope.id(), name);
                }
                out.insert(Fact {
                    kind,
                    owner: String::new(),
                    name: name.into(),
                    line: node.start_position().row + 1,
                    provider,
                });
            }
        }
        if let Some(call) = get("method").or_else(|| get("call")) {
            calls.push(("call", call))
        } else if let Some(field) = get("reference") {
            calls.push(("reference", field))
        }
    }
    ensure!(
        !cursor.did_exceed_match_limit(),
        "query match limit exceeded"
    );
    if evidence {
        for (receiver, fact) in routes {
            if receiver.is_empty()
                || factories
                    .iter()
                    .any(|factory| instances.contains(&(receiver, *factory)))
            {
                out.insert(fact);
            }
        }
    }
    for (kind, call) in calls {
        if call.byte_range().len() > 1024 {
            continue;
        }
        let mut parent = call.parent();
        let mut owner = "";
        while let Some(p) = parent {
            if let Some(s) = scopes.get(&p.id()) {
                owner = s;
                break;
            }
            parent = p.parent();
        }
        out.insert(Fact {
            kind,
            owner: owner.into(),
            name: call.utf8_text(bytes)?.into(),
            line: call.start_position().row + 1,
            provider,
        });
    }
    Ok(())
}

#[test]
fn registry_contract() -> Result<()> {
    let mut reg = Registry::new();
    let mut extensions = BTreeSet::new();
    let mut names = vec![];
    for r in &reg.rules {
        if r.grammar.is_some() {
            for ext in r.targets {
                assert!(extensions.insert(ext), "duplicate extension {ext}");
            }
            names.push(r.name);
        } else {
            for target in r.targets {
                assert!(
                    reg.rules
                        .iter()
                        .any(|r| r.name == *target && r.grammar.is_some())
                );
            }
        }
    }
    for lang in names {
        reg.parse(lang, b"")?;
        for (provider, query) in &reg.analyzers[lang].queries {
            let labels = query.capture_names();
            let required = if *provider == lang {
                &["def", "scope", "call"][..]
            } else {
                &["evidence", "handler", "path"][..]
            };
            for label in required {
                assert!(labels.contains(label), "{provider}: missing @{label}");
            }
        }
    }
    Ok(())
}
