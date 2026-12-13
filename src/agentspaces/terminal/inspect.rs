use super::{age, value};
use anyhow::Result;
use bernard::{AgentRow, Bernard};

pub(super) fn detail(row: &AgentRow, bernard: &Bernard) -> Vec<String> {
    let capture = match bernard.capture_status(&row.run_id) {
        Ok(status) => format!(
            "Capture: {} · {} messages · last sync {}{}{}",
            status.status,
            status.messages,
            status.checked_at.map(age).unwrap_or_else(|| "never".into()),
            status
                .detail
                .map(|detail| format!(" · {detail}"))
                .unwrap_or_default(),
            status
                .rex_status
                .map(|state| format!(" · Rex {state}"))
                .unwrap_or_default(),
        ),
        Err(error) => format!("Capture: unavailable · {error}"),
    };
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
        capture,
    ]
}

pub fn print_agent(bernard: &Bernard, id: &str) -> Result<()> {
    let row = bernard
        .inspect_agent(id)?
        .ok_or_else(|| anyhow::anyhow!("agent not found: {id}"))?;
    for line in detail(&row, bernard) {
        println!("{line}");
    }
    Ok(())
}
