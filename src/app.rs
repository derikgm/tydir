use serde::{Deserialize, Serialize};

use crate::i18n::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Downloads,
    Queue,
    History,
    Add,
}

impl Tab {
    pub const ALL: [Tab; 4] = [Tab::Downloads, Tab::Queue, Tab::History, Tab::Add];

    /// Returns the translated title for this tab.
    pub fn title(&self, lang: Lang) -> String {
        match self {
            Tab::Downloads => lang.tab_downloads().to_string(),
            Tab::Queue => lang.tab_queue().to_string(),
            Tab::History => lang.tab_history().to_string(),
            Tab::Add => lang.tab_add().to_string(),
        }
    }

    pub fn next(&self) -> Tab {
        let idx = Tab::ALL.iter().position(|t| t == self).unwrap_or(0);
        Tab::ALL[(idx + 1) % Tab::ALL.len()]
    }

    pub fn prev(&self) -> Tab {
        let idx = Tab::ALL.iter().position(|t| t == self).unwrap_or(0);
        Tab::ALL[(idx + Tab::ALL.len() - 1) % Tab::ALL.len()]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub enum DownloadStatus {
    Pending,
    Downloading,
    Completed,
    Failed,
    Cancelled,
}

#[allow(dead_code)]
impl DownloadStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Pending => "pending",
            Self::Downloading => "downloading",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn from_str_loose(s: &str) -> Self {
        match s {
            "downloading" => Self::Downloading,
            "completed" => Self::Completed,
            "failed" => Self::Failed,
            "cancelled" => Self::Cancelled,
            _ => Self::Pending,
        }
    }
}

/// Record that maps to the SQLite downloads table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadRecord {
    pub id: String,
    pub url: String,
    pub title: Option<String>,
    pub status: String,
    pub progress: f64,
    pub speed: Option<String>,
    pub eta: Option<String>,
    pub format: Option<String>,
    pub file_path: Option<String>,
    pub playlist_id: Option<String>,
    pub error_msg: Option<String>,
}

pub struct App {
    pub active_tab: Tab,
    pub should_quit: bool,
    pub downloads: Vec<DownloadRecord>,
    pub selected_index: usize,
    pub url_input: String,
    pub status_message: Option<String>,
    pub lang: Lang,
    /// Whether the quick-add modal is open.
    pub quick_add_open: bool,
    /// Section to restore when the quick-add modal is closed.
    pub tab_before_quick_add: Tab,
}

#[allow(dead_code)]
impl App {
    pub fn new() -> Self {
        Self {
            active_tab: Tab::Downloads,
            should_quit: false,
            downloads: Vec::new(),
            selected_index: 0,
            url_input: String::new(),
            status_message: None,
            lang: Lang::Es,
            quick_add_open: false,
            tab_before_quick_add: Tab::Downloads,
        }
    }

    /// Opens the quick-add modal from any section.
    pub fn open_quick_add(&mut self) {
        self.tab_before_quick_add = self.active_tab;
        self.quick_add_open = true;
        self.url_input.clear();
    }

    /// Closes the quick-add modal and returns to the previous section.
    pub fn close_quick_add(&mut self) {
        self.quick_add_open = false;
        self.url_input.clear();
        self.active_tab = self.tab_before_quick_add;
    }

    pub fn toggle_lang(&mut self) {
        self.lang = self.lang.next();
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn next_tab(&mut self) {
        self.active_tab = self.active_tab.next();
        self.selected_index = 0;
    }

    pub fn prev_tab(&mut self) {
        self.active_tab = self.active_tab.prev();
        self.selected_index = 0;
    }

    pub fn select_next(&mut self) {
        let len = self.visible_items_len();
        if len > 0 && self.selected_index < len - 1 {
            self.selected_index += 1;
        }
    }

    pub fn select_prev(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    fn visible_items_len(&self) -> usize {
        match self.active_tab {
            Tab::Downloads => self.downloads.iter().filter(|d| d.status == "downloading" || d.status == "pending").count(),
            Tab::Queue => self.downloads.iter().filter(|d| d.status == "pending").count(),
            Tab::History => self.downloads.iter().filter(|d| d.status == "completed" || d.status == "failed" || d.status == "cancelled").count(),
            Tab::Add => 0,
        }
    }

    /// Returns the items visible in the current tab, in display order.
    pub fn visible_items(&self) -> Vec<&DownloadRecord> {
        match self.active_tab {
            Tab::Downloads => self
                .downloads
                .iter()
                .filter(|d| d.status == "downloading" || d.status == "pending")
                .collect(),
            Tab::Queue => self
                .downloads
                .iter()
                .filter(|d| d.status == "pending")
                .collect(),
            Tab::History => self
                .downloads
                .iter()
                .filter(|d| {
                    d.status == "completed" || d.status == "failed" || d.status == "cancelled"
                })
                .collect(),
            Tab::Add => Vec::new(),
        }
    }

    /// The currently highlighted record, if any.
    pub fn selected_record(&self) -> Option<&DownloadRecord> {
        self.visible_items().get(self.selected_index).copied()
    }

    pub fn set_status(&mut self, msg: impl Into<String>) {
        self.status_message = Some(msg.into());
    }

    pub fn clear_status(&mut self) {
        self.status_message = None;
    }
}

