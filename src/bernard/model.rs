use std::{
    fmt,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

#[derive(Debug)]
pub enum BernardError {
    Busy,
    IncompleteDocuments(String),
    ResumeChoice(String),
    Conflict(&'static str),
    Provisioning(anyhow::Error),
    WorkspaceIntegrity(anyhow::Error),
}

impl fmt::Display for BernardError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ResumeChoice(options) => write!(
                output,
                "Existing Task agents (id, client, state): {options}"
            ),
            Self::IncompleteDocuments(message) => output.write_str(message),
            Self::Busy => output.write_str("workspace database is busy; retry the operation"),
            Self::Conflict(reason) => write!(output, "{reason}"),
            Self::Provisioning(error) => write!(
                output,
                "agent provisioning failed; retry with the same registration key: {error:#}"
            ),
            Self::WorkspaceIntegrity(error) => {
                write!(output, "workspace integrity error: {error:#}")
            }
        }
    }
}

impl std::error::Error for BernardError {}

#[derive(Debug, Clone, Serialize)]
pub struct Space {
    pub id: String,
    pub slug: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Task {
    pub id: String,
    pub space_id: String,
    pub slug: String,
    pub title: String,
    pub kind: String,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegisterAgent {
    pub space: String,
    pub task: String,
    pub activity: String,
    pub registration_key: String,
    pub parent_agent_id: Option<String>,
    pub role: Option<String>,
    pub provider: Option<String>,
    pub surface: Option<String>,
    pub native_session_ref: Option<String>,
    pub resume_agent_id: Option<String>,
    pub previous_run_key: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Repository {
    pub name: String,
    pub repo_key: String,
    pub order_path: Option<PathBuf>,
    pub approved_revision: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_review: Option<serde_json::Value>,
    pub path: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
pub struct Registration {
    pub document_issues: Vec<String>,
    pub order_actions: Vec<serde_json::Value>,
    pub repositories: Vec<Repository>,
    pub agent_id: String,
    pub run_id: String,
    pub activity_version: i64,
    pub parent_agent_id: Option<String>,
    pub space_id: String,
    pub space_slug: String,
    pub space_title: String,
    pub task_id: String,
    pub task_slug: String,
    pub task_title: String,
    pub task_kind: String,
    pub role: String,
    pub parent_role: Option<String>,
    pub parent_status: Option<String>,
    pub space_path: PathBuf,
    pub task_path: PathBuf,
    pub space_brief_path: PathBuf,
    pub task_brief_path: PathBuf,
    pub agent_path: PathBuf,
    pub assignment_path: PathBuf,
    pub todo_path: PathBuf,
    pub memory_path: PathBuf,
    pub pact_path: PathBuf,
    /// Complete workspace policy only. Large policies must be read from pact_path.
    pub pact_text: Option<String>,
    pub engineering_path: PathBuf,
    pub role_path: PathBuf,
    pub workflow_path: PathBuf,
    pub qa_path: PathBuf,
    pub docs_path: PathBuf,
    pub templates_path: PathBuf,
    /// Legacy approved Space guidance for repo-free Tasks only.
    pub order_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentRow {
    pub agent_id: String,
    pub run_id: String,
    pub parent_agent_id: Option<String>,
    pub space_slug: String,
    pub task_slug: String,
    pub status: String,
    pub status_reason: Option<String>,
    pub activity: String,
    pub last_activity_at: i64,
    pub activity_source: String,
    pub activity_version: i64,
    pub provider: Option<String>,
    pub surface: Option<String>,
    pub native_session_ref: Option<String>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReportActivity {
    pub run_id: String,
    pub registration_key: String,
    pub expected_version: i64,
    pub status: String,
    pub activity: String,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ActivityReport {
    pub run_id: String,
    pub activity_version: i64,
    pub last_activity_at: i64,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequestApproval {
    pub run_id: String,
    pub registration_key: String,
    pub request_key: String,
    pub scope: String,
    pub rationale: String,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckApproval {
    pub run_id: String,
    pub registration_key: String,
    pub approval_id: String,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum ApprovalDecision {
    Approve,
    Reject,
}

impl ApprovalDecision {
    pub(crate) fn stored_value(self) -> &'static str {
        match self {
            Self::Approve => "approve",
            Self::Reject => "reject",
        }
    }

    pub(crate) fn status(self) -> &'static str {
        match self {
            Self::Approve => "approved",
            Self::Reject => "rejected",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Approval {
    pub id: String,
    pub task_id: String,
    pub space_slug: String,
    pub task_slug: String,
    pub requester_agent_id: String,
    pub requester_run_id: String,
    pub scope: String,
    pub rationale: String,
    pub status: String,
    pub created_at: i64,
    pub decided_at: Option<i64>,
    pub decision_reason: Option<String>,
    pub activity_version: i64,
}

pub(crate) fn now() -> anyhow::Result<i64> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_millis()
        .try_into()?)
}
