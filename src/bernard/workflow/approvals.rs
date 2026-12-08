use anyhow::{Context, Result, ensure};
use rusqlite::Connection;

use crate::{
    Approval, ApprovalDecision, Bernard, BernardError, CheckApproval, RequestApproval,
    store::{self, agents, approvals},
};

use super::{projects::validate_text, registration::key_hash};

impl Bernard {
    pub fn request_approval(&self, input: RequestApproval) -> Result<Approval> {
        validate_text(&input.request_key, 256, "Approval request key")?;
        validate_text(&input.scope, 1024, "Approval scope")?;
        validate_text(&input.rationale, 2048, "Approval rationale")?;
        let hash = key_hash(&input.registration_key)?;
        let mut connection = store::connect(self.root())?;
        let transaction = store::write(&mut connection)?;
        authorize_run(&transaction, &input.run_id, &hash)?;
        let approval = if let Some(existing) =
            approvals::request_for_key(&transaction, &input.run_id, &input.request_key)?
        {
            if existing.scope != input.scope || existing.rationale != input.rationale {
                return Err(BernardError::Conflict(
                    "approval request key already belongs to a different request",
                )
                .into());
            }
            existing
        } else {
            approvals::create(&transaction, &input)?
        };
        store::commit(transaction)?;
        Ok(approval)
    }

    pub fn check_approval(&self, input: CheckApproval) -> Result<Approval> {
        let hash = key_hash(&input.registration_key)?;
        let connection = store::connect(self.root())?;
        authorize_run(&connection, &input.run_id, &hash)?;
        approvals::find(&connection, &input.approval_id, Some(&input.run_id))?
            .context("approval does not exist for this Run")
    }

    pub fn list_approvals(&self) -> Result<Vec<Approval>> {
        approvals::list(&store::connect(self.root())?)
    }

    pub fn pending_approval_count(&self) -> Result<usize> {
        approvals::pending_count(&store::connect(self.root())?)
    }

    pub fn decide_approval(
        &self,
        approval_id: &str,
        decision: ApprovalDecision,
        reason: Option<&str>,
    ) -> Result<Approval> {
        if let Some(reason) = reason {
            validate_text(reason, 2048, "Approval decision reason")?;
        }
        let mut connection = store::connect(self.root())?;
        let transaction = store::write(&mut connection)?;
        let approval = approvals::decide(&transaction, approval_id, decision, reason)?;
        store::commit(transaction)?;
        Ok(approval)
    }
}

fn authorize_run(connection: &Connection, run_id: &str, hash: &str) -> Result<()> {
    let run = agents::run_for_key(connection, hash)?;
    ensure!(
        run.is_some_and(|run| run.ready && run.id == run_id),
        "Run credential does not authorize this approval operation"
    );
    Ok(())
}
