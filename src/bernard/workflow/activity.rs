use anyhow::{Context, Result, ensure};
use rusqlite::params;

use crate::{
    ActivityReport, Bernard, BernardError, ReportActivity,
    model::now,
    store::{self, agents},
};

use super::{projects::validate_text, registration::key_hash};

impl Bernard {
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
        let hash = key_hash(&input.registration_key)?;
        let mut connection = store::connect(self.root())?;
        let transaction = store::write(&mut connection)?;
        let run = agents::run_for_key(&transaction, &hash)?
            .filter(|run| run.ready && run.id == input.run_id)
            .context("Run credential does not authorize this activity report")?;
        let last_activity_at = now()?;
        let affected = store::sql(transaction.execute(
            "UPDATE runs SET status = ?1, status_reason = ?2, last_activity_summary = ?3,
             last_activity_at = ?4, last_activity_source = 'caller_reported', activity_version = activity_version + 1
             WHERE id = ?5 AND activity_version = ?6",
            params![input.status, input.reason, input.activity, last_activity_at, input.run_id, input.expected_version],
        ))?;
        if affected == 0 {
            return Err(BernardError::Conflict(
                "activity version changed; read the latest Run activity before retrying",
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
