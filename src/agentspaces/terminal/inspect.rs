use super::{age, value};
use anyhow::Result;
use bernard::{AgentRow, Bernard};

pub(super) fn detail(row: &AgentRow) -> Vec<String> {
    vec![
        format!("Agent: {}", row.agent_id),
        format!("Run: {}", row.run_id),
        format!("Parent agent: {}", value(&row.parent_agent_id)),
        format!("Space: {}", row.space_slug),
        format!("Task: {}", row.task_slug),
        format!("Status: {}", row.status),
        format!("Status reason: {}", value(&row.status_reason)),
        format!(
            "Last activity: {} ({})",
            row.activity,
            age(row.last_activity_at)
        ),
        format!("Activity source: {}", row.activity_source),
        format!("Provider: {}", value(&row.provider)),
        format!("Surface: {}", value(&row.surface)),
        format!(
            "Native session reference: {}",
            value(&row.native_session_ref)
        ),
        "Capture: Unavailable".to_string(),
    ]
}

pub fn print_agent(bernard: &Bernard, id: &str) -> Result<()> {
    let row = bernard
        .inspect_agent(id)?
        .ok_or_else(|| anyhow::anyhow!("agent not found: {id}"))?;
    for line in detail(&row) {
        println!("{line}");
    }
    Ok(())
}
