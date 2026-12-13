mod approvals;
mod inspect;
mod overview;
pub use inspect::print_agent;
pub use overview::print_overview;

use std::io::stdout;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::Result;
use bernard::{AgentRow, Bernard};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};

const REFRESH: Duration = Duration::from_secs(2);

fn age(timestamp: i64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;
    let seconds = now.saturating_sub(timestamp).max(0) / 1000;
    if seconds < 60 {
        format!("{seconds}s ago")
    } else if seconds < 3600 {
        format!("{}m ago", seconds / 60)
    } else if seconds < 86400 {
        format!("{}h ago", seconds / 3600)
    } else {
        format!("{}d ago", seconds / 86400)
    }
}

fn value(value: &Option<String>) -> &str {
    value.as_deref().unwrap_or("Unavailable")
}
fn status(row: &AgentRow) -> &str {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;
    if row.status.eq_ignore_ascii_case("working")
        && now.saturating_sub(row.last_activity_at) >= 300_000
    {
        "Quiet"
    } else {
        &row.status
    }
}

pub(super) fn header(
    frame: &mut ratatui::Frame,
    area: ratatui::layout::Rect,
    section: &str,
    count: usize,
    pending: usize,
) {
    let section_title = vec![
        Span::styled(
            " AgentSpaces ",
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!(" / {section}"), Style::default().fg(Color::Gray)),
    ];
    let counts = Span::styled(
        format!(
            "{count} {}  ·  {pending} pending {}",
            if section == "Approvals" {
                if count == 1 { "request" } else { "requests" }
            } else if count == 1 {
                "agent"
            } else {
                "agents"
            },
            if pending == 1 {
                "approval"
            } else {
                "approvals"
            }
        ),
        Style::default().fg(if pending > 0 {
            Color::Yellow
        } else {
            Color::DarkGray
        }),
    );
    let title = if area.width < 72 {
        vec![
            Line::from(section_title),
            Line::from(vec![Span::raw(" "), counts]),
        ]
    } else {
        let mut line = section_title;
        line.push(Span::raw("    "));
        line.push(counts);
        vec![Line::from(line)]
    };
    frame.render_widget(
        Paragraph::new(title).block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(Style::default().fg(Color::DarkGray)),
        ),
        area,
    );
}
pub(super) fn footer(frame: &mut ratatui::Frame, area: ratatui::layout::Rect, text: &str) {
    frame.render_widget(
        Paragraph::new(format!(" {text}")).style(Style::default().fg(Color::Gray)),
        area,
    );
}
fn ordered_rows(rows: Vec<AgentRow>) -> Vec<AgentRow> {
    fn visit(index: usize, rows: &[AgentRow], seen: &mut [bool], order: &mut Vec<usize>) {
        if seen[index] {
            return;
        }
        seen[index] = true;
        order.push(index);
        for (child, row) in rows.iter().enumerate() {
            if row.parent_agent_id.as_deref() == Some(rows[index].agent_id.as_str()) {
                visit(child, rows, seen, order);
            }
        }
    }
    let mut seen = vec![false; rows.len()];
    let mut order = Vec::with_capacity(rows.len());
    for (i, row) in rows.iter().enumerate() {
        if !row
            .parent_agent_id
            .as_ref()
            .is_some_and(|parent| rows.iter().any(|candidate| &candidate.agent_id == parent))
        {
            visit(i, &rows, &mut seen, &mut order);
        }
    }
    for i in 0..rows.len() {
        visit(i, &rows, &mut seen, &mut order);
    }
    order.into_iter().map(|i| rows[i].clone()).collect()
}

struct ScreenGuard;
impl Drop for ScreenGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(stdout(), LeaveAlternateScreen);
    }
}

pub fn run(bernard: &Bernard) -> Result<()> {
    enable_raw_mode()?;
    let _guard = ScreenGuard;
    execute!(stdout(), EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    let mut rows = ordered_rows(bernard.overview()?);
    let mut selection: Option<String> = rows.first().map(|row| row.agent_id.clone());
    let mut pending = bernard.pending_approval_count()?;
    let mut inspected: Option<String> = None;
    let mut inspected_row: Option<AgentRow> = None;
    let mut last_refresh = Instant::now();
    loop {
        let selected = selection
            .as_ref()
            .and_then(|id| rows.iter().position(|row| &row.agent_id == id));
        terminal.draw(|frame| {
            let area = frame.area();
            let parts = Layout::vertical([
                Constraint::Length(3),
                Constraint::Min(1),
                Constraint::Length(1),
            ])
            .split(area);
            header(frame, parts[0], "All Spaces", rows.len(), pending);
            if let Some(id) = &inspected {
                let lines = match &inspected_row {
                    Some(row) => inspect::detail(row, bernard),
                    None => vec![format!("Agent {id} is no longer in the overview.")],
                };
                frame.render_widget(
                    Paragraph::new(lines.join("\n"))
                        .block(Block::default().title(" Inspect ").borders(Borders::ALL))
                        .wrap(Wrap { trim: false }),
                    parts[1],
                );
                footer(
                    frame,
                    parts[2],
                    "Esc Back   Q Close   ·   Continue in your coding client",
                );
            } else {
                overview::render(frame, parts[1], &rows, selected);
                let help = if rows.is_empty() {
                    "No registered agents. A Approvals   Q Close"
                } else {
                    "↑/↓ Select   Enter Inspect   A Approvals   Q Close"
                };
                footer(frame, parts[2], help);
            }
        })?;
        let timeout = REFRESH.saturating_sub(last_refresh.elapsed());
        if event::poll(timeout)?
            && let Event::Key(key) = event::read()?
        {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,
                KeyCode::Char('q') | KeyCode::Char('Q') => break,
                KeyCode::Esc if inspected.is_some() => inspected = None,
                KeyCode::Char('a') | KeyCode::Char('A') if inspected.is_none() => {
                    if approvals::run(bernard, &mut terminal)? {
                        break;
                    }
                    rows = ordered_rows(bernard.overview()?);
                    pending = bernard.pending_approval_count()?;
                    last_refresh = Instant::now();
                }
                KeyCode::Enter if inspected.is_none() => {
                    inspected = selection.clone();
                    inspected_row = match &inspected {
                        Some(id) => bernard.inspect_agent(id)?,
                        None => None,
                    };
                }
                KeyCode::Down | KeyCode::Char('j') if inspected.is_none() && !rows.is_empty() => {
                    let index = selected.map(|i| (i + 1).min(rows.len() - 1)).unwrap_or(0);
                    selection = Some(rows[index].agent_id.clone());
                }
                KeyCode::Up | KeyCode::Char('k') if inspected.is_none() && !rows.is_empty() => {
                    let index = selected.map(|i| i.saturating_sub(1)).unwrap_or(0);
                    selection = Some(rows[index].agent_id.clone());
                }
                _ => {}
            }
        }
        if last_refresh.elapsed() >= REFRESH {
            rows = ordered_rows(bernard.overview()?);
            pending = bernard.pending_approval_count()?;
            if selection.is_none() {
                selection = rows.first().map(|row| row.agent_id.clone());
            }
            inspected_row = match &inspected {
                Some(id) => bernard.inspect_agent(id)?,
                None => None,
            };
            last_refresh = Instant::now();
        }
    }
    Ok(())
}
