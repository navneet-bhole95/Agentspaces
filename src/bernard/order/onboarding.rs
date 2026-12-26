//! Match one registered author to one upstream Order. Atomic file publication
//! also protects two different Tasks attaching the same upstream concurrently.
use super::Inventory;
use crate::workflow::checkpoints::Paths;
use crate::{Bernard, Registration, Repository, store, workspace::files};
use anyhow::{Context, Result};
use rusqlite::OptionalExtension;
use serde_json::{Value, json};
use std::collections::BTreeSet;

impl Bernard {
    // Select a planner first if one already exists. Never displace an author
    // when another agent joins, and never assign a reviewer or child.
    fn draft_writer(&self, task_id: &str, repo: &Repository) -> Result<Option<String>> {
        let file = repo.order_path.as_ref().context("Missing Order location")?;
        if !file.try_exists()? {
            let db = store::connect(self.root())?;
            let writer:Option<(String,String)>=db.query_row(
                "SELECT a.id,date('now') FROM agents a JOIN runs r ON r.id=a.current_run_id
                 WHERE a.task_id=?1 AND a.parent_agent_id IS NULL AND a.role IN ('planner','developer')
                   AND a.ready_at IS NOT NULL AND a.archived_at IS NULL AND r.ready_at IS NOT NULL
                   AND r.status IN ('registered','working')
                 ORDER BY (a.role='planner') DESC,a.created_at,a.id LIMIT 1",
                [task_id],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
            let Some((agent, date)) = writer else {
                return Ok(None);
            };
            let draft = include_str!("../../../templates/order.md")
                .replace("<repository>", &repo.name)
                .replace("<reviewer>", "workspace owner")
                .replace("<YYYY-MM-DD>", &date)
                .replace(
                    "status: draft",
                    &format!("status: draft\nauthor_agent: {agent}"),
                );
            files::write_new(self.root(), file, draft.as_bytes())?;
        }
        self.existing_writer(repo)
    }

    fn existing_writer(&self, repo: &Repository) -> Result<Option<String>> {
        let file = repo.order_path.as_ref().context("Missing Order location")?;
        files::ordinary_file(self.root(), file, true)?;
        if !file.try_exists()? {
            return Ok(None);
        }

        let text = std::fs::read_to_string(file)?;
        let mut lines = text.trim_start_matches('\u{feff}').lines();
        if lines.next() != Some("---") {
            return Ok(None);
        }
        let header: Vec<_> = lines.take_while(|s| *s != "---").collect();
        if !header.contains(&"status: draft") {
            return Ok(None);
        }
        Ok(header
            .iter()
            .find_map(|s| s.strip_prefix("author_agent: "))
            .and_then(|s| uuid::Uuid::parse_str(s.trim()).ok())
            .map(|n| n.to_string()))
    }

    fn action_for(
        &self,
        task_id: &str,
        agent: Option<&str>,
        repo: &mut Repository,
        paths: Option<&BTreeSet<String>>,
    ) -> Result<Value> {
        let mut action = self.resolve_order(task_id, agent, repo, paths)?;
        if let Some(selected) = paths {
            if let Ok(inv) = Inventory::open(self, repo) {
                action["scope"] = inv.path_coverage(selected)?;
            }
            if let Some(review) = &repo.order_review
                && review["status"] == "evidence_checked"
            {
                action["layers"] = review["layers"].clone();
            }
        }
        // Per checkout: an approved Order can be current in one Task and stale in another.
        action["order_ready"] = json!(action["action"] == "apply_approved");
        if action["order_ready"] == false {
            let next = match action["action"].as_str() {
                Some("author_draft") => {
                    "Read-only discovery may select paths. Before code or reproduction in the checkout, read the draft prompt, declare paths, refresh agent_workflow, gather scoped order-read evidence, fill the draft and verify paths with order-for --draft. When workflow says request_owner_review, check pending approvals, request review once and wait for the owner."
                }
                Some("request_owner_review") => {
                    "Check pending approvals and reuse an existing request rather than submitting another. Otherwise request owner review once. Wait for approval before code or reproduction in the checkout."
                }
                Some("coordinate") | Some("await_author") => {
                    "Contact the designated author or owner and wait for the Order. Read-only discovery may select paths; do not code or reproduce in the checkout before approval."
                }
                Some("review_required") => {
                    "Declare planned paths and refresh agent_workflow for scoped evidence first. If review is still required, contact the owner before code or reproduction in the checkout."
                }
                _ => {
                    "Resolve the Order with the owner before code or reproduction in the checkout. Read-only discovery may select paths."
                }
            };
            action["next_step"] = json!(next);
        }
        Ok(action)
    }

    fn resolve_order(
        &self,
        task_id: &str,
        agent: Option<&str>,
        repo: &mut Repository,
        paths: Option<&BTreeSet<String>>,
    ) -> Result<Value> {
        self.prepare_order(repo, paths);
        let name = &repo.name;
        let review = repo.order_review.as_ref().context("Missing Order review")?;
        match review["status"].as_str() {
            Some("evidence_checked") => {
                return Ok(
                    json!({"repository":name,"action":"apply_approved","revision":repo.approved_revision,"order_path":repo.order_path}),
                );
            }
            Some("unapproved") => {}
            _ => {
                return Ok(
                    json!({"repository":name,"action":"review_required","reason":review["reason"],"status":review["status"]}),
                );
            }
        }
        let Some(writer) = self.draft_writer(task_id, repo)? else {
            let existing = repo.order_path.as_ref().is_some_and(|p| p.is_file());
            return Ok(
                json!({"repository":name,"action":if existing {"preserve_existing"} else {"await_author"}}),
            );
        };
        if agent != Some(writer.as_str()) {
            return Ok(json!({"repository":name,"action":"coordinate","author_agent":writer}));
        }
        let inv = Inventory::open(self, repo)?;
        let mut action = json!({"repository":name,"author_agent":writer,"draft_path":repo.order_path,
            "lifecycle_path":self.root().join("instructions/ORDER-LIFECYCLE.md")});
        match inv.verify(paths) {
            Ok(_) => action["action"] = json!("request_owner_review"),
            Err(error) => {
                action["action"] = json!("author_draft");
                action["remaining"] = json!(error.to_string());
                action["missing_groups"] = review["missing_groups"].clone();
            }
        }
        Ok(action)
    }

    pub(crate) fn attach_order(&self, task_id: &str, repo: &mut Repository) {
        // The checkout has already committed. Report an onboarding failure
        // separately so that callers do not retry an already successful clone.
        let action = self.action_for(task_id, None, repo, None).unwrap_or_else(
            |e| json!({"action":"review_required","order_ready":false,"reason":e.to_string()}),
        );
        if let Some(review) = repo.order_review.as_mut() {
            review["onboarding"] = action;
        }
    }

    pub(crate) fn route_orders(&self, registration: &mut Registration) -> Result<()> {
        // Re-read after publication to catch attachments racing registration.
        registration.repositories =
            self.task_repositories(&registration.space_id, &registration.task_id)?;
        if !registration.repositories.is_empty() {
            registration.order_path = None;
        }
        let paths = self.declared_paths(&registration.agent_path)?;
        for repo in &mut registration.repositories {
            let selected = paths.get(&repo.name);
            if selected.is_none() && !paths.is_empty() {
                repo.order_path = None;
                continue;
            }
            registration.order_actions.push(self.action_for(
                &registration.task_id,
                Some(&registration.agent_id),
                repo,
                selected,
            )?);
            if repo.approved_revision.is_none() {
                repo.order_path = None;
            }
        }
        Ok(())
    }

    pub(crate) fn check_assigned_orders(
        &self,
        row: &crate::AgentRow,
        scope: &Paths,
        changes: &Paths,
        lightweight: bool,
    ) -> Result<()> {
        for repo in self.task_repositories(&row.space_slug, &row.task_slug)? {
            let paths = scope.get(&repo.name);
            if lightweight
                && (repo.approved_revision.is_none() || !changes.contains_key(&repo.name))
            {
                continue;
            }
            if changes.contains_key(&repo.name) {
                if repo.approved_revision.is_none() {
                    return Err(crate::BernardError::IncompleteDocuments(format!(
                        "{} needs an approved Order for implementation changes",
                        repo.name
                    ))
                    .into());
                }
                Inventory::open(self, &repo)?
                    .verify_coverage(paths, !lightweight)
                    .map_err(|err| {
                        crate::BernardError::IncompleteDocuments(format!(
                            "{} Order needs review: {err}",
                            repo.name
                        ))
                    })?;
            } else if (scope.is_empty() || paths.is_some())
                && self.existing_writer(&repo)?.as_deref() == Some(&row.agent_id)
            {
                Inventory::open(self,&repo)?.verify(paths).map_err(|err|crate::BernardError::IncompleteDocuments(
                    format!("{} ORDER.md draft is incomplete. Follow the prompt inside ORDER.md and run task order-check. {err}",repo.name)
                ))?;
            }
        }
        Ok(())
    }

    pub(crate) fn current_actions(
        &self,
        space: &str,
        task: &str,
        agent: &str,
        paths: &Paths,
    ) -> Result<Vec<Value>> {
        let db = store::connect(self.root())?;
        let record = store::agents::agent(&db, agent)?;
        self.task_repositories(space, task)?
            .iter_mut()
            .filter(|repo| paths.is_empty() || paths.contains_key(&repo.name))
            .map(|repo| {
                let selected = paths.get(&repo.name);
                self.action_for(&record.task_id, Some(agent), repo, selected)
            })
            .collect()
    }
}
