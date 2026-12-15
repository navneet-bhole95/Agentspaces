use super::{age, status, value};
use anyhow::Result;
use bernard::Bernard;
use bernard::{AgentRow, Browser, Group};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState},
};
use std::collections::HashMap;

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
const PAGE: usize = 25;
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum Mode {
    #[default]
    Recent,
    Spaces,
    Tasks,
    Agents,
}
#[derive(Default)]
pub(super) struct Tree {
    mode: Mode,
    rows: Vec<Item>,
    selected: usize,
    branches: HashMap<String, bool>,
    offsets: HashMap<String, usize>,
    pub warning: Option<String>,
}
enum Action {
    Branch(bool),
    Inspect,
    Page(String, usize),
    Empty,
}
struct Item {
    id: String,
    action: Action,
    prefix: String,
    label: String,
    state: String,
    note: String,
    time: String,
    depth: usize,
}
fn edge(last: bool) -> &'static str {
    if last { "└── " } else { "├── " }
}
fn continuation(last: bool) -> &'static str {
    if last { "    " } else { "│   " }
}

impl Tree {
    pub fn refresh(&mut self, b: &Bernard) {
        let selection = self.rows.get(self.selected).map(|e| e.id.clone());
        match b.browse(|db| self.load(db)) {
            Ok(rows) => {
                self.warning = None;
                self.selected = selection
                    .and_then(|id| rows.iter().position(|e| e.id == id))
                    .unwrap_or(self.selected.min(rows.len().saturating_sub(1)));
                self.rows = rows;
            }
            Err(e) => self.warning = Some(format!("Refresh failed · {e}")),
        }
    }
    fn load(&self, db: &Browser<'_>) -> Result<Vec<Item>> {
        let mut rows = vec![];
        let skip = self.offset("root");
        match self.mode {
            Mode::Recent | Mode::Spaces => {
                let recent = self.mode == Mode::Recent;
                let group = db.spaces(skip, if recent { 5 } else { PAGE })?;
                self.page(&mut rows, "root", "", skip, false);
                for s in group.rows {
                    let open = self.group(&mut rows, &s, "", recent && s.children <= 6);
                    if open {
                        self.tasks(db, &mut rows, Some(&s.id))?
                    }
                }
                if group.more && !recent {
                    self.page(&mut rows, "root", "", skip, true)
                }
            }
            Mode::Tasks => self.tasks(db, &mut rows, None)?,
            Mode::Agents => self.agents(db, &mut rows, None, "")?,
        }
        Ok(rows)
    }
    fn offset(&self, id: &str) -> usize {
        self.offsets.get(id).copied().unwrap_or_default()
    }
    fn page(&self, rows: &mut Vec<Item>, owner: &str, prefix: &str, offset: usize, forward: bool) {
        if !forward && offset == 0 {
            return;
        }
        let to = if forward {
            offset + PAGE
        } else {
            offset.saturating_sub(PAGE)
        };
        let label = if forward {
            format!("Next page  ·  from {}", to + 1)
        } else {
            format!("Previous page  ·  from {}", to + 1)
        };
        rows.push(Item {
            id: format!("{owner}/{to}"),
            action: Action::Page(owner.to_owned(), to),
            prefix: prefix.into(),
            label,
            state: String::new(),
            note: String::new(),
            time: String::new(),
            depth: 3,
        });
    }
    fn group(&self, rows: &mut Vec<Item>, g: &Group, prefix: &str, default: bool) -> bool {
        let task = g.task.is_some();
        let open = g.children > 0 && self.branches.get(&g.id).copied().unwrap_or(default);
        let unit = if task { "agent" } else { "task" };
        let state = if g.children == 0 {
            format!("No {unit}s")
        } else if !open {
            format!(
                "{} {unit}{}",
                g.children,
                if g.children == 1 { "" } else { "s" }
            )
        } else {
            String::new()
        };
        let name = g.task.as_ref().unwrap_or(&g.space);
        let label = if self.mode == Mode::Tasks {
            format!("{} / {name}", g.space)
        } else {
            name.clone()
        };
        let arrow = if open {
            "▼"
        } else if g.children == 0 {
            "·"
        } else {
            "▶"
        };
        rows.push(Item {
            id: g.id.clone(),
            action: if g.children == 0 {
                Action::Empty
            } else {
                Action::Branch(open)
            },
            prefix: format!("{prefix}{arrow} "),
            label,
            state,
            note: if &g.title == name {
                String::new()
            } else {
                g.title.clone()
            },
            time: age(g.recent),
            depth: usize::from(task),
        });
        open
    }
    fn tasks(&self, db: &Browser<'_>, rows: &mut Vec<Item>, space: Option<&str>) -> Result<()> {
        let owner = space.unwrap_or("root");
        let skip = self.offset(owner);
        let tasks = db.tasks(space, skip, PAGE)?;
        let pad = if space.is_some() { "  " } else { "" };
        self.page(rows, owner, pad, skip, false);
        for (index, t) in tasks.rows.iter().enumerate() {
            let last = index + 1 == tasks.rows.len() && !tasks.more;
            let prefix = if space.is_some() { edge(last) } else { "" };
            let auto = self.mode == Mode::Recent && t.children <= 8 && rows.len() < 55;
            if self.group(rows, t, prefix, auto) {
                self.agents(
                    db,
                    rows,
                    Some(&t.id),
                    if space.is_some() {
                        continuation(last)
                    } else {
                        ""
                    },
                )?;
            }
        }
        if tasks.more {
            self.page(rows, owner, pad, skip, true)
        }
        Ok(())
    }
    fn agents(
        &self,
        db: &Browser<'_>,
        rows: &mut Vec<Item>,
        task: Option<&str>,
        prefix: &str,
    ) -> Result<()> {
        let owner = task.unwrap_or("root");
        let skip = self.offset(owner);
        let page = db.agents(task, skip, PAGE)?;
        self.page(rows, owner, prefix, skip, false);
        // A parent may be on another page. Retain its ID instead of dropping the child.
        let list = if task.is_some() {
            ordered(page.rows)
        } else {
            page.rows
        };
        for (index, a) in list.iter().enumerate() {
            let branch = if task.is_some() {
                format!("{prefix}{}", edge(index + 1 == list.len() && !page.more))
            } else {
                String::new()
            };
            let parent = a
                .parent_agent_id
                .as_deref()
                .map(|id| format!("↳ {}  ", short_id(id)))
                .unwrap_or_default();
            let summary = a.status_reason.as_deref().unwrap_or(&a.activity);
            let note = if task.is_some() {
                summary.into()
            } else {
                format!("{} / {}  ·  {summary}", a.space_slug, a.task_slug)
            };
            let provider = match a.provider.as_deref() {
                Some("codex") => "Codex",
                Some("opencode") => "OpenCode",
                Some("claude" | "claude-code") => "Claude",
                other => other.unwrap_or("Agent"),
            };
            rows.push(Item {
                id: a.agent_id.clone(),
                action: Action::Inspect,
                prefix: branch,
                label: format!("{}  {provider}  {parent}", short_id(&a.agent_id)),
                state: status(a).into(),
                note,
                time: age(a.last_activity_at),
                depth: 2,
            });
        }
        if page.more {
            self.page(rows, owner, prefix, skip, true)
        }
        Ok(())
    }
    pub fn step(&mut self, d: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(d)
            .min(self.rows.len().saturating_sub(1));
    }
    pub fn switch(&mut self, b: &Bernard, mode: Mode) {
        self.mode = if self.mode == mode {
            Mode::Recent
        } else {
            mode
        };
        self.offsets.clear();
        self.branches.clear();
        self.rows.clear();
        self.selected = 0;
        self.refresh(b);
    }
    pub fn enter(&mut self, b: &Bernard) -> Option<String> {
        let row = self.rows.get(self.selected)?;
        match &row.action {
            Action::Inspect => return Some(row.id.clone()),
            Action::Branch(open) => {
                self.branches.insert(row.id.clone(), !*open);
            }
            Action::Page(owner, to) => {
                let prev = if *to > 0 { 1 } else { 0 };
                let start = if owner == "root" {
                    0
                } else {
                    self.rows.iter().position(|e| &e.id == owner)? + 1
                };
                self.offsets.insert(owner.clone(), *to);
                self.refresh(b);
                self.selected = (start + prev).min(self.rows.len().saturating_sub(1));
                return None;
            }
            Action::Empty => return None,
        }
        self.refresh(b);
        None
    }
    pub fn draw(&self, frame: &mut Frame, pending: usize) {
        let area = frame.area();
        let compact = area.width < 86;
        let [head, body, detail, footer] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Min(1),
            Constraint::Length(
                if area.height >= 10 && (compact || self.warning.is_some()) {
                    2
                } else {
                    0
                },
            ),
            Constraint::Length(if compact { 3 } else { 2 }),
        ])
        .areas(area);
        let bold = Style::default().add_modifier(Modifier::BOLD);
        let cyan = bold.fg(Color::Cyan);
        let dim = Style::default().fg(Color::Gray);
        let amber = bold.fg(Color::Yellow);
        let title = match self.mode {
            Mode::Recent => "Recent spaces",
            Mode::Spaces => "All spaces",
            Mode::Tasks => "All tasks",
            Mode::Agents => "All agents · incl. archived",
        };
        let alert = if pending == 0 {
            String::new()
        } else {
            format!(
                "   {pending} pending approval{}",
                if pending == 1 { "" } else { "s" }
            )
        };
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(" AgentSpaces", bold),
                Span::styled(format!(" / {title}"), dim),
                Span::styled(alert, amber),
            ]))
            .block(divider(Borders::BOTTOM)),
            head,
        );
        if self.rows.is_empty() {
            frame.render_widget(
                Paragraph::new(self.warning.as_deref().unwrap_or(match self.mode {
                    Mode::Agents => " No registered agents yet",
                    Mode::Tasks => " No tasks yet",
                    _ => " No spaces yet  ·  agentspaces space create <name>",
                })),
                body,
            );
        } else {
            let height = body.height as usize;
            let first = self.selected.saturating_sub(height.saturating_sub(1));
            let data = self
                .rows
                .iter()
                .enumerate()
                .skip(first)
                .take(height)
                .map(|(index, e)| {
                    let accent = match e.depth {
                        0 => cyan,
                        1 => bold,
                        3 => amber,
                        _ => Style::default(),
                    };
                    let color = match e.state.to_ascii_lowercase().as_str() {
                        "working" => bold.fg(Color::LightGreen),
                        "blocked" => amber,
                        "completed" => Style::default().fg(Color::Green),
                        _ => dim,
                    };
                    // Legacy consoles quantize the teal highlight into their 16-color palette.
                    let (accent, color, dim) = if index == self.selected {
                        let light = bold.fg(Color::White);
                        (light, light, light)
                    } else {
                        (accent, color, dim)
                    };
                    let mut state = e.state.clone();
                    if e.depth == 2
                        && let Some(c) = state.get_mut(..1)
                    {
                        c.make_ascii_uppercase()
                    }
                    Row::new(vec![
                        Cell::from(Line::from(vec![
                            Span::styled(e.prefix.clone(), dim),
                            Span::styled(e.label.clone(), accent),
                        ])),
                        Cell::from(state).style(color),
                        Cell::from(e.note.clone()).style(dim),
                        Cell::from(e.time.clone()).style(dim),
                    ])
                });
            let widths = if area.width < 76 {
                [
                    Constraint::Min(10),
                    Constraint::Length(13),
                    Constraint::Length(0),
                    Constraint::Length(9),
                ]
            } else {
                [
                    Constraint::Percentage(38),
                    Constraint::Length(14),
                    Constraint::Min(12),
                    Constraint::Length(10),
                ]
            };
            let table = Table::new(data, widths)
                .column_spacing(1)
                .highlight_symbol("› ")
                .row_highlight_style(
                    Style::default()
                        .bg(Color::Rgb(0, 45, 67))
                        .add_modifier(Modifier::BOLD),
                );
            frame.render_stateful_widget(
                table,
                body,
                &mut TableState::default().with_selected(Some(self.selected - first)),
            );
            if detail.height > 0 {
                let e = &self.rows[self.selected];
                let context = if e.note.is_empty() {
                    format!(" {}  {}", e.label, e.state)
                } else {
                    format!(" {}", e.note)
                };
                frame.render_widget(
                    Paragraph::new(self.warning.as_deref().unwrap_or(&context))
                        .block(divider(Borders::TOP)),
                    detail,
                );
            }
        }
        let action = match self.rows.get(self.selected).map(|r| &r.action) {
            Some(Action::Inspect) => "Inspect",
            Some(Action::Branch(true)) => "Fold",
            Some(Action::Page(..)) => "Page",
            Some(Action::Branch(false)) => "Expand",
            _ => "Select",
        };
        let shortcuts = [
            ("↑↓", "Move"),
            ("Enter", action),
            ("S", "Spaces"),
            ("T", "Tasks"),
            ("G", "Agents"),
            ("R", "Recent"),
            ("A", "Approvals"),
            ("Q", "Quit"),
        ];
        let line = |part: &[(&str, &str)]| {
            Line::from(
                part.iter()
                    .flat_map(|(k, v)| {
                        [
                            Span::styled(format!(" {k} "), amber),
                            Span::styled(format!("{v} "), dim),
                        ]
                    })
                    .collect::<Vec<_>>(),
            )
        };
        let lines = if compact {
            vec![line(&shortcuts[..4]), line(&shortcuts[4..])]
        } else {
            vec![line(&shortcuts)]
        };
        frame.render_widget(Paragraph::new(lines).block(divider(Borders::TOP)), footer);
    }
}
fn divider(side: Borders) -> Block<'static> {
    Block::default()
        .borders(side)
        .border_style(Style::default().fg(Color::DarkGray))
}
// Only order the bounded page. No recursive walks, even for corrupt parent cycles.
fn ordered(rows: Vec<AgentRow>) -> Vec<AgentRow> {
    let mut result = Vec::with_capacity(rows.len());
    let mut rest = rows;
    while !rest.is_empty() {
        let pos = rest
            .iter()
            .position(|r| {
                r.parent_agent_id
                    .as_ref()
                    .is_none_or(|id| !rest.iter().any(|x| x.agent_id == *id))
            })
            .unwrap_or(0);
        result.push(rest.remove(pos));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};
    #[test]
    fn small_branches_and_pages_are_navigable() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let b = Bernard::init(dir.path())?;
        let db = rusqlite::Connection::open(dir.path().join("state.sqlite3"))?;
        db.execute_batch("WITH RECURSIVE ids(i) AS (VALUES(1) UNION ALL SELECT i+1 FROM ids WHERE i<30)
            INSERT INTO spaces(id,slug,title,created_at,ready_at) SELECT 's'||i,'space-'||i,'Demo',i,i FROM ids;
            WITH RECURSIVE ids(i) AS (VALUES(1) UNION ALL SELECT i+1 FROM ids WHERE i<51)
            INSERT INTO tasks(id,space_id,slug,title,kind,created_at,ready_at) SELECT 't'||i,'s30','task-'||i,'Task','delivery',i,i FROM ids;")?;
        let mut tree = Tree::default();
        tree.refresh(&b);
        assert_eq!(tree.rows.len(), 5);
        assert_eq!(tree.rows[0].id, "s30");
        tree.enter(&b);
        assert_eq!(tree.rows.len(), 31);
        assert_eq!(tree.rows[1].id, "t51");
        tree.step(26);
        tree.enter(&b);
        assert_eq!(tree.rows[tree.selected].id, "t26");
        tree.step(-1);
        tree.enter(&b);
        assert_eq!(tree.rows[tree.selected].id, "t51");
        tree.switch(&b, Mode::Tasks);
        tree.step(isize::MAX);
        tree.enter(&b);
        tree.step(isize::MAX);
        tree.enter(&b);
        assert_eq!(tree.rows[tree.selected].id, "t1");
        for width in [32, 60, 80, 100, 120] {
            let mut term = Terminal::new(TestBackend::new(width, 16))?;
            term.draw(|frame| tree.draw(frame, 1))?;
            let text: String = term
                .backend()
                .buffer()
                .content()
                .iter()
                .map(|c| c.symbol())
                .collect();
            assert!(text.contains("All tasks"));
            if width >= 60 {
                assert!(text.contains("task-1"))
            }
        }
        tree.switch(&b, Mode::Spaces);
        tree.step(isize::MAX);
        tree.enter(&b);
        assert_eq!(tree.rows.last().unwrap().id, "s1");
        tree.switch(&b, Mode::Agents);
        assert!(tree.rows.is_empty());
        tree.step(-1);
        assert!(tree.enter(&b).is_none());
        Ok(())
    }
}
