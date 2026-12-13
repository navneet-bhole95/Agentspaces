use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Deserialize)]
pub struct Graph {
    previous: Vec<Node>,
    current: Vec<Node>,
}

#[derive(Deserialize)]
struct Node {
    id: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    rule: Option<String>,
    needs: Vec<String>,
}

#[derive(Serialize)]
pub struct HandoffNode {
    id: String,
    rule: Option<String>,
    needs: Vec<String>,
    holes: BTreeSet<String>,
    revision: String,
    status: Status,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Status {
    Blocked,
    Unchanged,
    Recheck,
}

impl Graph {
    pub fn handoff(&self) -> Result<Vec<HandoffNode>> {
        let previous = compile(&self.previous)?;
        let current = compile(&self.current)?;
        Ok(current
            .into_values()
            .map(|mut node| {
                node.status = if !node.holes.is_empty() {
                    Status::Blocked
                } else if previous
                    .get(node.id.as_str())
                    .is_some_and(|old| old.revision == node.revision)
                {
                    Status::Unchanged
                } else {
                    Status::Recheck
                };
                node
            })
            .collect())
    }
}

fn compile(nodes: &[Node]) -> Result<BTreeMap<&str, HandoffNode>> {
    let mut indexed = BTreeMap::new();
    for node in nodes {
        let mut bytes = node.id.bytes();
        if !bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
            || !bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            || node
                .rule
                .as_ref()
                .is_some_and(|rule| rule.trim().is_empty())
            || node.needs.iter().collect::<BTreeSet<_>>().len() != node.needs.len()
        {
            bail!("Invalid graph node: {}", node.id);
        }
        if indexed.insert(node.id.as_str(), node).is_some() {
            bail!("Duplicate node: {}", node.id);
        }
    }
    let mut result = BTreeMap::new();
    let mut visiting = BTreeSet::new();
    for id in indexed.keys() {
        resolve(id, &indexed, &mut result, &mut visiting)?;
    }
    Ok(result)
}

fn resolve<'a>(
    id: &'a str,
    indexed: &BTreeMap<&'a str, &'a Node>,
    result: &mut BTreeMap<&'a str, HandoffNode>,
    visiting: &mut BTreeSet<&'a str>,
) -> Result<()> {
    if result.contains_key(id) {
        return Ok(());
    }
    let Some(node) = indexed.get(id) else {
        bail!("Unknown dependency: {id}");
    };
    if !visiting.insert(id) {
        bail!("Dependency cycle at: {id}");
    }
    let mut needs = node.needs.clone();
    needs.sort();
    for dependency in &node.needs {
        resolve(dependency, indexed, result, visiting)?;
    }
    let mut holes = BTreeSet::new();
    if node.rule.is_none() {
        holes.insert(id.to_owned());
    }
    let mut revisions = Vec::with_capacity(needs.len());
    for dependency in &needs {
        let compiled = &result[dependency.as_str()];
        holes.extend(compiled.holes.iter().cloned());
        revisions.push(compiled.revision.as_str());
    }
    let revision = format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&(id, &node.rule, revisions))?)
    );
    visiting.remove(id);
    result.insert(
        id,
        HandoffNode {
            id: id.into(),
            rule: node.rule.clone(),
            needs,
            holes,
            revision,
            status: Status::Recheck,
        },
    );
    Ok(())
}
