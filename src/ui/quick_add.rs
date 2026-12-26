use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

use crate::app::App;

/// Renders the "quick add" modal as a centered popup over the current view.
/// The popup accepts one or more URLs, one per line, so a whole playlist can
/// be pasted at once.
pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let lang = app.lang;

    let width = area.width.min(78).max(30);
    let height = 12.min(area.height.max(3));

    let popup = centered(area, width, height);

    // Clear the area behind the popup so the content underneath does not
    // bleed through.
    frame.render_widget(Clear, popup);

    let block = Block::default()
        .title(lang.quick_add_title())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan))
        .style(Style::default().bg(Color::Black));

    let inner = block.inner(popup);

    let hint = Paragraph::new(lang.quick_add_hint())
        .style(Style::default().fg(Color::DarkGray))
        .wrap(Wrap { trim: true });

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(2)])
        .split(inner);

    let input = Paragraph::new(app.url_input.as_str())
        .style(Style::default().fg(Color::White))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(lang.quick_add_input_title()),
        );

    frame.render_widget(input, chunks[0]);
    frame.render_widget(hint, chunks[1]);

    // Place the cursor at the end of the current input.
    let cursor_x = chunks[0].x + 1 + app.url_input.len() as u16;
    let cursor_y = chunks[0].y + 1;
    frame.set_cursor_position((cursor_x.min(chunks[0].right() - 1), cursor_y));

    frame.render_widget(block, popup);
}

/// Computes a centered rectangle of the given size inside `area`.
fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let w = width.min(area.width);
    let h = height.min(area.height);
    Rect {
        x: area.x + (area.width.saturating_sub(w)) / 2,
        y: area.y + (area.height.saturating_sub(h)) / 2,
        width: w,
        height: h,
    }
}

/// Helper kept for future use: a styled line used in the popup header.
#[allow(dead_code)]
fn header_line(text: &str) -> Line<'static> {
    Line::from(Span::styled(
        text.to_string(),
        Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
    ))
}
