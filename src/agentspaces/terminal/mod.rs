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
    use overview::Mode;
    let mut tree = overview::Tree::default();
    tree.refresh(bernard);
    let mut pending = bernard.pending_approval_count()?;
    let mut inspected: Option<String> = None;
    let mut inspected_row: Option<AgentRow> = None;
    let mut last_refresh = Instant::now();
    loop {
        terminal.draw(|frame| {
            let area = frame.area();
            let parts = Layout::vertical([
                Constraint::Length(3),
                Constraint::Min(1),
                Constraint::Length(1),
            ])
            .split(area);

            if let Some(id) = &inspected {
                header(frame, parts[0], "Agent", 1, pending);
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
                tree.draw(frame, pending);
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

                    tree.refresh(bernard);
                    pending = bernard.pending_approval_count()?;
                    last_refresh = Instant::now();
                }
                KeyCode::Enter if inspected.is_none() => {
                    inspected = tree.enter(bernard);
                    inspected_row = match &inspected {
                        Some(id) => bernard.historical_agent(id).ok(),
                        None => None,
                    };
                }
                KeyCode::Down | KeyCode::Char('j') if inspected.is_none() => tree.step(1),
                KeyCode::Up | KeyCode::Char('k') if inspected.is_none() => tree.step(-1),
                KeyCode::PageDown if inspected.is_none() => tree.step(10),
                KeyCode::PageUp if inspected.is_none() => tree.step(-10),
                KeyCode::Home if inspected.is_none() => tree.step(isize::MIN),
                KeyCode::End if inspected.is_none() => tree.step(isize::MAX),
                KeyCode::Char('s' | 'S') if inspected.is_none() => {
                    tree.switch(bernard, Mode::Spaces)
                }
                KeyCode::Char('t' | 'T') if inspected.is_none() => {
                    tree.switch(bernard, Mode::Tasks)
                }
                KeyCode::Char('g' | 'G') if inspected.is_none() => {
                    tree.switch(bernard, Mode::Agents)
                }
                KeyCode::Char('r' | 'R') | KeyCode::Esc if inspected.is_none() => {
                    tree.switch(bernard, Mode::Recent)
                }
                _ => {}
            }
        }
        if last_refresh.elapsed() >= REFRESH {
            tree.refresh(bernard);
            pending = bernard.pending_approval_count().unwrap_or(pending);
            inspected_row = match &inspected {
                Some(id) => bernard.historical_agent(id).ok(),
                None => None,
            };
            last_refresh = Instant::now();
        }
    }
    Ok(())
}
