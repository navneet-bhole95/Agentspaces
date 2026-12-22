use anyhow::{Context, Result, ensure};
use rusqlite::params;

use crate::{
    ActivityReport, Bernard, BernardError, ReportActivity,
    model::now,
    store::{self, agents},
};

use super::{projects::validate_text, registration::key_hash};

impl Bernard {
    pub fn link_session(&self, id: &str, session: &str) -> Result<()> {
        validate_text(session, 512, "Session ID")?;
        let row = self.inspect_agent(id)?.context("Agent not found")?;
        ensure!(
            row.native_session_ref.is_none(),
            "Agent already has a native session"
        );
        match row.provider.as_deref() {
            Some("codex") => ensure!(
                uuid::Uuid::parse_str(session).is_ok(),
                "Expected Codex thread UUID"
            ),
            Some("opencode") => ensure!(
                session.starts_with("ses_")
                    && session.len() > 4
                    && session[4..].chars().all(|c| c.is_ascii_alphanumeric()),
                "Expected OpenCode session ID"
            ),
            _ => anyhow::bail!("Use a Claude hook or a supported Codex/OpenCode provider"),
        }
        crate::capture::verify_session(row.provider.as_deref().unwrap_or_default(), session)?;
        let mut conn = store::connect(self.root())?;
        let tx = store::write(&mut conn)?;
        let current = store::overview::inspect_agent(&tx, id)?.context("Agent not found")?;
        ensure!(
            current.run_id == row.run_id && current.native_session_ref.is_none(),
            "Run changed during session check"
        );
        tx.execute(
            "UPDATE runs SET native_session_ref=?1 WHERE id=?2",
            params![session, row.run_id],
        )?;
        store::commit(tx)
    }

    pub fn finish_agent(&self, id: &str, summary: &str) -> Result<ActivityReport> {
        validate_text(summary, 480, "Verification summary")?;
        let mut conn = store::connect(self.root())?;
        let tx = store::write(&mut conn)?;
        let row = store::overview::inspect_agent(&tx, id)?.context("Agent not found")?;
        ensure!(row.status != "completed", "Already completed");
        self.require_documents(&tx, &row)?;
        let at = now()?;
        tx.execute("UPDATE runs SET status='completed',status_reason=NULL,last_activity_summary=?1,
            last_activity_source='caller_reported',last_activity_at=?2,activity_version=activity_version+1 WHERE id=?3",
            params![format!("Owner verified: {summary}"),at,row.run_id])?;
        store::commit(tx)?;
        Ok(ActivityReport {
            run_id: row.run_id,
            activity_version: row.activity_version + 1,
            last_activity_at: at,
        })
    }

    pub fn report_activity(&self, input: ReportActivity) -> Result<ActivityReport> {
        ensure!(
            matches!(
                input.status.as_str(),
                "registered" | "working" | "blocked" | "completed"
            ),
            "invalid Run status"
        );
        validate_text(&input.activity, 512, "Activity summary")?;
        if let Some(reason) = &input.reason {
            validate_text(reason, 512, "Status reason")?;
        }
        ensure!(
            input.status != "blocked" || input.reason.is_some(),
            "blocked status requires a reason"
        );
        ensure!(
            input.expected_version >= 0,
            "expected activity version must be nonnegative"
        );
        if input.status == "completed" {
            let agent = self.graph_agent(&input.run_id, &input.registration_key)?;
            self.check_flow_reviews(&agent)?;
        }
        let hash = key_hash(&input.registration_key)?;
        let mut connection = store::connect(self.root())?;
        let transaction = store::write(&mut connection)?;
        let run = agents::run_for_key(&transaction, &hash)?
            .filter(|run| run.ready && run.id == input.run_id)
            .context("Run credential does not authorize this activity report")?;
        if input.status == "completed" {
            let row = store::overview::inspect_agent(&transaction, &run.agent_id)?
                .filter(|r| r.run_id == run.id)
                .context("Run changed during completion")?;
            self.require_documents(&transaction, &row)?;
        }
        let last_activity_at = now()?;
        let affected = store::sql(transaction.execute(
            "UPDATE runs SET status = ?1, status_reason = ?2, last_activity_summary = ?3,
             last_activity_at = ?4, last_activity_source = 'caller_reported', activity_version = activity_version + 1
             WHERE id = ?5 AND activity_version = ?6",
            params![input.status, input.reason, input.activity, last_activity_at, input.run_id, input.expected_version],
        ))?;
        if affected == 0 {
            return Err(BernardError::Conflict(
                "activity version changed. Call agent_workflow once and use its activity_version as expected_version if the update still applies",
            )
            .into());
        }
        store::commit(transaction)?;
        Ok(ActivityReport {
            run_id: run.id,
            activity_version: input.expected_version + 1,
            last_activity_at,
        })
    }
}
