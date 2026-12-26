use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::app::App;

/// Detail panel shown at the bottom of the screen, describing the
/// currently selected item.
pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let lang = app.lang;

    let block = Block::default()
        .title(lang.detail_title())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let Some(rec) = app.selected_record() else {
        let para = Paragraph::new("").block(block);
        frame.render_widget(para, area);
        return;
    };

    let id = rec.id.chars().take(12).collect::<String>();
    let format = rec.format.as_deref().unwrap_or("-");
    let subs = lang.sub_langs_display();
    let path = rec.file_path.as_deref().unwrap_or("-");
    let title = rec.title.as_deref().unwrap_or(&rec.url);

    let line1 = Line::from(vec![
        Span::styled(format!("{} ", lang.detail_id()), Style::default().fg(Color::Gray)),
        Span::styled(id, Style::default().fg(Color::White)),
        Span::raw("  ·  "),
        Span::styled(
            format!("{} ", lang.detail_format()),
            Style::default().fg(Color::Gray),
        ),
        Span::styled(format.to_string(), Style::default().fg(Color::White)),
        Span::raw("  ·  "),
        Span::styled(
            format!("{} ", lang.detail_subs()),
            Style::default().fg(Color::Gray),
        ),
        Span::styled(subs.to_string(), Style::default().fg(Color::White)),
    ]);

    let line2 = Line::from(vec![
        Span::styled(
            format!("{} ", lang.detail_path()),
            Style::default().fg(Color::Gray),
        ),
        Span::styled(path.to_string(), Style::default().fg(Color::White)),
        Span::raw("  ·  "),
        Span::styled(
            format!("{} ", lang.detail_retries()),
            Style::default().fg(Color::Gray),
        ),
        Span::styled("0", Style::default().fg(Color::White)),
        Span::raw("  ·  "),
        Span::styled(
            lang.detail_log().to_string(),
            Style::default().fg(Color::DarkGray),
        ),
    ]);

    let line3 = Line::from(Span::styled(
        title.to_string(),
        Style::default().fg(Color::Yellow),
    ));

    let para = Paragraph::new(vec![line1, line2, line3]).block(block);
    frame.render_widget(para, area);
}

