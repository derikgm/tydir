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
        .title(" Descargas ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let items = app.visible_items();

    if items.is_empty() {
        let msg = Paragraph::new(lang.downloads_empty()).block(block);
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
                "downloading" => {
                    let pct = d.progress as u16;
                    let speed = d.speed.as_deref().unwrap_or("");
                    let eta = d.eta.as_deref().unwrap_or("");
                    let mut s = format!("{}%", pct);
                    if !speed.is_empty() {
                        s.push_str(&format!("  {}", speed));
                    }
                    if !eta.is_empty() {
                        s.push_str(&format!("  ETA {}", eta));
                    }
                    (s, Color::Green)
                }
                "pending" => (lang.status_pending().to_string(), Color::DarkGray),
                "completed" => (lang.status_completed().to_string(), Color::Green),
                "failed" => (lang.status_failed().to_string(), Color::Red),
                "cancelled" => (lang.status_cancelled().to_string(), Color::DarkGray),
                _ => (d.status.clone(), Color::White),
            };

            let marker = if selected { "▸" } else { " " };

            let bar_width = 10u16;
            let filled = ((d.progress as u16).min(100) * bar_width) / 100;
            let bar = format!("{}{}", "█".repeat(filled as usize), "░".repeat((bar_width - filled) as usize));

            let title_style = if selected {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };

            let line = Line::from(vec![
                Span::styled(format!("{} ", marker), title_style),
                Span::styled(format!("{:<40}", title), title_style),
                Span::styled(format!("{} ", bar), Style::default().fg(Color::Cyan)),
                Span::styled(format!("{:<22}", status_text), Style::default().fg(status_color)),
            ]);
            ListItem::new(line)
        })
        .collect();

    let list = List::new(list_items).block(block);
    frame.render_widget(list, area);
}
