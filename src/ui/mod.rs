pub mod add;
pub mod detail;
pub mod downloads;
pub mod history;
pub mod layout;
pub mod queue;
pub mod quick_add;

use ratatui::Frame;

use crate::app::App;
use layout::render_layout;

pub fn draw(frame: &mut Frame, app: &App) {
    render_layout(frame, app);
}

