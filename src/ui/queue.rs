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
        .title(lang.queue_title())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let items = app.visible_items();

    if items.is_empty() {
        let msg = Paragraph::new(lang.queue_empty()).block(block);
        frame.render_widget(msg, area);
        return;
    }

    let list_items: Vec<ListItem> = items
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let selected = i == app.selected_index;
            let title = d.title.as_deref().unwrap_or(&d.url);
            let marker = if selected { "▸" } else { " " };

            let style = if selected {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };

            ListItem::new(Line::from(vec![
                Span::styled(format!("{} ", marker), style),
                Span::styled(format!("{:<50}", title), style),
                Span::styled(
                    lang.status_pending().to_string(),
                    Style::default().fg(Color::DarkGray),
                ),
            ]))
        })
        .collect();

    let list = List::new(list_items).block(block);
    frame.render_widget(list, area);
}
