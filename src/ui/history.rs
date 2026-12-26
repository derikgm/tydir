use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
};

use crate::app::App;

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let lang = app.lang;

    let block = Block::default()
        .title(lang.history_title())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let items = app.visible_items();

    if items.is_empty() {
        let msg = Paragraph::new(lang.history_empty()).block(block);
        frame.render_widget(msg, area);
        return;
    }

    let list_items: Vec<ListItem> = items
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let selected = i == app.selected_index;
            let title = d.title.as_deref().unwrap_or(&d.url);

            let (status_text, status_color) = match d.status.as_str() {
                "completed" => (lang.status_completed().to_string(), Color::Green),
                "failed" => (lang.status_failed().to_string(), Color::Red),
                _ => (lang.status_cancelled().to_string(), Color::DarkGray),
            };

            let marker = if selected { "▸" } else { " " };
            let style = if selected {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(status_color)
            };

            ListItem::new(Line::from(vec![
                Span::styled(format!("{} ", marker), style),
                Span::styled(format!("{:<20}", status_text), style),
                Span::styled(format!("{}", title), Style::default().fg(Color::White)),
            ]))
        })
        .collect();

    let list = List::new(list_items).block(block);
    frame.render_widget(list, area);
}
