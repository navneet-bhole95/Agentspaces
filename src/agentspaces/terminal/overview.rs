use super::{age, status, value};
use anyhow::Result;
use bernard::{AgentRow, Bernard};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{
        Block, Borders, Cell, List, ListItem, ListState, Paragraph, Row, Table, TableState, Wrap,
    },
};

pub fn print_overview(bernard: &Bernard) -> Result<()> {
    eprintln!("Workspace: {}", bernard.root().display());
    println!("Agent\tSpace\tTask\tStatus\tLast activity\tActivity source\tParent");
    for row in bernard.overview()? {
        println!(
            "{}\t{}\t{}\t{}\t{} ({})\t{}\t{}",
            short_id(&row.agent_id),
            row.space_slug,
            row.task_slug,
            row.status,
            row.activity,
            age(row.last_activity_at),
            row.activity_source,
            value(&row.parent_agent_id)
        );
    }
    Ok(())
}
fn short_id(id: &str) -> &str {
    id.get(..8).unwrap_or(id)
}
pub(super) fn render(frame: &mut Frame, area: Rect, rows: &[AgentRow], selected: Option<usize>) {
    let mut working = 0;
    let mut quiet = 0;
    let mut blocked = 0;
    for row in rows {
        match status(row).to_ascii_lowercase().as_str() {
            "working" => working += 1,
            "quiet" => quiet += 1,
            "blocked" => blocked += 1,
            _ => {}
        }
    }
    let title = format!(" Agents · Working {working} · Quiet {quiet} · Blocked {blocked} ");
    let block = Block::default()
        .title(title)
        .borders(Borders::TOP)
        .border_style(Style::default().fg(Color::DarkGray));
    let show_preview = selected.and_then(|i| rows.get(i)).is_some() && area.height >= 7;
    let list_height = ((if area.width < 100 {
        rows.len() * 3 + 1
    } else {
        rows.len() * 2 + 3
    }) as u16)
        .min(area.height.saturating_sub(2));
    let (list_area, preview_area) = if show_preview {
        let parts = Layout::vertical([
            Constraint::Length(list_height),
            Constraint::Length(2),
            Constraint::Min(0),
        ])
        .split(area);
        (parts[0], Some(parts[1]))
    } else {
        (area, None)
    };
    if let (Some(preview), Some(row)) = (preview_area, selected.and_then(|i| rows.get(i))) {
        let summary = row.status_reason.as_deref().unwrap_or(&row.activity);
        frame.render_widget(
            Paragraph::new(format!(
                " {} · {} · {}",
                short_id(&row.agent_id),
                status(row),
                summary
            ))
            .block(
                Block::default()
                    .borders(Borders::TOP)
                    .border_style(Style::default().fg(Color::DarkGray)),
            ),
            preview,
        );
    }
    let highlight = Style::default()
        .fg(Color::White)
        .bg(Color::DarkGray)
        .add_modifier(Modifier::BOLD);
    if rows.is_empty() {
        frame.render_widget(
            Paragraph::new(
                "No agents registered yet. Start work in your coding client to see activity here.",
            )
            .block(block)
            .wrap(Wrap { trim: true }),
            area,
        );
    } else if area.width < 100 {
        let items: Vec<ListItem> = rows
            .iter()
            .map(|r| {
                ListItem::new(vec![
                    Line::from(format!(
                        "{}{}  ·  {}  ·  {}",
                        if r.parent_agent_id.is_some() {
                            "  "
                        } else {
                            ""
                        },
                        short_id(&r.agent_id),
                        status(r),
                        age(r.last_activity_at)
                    )),
                    Line::from(format!(
                        "  Space: {}  Task: {}  ·  {}",
                        r.space_slug, r.task_slug, r.activity
                    )),
                    Line::from(""),
                ])
            })
            .collect();
        frame.render_stateful_widget(
            List::new(items)
                .block(block)
                .highlight_symbol("> ")
                .highlight_style(highlight),
            list_area,
            &mut ListState::default().with_selected(selected),
        );
    } else {
        let header = Row::new(["Agent", "Space", "Task", "Status", "Last activity"])
            .style(
                Style::default()
                    .fg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD),
            )
            .bottom_margin(1);
        let data = rows.iter().map(|r| {
            Row::new(vec![
                Cell::from(format!(
                    "{}{}",
                    if r.parent_agent_id.is_some() {
                        "  "
                    } else {
                        ""
                    },
                    short_id(&r.agent_id)
                )),
                Cell::from(r.space_slug.clone()),
                Cell::from(r.task_slug.clone()),
                Cell::from(status(r).to_string()),
                Cell::from(format!("{} · {}", r.activity, age(r.last_activity_at))),
            ])
            .height(2)
        });
        frame.render_stateful_widget(
            Table::new(
                data,
                [
                    Constraint::Percentage(16),
                    Constraint::Percentage(14),
                    Constraint::Percentage(16),
                    Constraint::Percentage(13),
                    Constraint::Percentage(41),
                ],
            )
            .header(header)
            .block(block)
            .row_highlight_style(highlight)
            .highlight_symbol("> "),
            list_area,
            &mut TableState::default().with_selected(selected),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn agent_rows_render_parent_first_at_narrow_and_wide_sizes() -> Result<()> {
        let parent = AgentRow {
            agent_id: "parent-id".into(),
            run_id: "parent-run".into(),
            parent_agent_id: None,
            space_slug: "helpdesk".into(),
            task_slug: "visibility".into(),
            status: "blocked".into(),
            status_reason: Some("Awaiting decision".into()),
            activity: "Requested approval".into(),
            last_activity_at: 0,
            activity_source: "caller_reported".into(),
            activity_version: 1,
            provider: None,
            surface: None,
            native_session_ref: None,
        };
        let child = AgentRow {
            agent_id: "children-id".into(),
            run_id: "child-run".into(),
            parent_agent_id: Some(parent.agent_id.clone()),
            ..parent.clone()
        };
        let rows = super::super::ordered_rows(vec![child, parent]);

        for (width, height) in [(60, 20), (80, 24), (100, 30), (120, 40)] {
            let mut terminal = Terminal::new(TestBackend::new(width, height))?;
            terminal.draw(|frame| {
                let [header, body] =
                    ratatui::layout::Layout::vertical([Constraint::Length(3), Constraint::Min(1)])
                        .areas(frame.area());
                super::super::header(frame, header, "All Spaces", rows.len(), 1);
                render(frame, body, &rows, Some(0));
            })?;
            let screen: String = terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect();
            let parent = screen
                .find("parent-i")
                .expect("parent ID should be visible");
            let child = screen.find("children").expect("child ID should be visible");
            assert!(parent < child);
            assert!(screen.contains("helpdesk"));
            assert!(screen.contains("visibility"));
            assert!(screen.contains("Awaiting decision"));
            assert!(screen.contains("1 pending approval"));
            if width >= 100 {
                assert!(screen.contains("Last activity"));
            } else {
                assert!(screen.contains("Space: helpdesk"));
            }
        }
        Ok(())
    }
}
