use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::app::{App, Tab};

use super::{add, detail, downloads, history, queue};

/// Overall layout, matching the design in `contexto.txt`:
///
/// ```text
/// ┌─ tydir ─────────────── 4 trabajos · 2 activos ─── ↓ 1.2 MiB/s ─┐
/// │ [A]ñadir  [Q] Cola  [L] Listas  [S] Subtítulos  [C] Config  [?] Ayuda │
/// ├──────────────────────────────────────────────────────────────────┤
/// │  ...content...                                                    │
/// ├──────────────────────────────────────────────────────────────────┤
/// │ DETALLE   id: ...                                                 │
/// ├──────────────────────────────────────────────────────────────────┤
/// │ ↑↓ navegar  ↵ expandir  ...                                        │
/// └──────────────────────────────────────────────────────────────────┘
/// ```
pub fn render_layout(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // title bar with stats
            Constraint::Length(1), // topbar with tabs
            Constraint::Min(10),  // main content
            Constraint::Length(4), // detail panel
            Constraint::Length(1), // help bar
        ])
        .split(frame.area());

    render_title_bar(frame, app, chunks[0]);
    render_topbar(frame, app, chunks[1]);

    match app.active_tab {
        Tab::Downloads => downloads::render(frame, app, chunks[2]),
        Tab::Queue => queue::render(frame, app, chunks[2]),
        Tab::History => history::render(frame, app, chunks[2]),
        Tab::Add => add::render(frame, app, chunks[2]),
    }

    detail::render(frame, app, chunks[3]);
    render_help_bar(frame, app, chunks[4]);
}

/// Top title bar: app name on the left, job counters and speed on the right.
fn render_title_bar(frame: &mut Frame, app: &App, area: Rect) {
    let total = app.downloads.len();
    let active = app
        .downloads
        .iter()
        .filter(|d| d.status == "downloading" || d.status == "pending")
        .count();
    let speed = app
        .downloads
        .iter()
        .filter(|d| d.status == "downloading")
        .filter_map(|d| d.speed.as_deref())
        .next()
        .unwrap_or("-");

    let left = Span::styled(
        " tydir ",
        Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
    );
    let mid = Span::styled(
        format!(" {} ", app.lang.header_jobs(total, active)),
        Style::default().fg(Color::White),
    );
    let right = Span::styled(
        format!(" {} ", app.lang.header_speed(speed)),
        Style::default().fg(Color::Green),
    );

    let line = Line::from(vec![left, mid, right]);
    let para = Paragraph::new(line).alignment(Alignment::Left);
    frame.render_widget(para, area);
}

/// Horizontal tab bar, matching the mockup.
fn render_topbar(frame: &mut Frame, app: &App, area: Rect) {
    let mut spans: Vec<Span> = Vec::new();

    for tab in Tab::ALL {
        let active = tab == app.active_tab;
        let style = if active {
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Gray)
        };
        spans.push(Span::styled(format!(" {} ", tab.title(app.lang)), style));
        spans.push(Span::raw(" "));
    }

    // Extra entries from the mockup that are not implemented yet, but shown
    // so the bar matches the intended design.
    spans.push(Span::styled(
        format!(" {} ", app.lang.tab_config()),
        Style::default().fg(Color::Gray),
    ));
    spans.push(Span::raw(" "));
    spans.push(Span::styled(
        format!(" {} ", app.lang.tab_help()),
        Style::default().fg(Color::Gray),
    ));

    let line = Line::from(spans);
    let para = Paragraph::new(line).block(Block::default().borders(Borders::TOP));
    frame.render_widget(para, area);
}

/// Bottom help bar listing the available key bindings.
fn render_help_bar(frame: &mut Frame, app: &App, area: Rect) {
    let para = Paragraph::new(app.lang.help_bar()).style(Style::default().fg(Color::DarkGray));
    frame.render_widget(para, area);
}

