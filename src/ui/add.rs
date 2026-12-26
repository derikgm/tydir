use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::Span,
    widgets::{Block, Borders, Paragraph},
};

use crate::app::App;

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let lang = app.lang;

    let block = Block::default()
        .title(lang.add_title())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let input = Paragraph::new(app.url_input.as_str())
        .style(Style::default().fg(Color::White))
        .block(block);

    frame.render_widget(input, area);

    // Show cursor at end of input
    frame.set_cursor_position((
        area.x + 1 + app.url_input.len() as u16,
        area.y + 1,
    ));
}

/// Unused import guard: `Span` is referenced for future placeholder rendering.
#[allow(dead_code)]
fn _span_guard() -> Span<'static> {
    Span::raw("")
}
