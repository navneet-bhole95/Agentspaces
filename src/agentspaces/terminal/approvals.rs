use bernard::Approval;
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
};

pub(super) fn list(frame: &mut Frame, area: Rect, approvals: &[Approval], selected: Option<usize>) {
    let items: Vec<ListItem> = approvals
        .iter()
        .map(|a| {
            ListItem::new(Line::from(format!(
                "{}  {}/{}  {}",
                a.id.get(..8).unwrap_or(&a.id),
                a.space_slug,
                a.task_slug,
                a.status
            )))
        })
        .collect();
    let mut state = ListState::default().with_selected(selected);
    frame.render_stateful_widget(
        List::new(items)
            .block(Block::default().title(" Approvals ").borders(Borders::ALL))
            .highlight_symbol("> ")
            .highlight_style(
                Style::default()
                    .fg(Color::White)
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD),
            ),
        area,
        &mut state,
    );
}

pub(super) fn detail(
    frame: &mut Frame,
    area: Rect,
    approval: Option<&Approval>,
    id: &str,
    confirmation: Option<&str>,
    error: Option<&str>,
    scroll: u16,
) {
    let content = match approval {
        Some(a) => format!(
            "Task: {}/{} ({})\nID: {}\nRequested by: {} (run {})\nScope: {}\nRationale: {}\nStatus: {}\nDecision reason: {}",
            a.space_slug,
            a.task_slug,
            a.task_id,
            a.id,
            a.requester_agent_id,
            a.requester_run_id,
            a.scope,
            a.rationale,
            a.status,
            a.decision_reason.as_deref().unwrap_or("None")
        ),
        None => format!("Approval {id} is no longer available."),
    };
    let content = if let Some(action) = confirmation {
        format!("{content}\n\nConfirm {action}? Press Y to confirm or Esc to cancel.")
    } else if let Some(message) = error {
        format!("{content}\n\nDecision failed: {message}")
    } else {
        content
    };
    frame.render_widget(
        Paragraph::new(content)
            .block(Block::default().title(" Approval ").borders(Borders::ALL))
            .wrap(Wrap { trim: false })
            .scroll((scroll, 0)),
        area,
    );
}

fn confirmed_decision(confirmation: Option<bool>, selected_status: Option<&str>) -> Option<bool> {
    confirmation.filter(|_| selected_status == Some("pending"))
}

pub(super) fn run(
    bernard: &bernard::Bernard,
    terminal: &mut ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stdout>>,
) -> anyhow::Result<bool> {
    use bernard::ApprovalDecision;
    use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
    use ratatui::{
        layout::{Constraint, Layout},
        widgets::Paragraph,
    };
    use std::time::Instant;
    let mut approvals = bernard.list_approvals()?;
    let mut selected_id: Option<String> = approvals.first().map(|a| a.id.clone());
    let mut inspecting = false;
    let mut confirmation: Option<bool> = None;
    let mut scroll: u16 = 0;
    let mut error: Option<String> = None;
    let mut refreshed = Instant::now();
    loop {
        let selected = selected_id
            .as_ref()
            .and_then(|id| approvals.iter().position(|a| &a.id == id));
        terminal.draw(|frame| {
            let parts = Layout::vertical([
                Constraint::Length(3),
                Constraint::Min(1),
                Constraint::Length(1),
            ])
            .split(frame.area());
            super::header(
                frame,
                parts[0],
                "Approvals",
                approvals.len(),
                approvals.iter().filter(|a| a.status == "pending").count(),
            );
            if inspecting {
                let approval = selected.and_then(|index| approvals.get(index));
                detail(
                    frame,
                    parts[1],
                    approval,
                    selected_id.as_deref().unwrap_or(""),
                    confirmation.map(|approve| if approve { "approval" } else { "rejection" }),
                    error.as_deref(),
                    scroll,
                );
                let help = if confirmation == Some(true) {
                    "Y Confirm APPROVAL   Esc Cancel   ↑/↓ Scroll"
                } else if confirmation == Some(false) {
                    "Y Confirm REJECTION   Esc Cancel   ↑/↓ Scroll"
                } else if approval.is_some_and(|a| a.status == "pending") {
                    "A Approve   R Reject   ↑/↓ Scroll   Esc Back"
                } else {
                    "↑/↓ Scroll   Esc Back   Q Close"
                };
                super::footer(frame, parts[2], help);
            } else {
                list(frame, parts[1], &approvals, selected);
                frame.render_widget(
                    Paragraph::new(if approvals.is_empty() {
                        "No approvals. Esc Back   Q Close"
                    } else {
                        "↑/↓ Select   Enter Inspect   Esc Back   Q Close"
                    }),
                    parts[2],
                );
            }
        })?;
        if event::poll(super::REFRESH.saturating_sub(refreshed.elapsed()))?
            && let Event::Key(key) = event::read()?
        {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    return Ok(true);
                }
                KeyCode::Char('q') | KeyCode::Char('Q') => return Ok(true),
                KeyCode::Esc if confirmation.is_some() => {
                    confirmation = None;
                    error = None;
                }
                KeyCode::Esc if inspecting => {
                    inspecting = false;
                    scroll = 0;
                    error = None;
                }
                KeyCode::Esc => return Ok(false),
                KeyCode::Enter if !inspecting && selected.is_some() => {
                    inspecting = true;
                    scroll = 0;
                }
                KeyCode::Down | KeyCode::Char('j') if inspecting => {
                    scroll = scroll.saturating_add(1)
                }
                KeyCode::Up | KeyCode::Char('k') if inspecting => scroll = scroll.saturating_sub(1),
                KeyCode::Down | KeyCode::Char('j') if !inspecting && !approvals.is_empty() => {
                    let i = selected
                        .map(|i| (i + 1).min(approvals.len() - 1))
                        .unwrap_or(0);
                    selected_id = Some(approvals[i].id.clone());
                }
                KeyCode::Up | KeyCode::Char('k') if !inspecting && !approvals.is_empty() => {
                    let i = selected.map(|i| i.saturating_sub(1)).unwrap_or(0);
                    selected_id = Some(approvals[i].id.clone());
                }
                KeyCode::Char('a') | KeyCode::Char('A')
                    if inspecting
                        && confirmation.is_none()
                        && selected.is_some_and(|i| approvals[i].status == "pending") =>
                {
                    confirmation = Some(true);
                    error = None;
                }
                KeyCode::Char('r') | KeyCode::Char('R')
                    if inspecting
                        && confirmation.is_none()
                        && selected.is_some_and(|i| approvals[i].status == "pending") =>
                {
                    confirmation = Some(false);
                    error = None;
                }
                KeyCode::Char('y') | KeyCode::Char('Y') if confirmation.is_some() => {
                    let decision = confirmed_decision(
                        confirmation.take(),
                        selected.map(|i| approvals[i].status.as_str()),
                    );
                    if let (Some(id), Some(approve)) = (&selected_id, decision) {
                        match bernard.decide_approval(
                            id,
                            if approve {
                                ApprovalDecision::Approve
                            } else {
                                ApprovalDecision::Reject
                            },
                            None,
                        ) {
                            Ok(_) => {
                                error = None;
                                approvals = bernard.list_approvals()?;
                                refreshed = Instant::now();
                            }
                            Err(e) => {
                                error = Some(format!("{e:#}"));
                                approvals = bernard.list_approvals()?;
                                refreshed = Instant::now();
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        if refreshed.elapsed() >= super::REFRESH {
            approvals = bernard.list_approvals()?;
            if confirmation.is_some()
                && confirmed_decision(
                    confirmation,
                    selected_id
                        .as_ref()
                        .and_then(|id| approvals.iter().find(|a| &a.id == id))
                        .map(|a| a.status.as_str()),
                )
                .is_none()
            {
                confirmation = None;
                error = Some("Approval is no longer pending; no decision was sent.".to_string());
            }
            refreshed = Instant::now();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::confirmed_decision;
    #[test]
    fn confirmation_requires_selected_pending_approval() {
        assert_eq!(confirmed_decision(Some(true), Some("pending")), Some(true));
        assert_eq!(
            confirmed_decision(Some(false), Some("pending")),
            Some(false)
        );
        assert_eq!(confirmed_decision(None, Some("pending")), None);
        assert_eq!(confirmed_decision(Some(true), Some("approved")), None);
        assert_eq!(confirmed_decision(Some(false), None), None);
    }
}
