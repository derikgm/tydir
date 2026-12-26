mod app;
mod config;
mod db;
mod i18n;
mod ui;
mod ytdlp;

use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use rusqlite::Connection;
use uuid::Uuid;

use app::{App, DownloadRecord, Tab};
use config::Config;
use db::{operations, schema};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::default();
    config.ensure_dirs()?;

    let conn = Connection::open(&config.db_path)?;
    schema::init_db(&conn)?;

    let mut app = App::new();
    app.downloads = operations::get_all_downloads(&conn).unwrap_or_default();

    let mut terminal = ratatui::init();

    loop {
        terminal.draw(|frame| ui::draw(frame, &app))?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                handle_key(&mut app, key.code, &conn, &config);
            }
        }

        if app.should_quit {
            break;
        }
    }

    ratatui::restore();
    Ok(())
}

fn handle_key(app: &mut App, code: KeyCode, conn: &Connection, config: &Config) {
    // While the quick-add modal is open, every key goes to it.
    if app.quick_add_open {
        match code {
            KeyCode::Esc => app.close_quick_add(),
            KeyCode::Enter => {
                if !app.url_input.trim().is_empty() {
                    add_url(app, conn, config);
                    app.close_quick_add();
                    // add_url switches to the queue view; close_quick_add
                    // restores the previous tab, so set it again afterwards.
                    app.active_tab = Tab::Queue;
                    app.selected_index = 0;
                }
            }
            KeyCode::Backspace => {
                app.url_input.pop();
            }
            KeyCode::Char(c) => app.url_input.push(c),
            _ => {}
        }
        return;
    }

    // The "Add" section has its own always-visible input, so it captures text.
    let typing = app.active_tab == Tab::Add;

    match code {
        KeyCode::Char('q') => {
            if typing {
                app.url_input.push('q');
            } else {
                app.quit();
            }
        }
        KeyCode::Char('a') => {
            if typing {
                app.url_input.push('a');
            } else {
                app.open_quick_add();
            }
        }
        KeyCode::Char('l') => {
            if typing {
                app.url_input.push('l');
            } else {
                app.toggle_lang();
            }
        }
        KeyCode::Esc => {
            if typing {
                app.active_tab = Tab::Downloads;
                app.url_input.clear();
            } else {
                app.quit();
            }
        }
        // Up/Down switch between sections (topbar navigation).
        KeyCode::Up => app.prev_tab(),
        KeyCode::Down => app.next_tab(),
        // Tab/arrows kept as secondary shortcuts.
        KeyCode::Tab | KeyCode::Right => app.next_tab(),
        KeyCode::BackTab | KeyCode::Left => app.prev_tab(),
        // j/k move the selection inside the current list.
        KeyCode::Char('j') => app.select_next(),
        KeyCode::Char('k') => app.select_prev(),
        KeyCode::Enter => {
            if typing && !app.url_input.trim().is_empty() {
                add_url(app, conn, config);
            }
        }
        KeyCode::Backspace => {
            if typing {
                app.url_input.pop();
            }
        }
        KeyCode::Char(c) => {
            if typing {
                app.url_input.push(c);
            }
        }
        _ => {}
    }
}

fn add_url(app: &mut App, conn: &Connection, config: &Config) {
    let url = app.url_input.trim().to_string();
    if url.is_empty() {
        return;
    }

    app.set_status(app.lang.msg_fetching(&url));

    // Try fetching as single video first
    let bin = &config.ytdlp_bin;
    match ytdlp::metadata::fetch_metadata(bin, &url) {
        Ok(info) => {
            let record = DownloadRecord {
                id: Uuid::new_v4().to_string(),
                url: info.webpage_url.unwrap_or(url.clone()),
                title: info.title,
                status: "pending".to_string(),
                progress: 0.0,
                speed: None,
                eta: None,
                format: Some(config.default_format.clone()),
                file_path: None,
                playlist_id: info.playlist_id,
                error_msg: None,
            };

            if let Err(e) = operations::insert_download(conn, &record) {
                app.set_status(app.lang.msg_db_error(&e.to_string()));
                return;
            }
            app.downloads.push(record);
            app.url_input.clear();
            app.active_tab = Tab::Queue;
            app.set_status(app.lang.msg_added_to_queue());

            // Spawn download in background
            spawn_download(app, conn, config);
        }
        Err(_) => {
            // Might be a playlist, try flat-playlist
            match ytdlp::metadata::fetch_playlist_info(bin, &url) {
                Ok(items) => {
                    let count = items.len();
                    for item in items {
                        let record = DownloadRecord {
                            id: Uuid::new_v4().to_string(),
                            url: item.webpage_url.unwrap_or_else(|| {
                                format!("https://www.youtube.com/watch?v={}", item.id.as_deref().unwrap_or(""))
                            }),
                            title: item.title,
                            status: "pending".to_string(),
                            progress: 0.0,
                            speed: None,
                            eta: None,
                            format: Some(config.default_format.clone()),
                            file_path: None,
                            playlist_id: item.playlist_id.clone(),
                            error_msg: None,
                        };
                        let _ = operations::insert_download(conn, &record);
                        app.downloads.push(record);
                    }
                    app.url_input.clear();
                    app.active_tab = Tab::Queue;
                    app.set_status(app.lang.msg_playlist_added(count));
                    spawn_download(app, conn, config);
                }
                Err(e) => {
                    app.set_status(app.lang.msg_error(&e));
                }
            }
        }
    }
}

fn spawn_download(app: &mut App, conn: &Connection, config: &Config) {
    let pending: Vec<_> = app
        .downloads
        .iter()
        .filter(|d| d.status == "pending")
        .cloned()
        .collect();

    for item in pending {
        let dl_item = ytdlp::download::DownloadItem {
            url: item.url.clone(),
            title: item.title.clone(),
            format: item.format.clone(),
            write_subs: config.write_subs,
            sub_langs: Some(config.sub_langs.clone()),
            playlist_items: None,
        };

        let args = ytdlp::download::build_download_args(&dl_item, config);
        let bin = config.ytdlp_bin.clone();
        let item_id = item.id.clone();

        // Update status to downloading
        let _ = operations::update_status(conn, &item_id, "downloading", None);
        if let Some(d) = app.downloads.iter_mut().find(|d| d.id == item_id) {
            d.status = "downloading".to_string();
        }

        // Spawn yt-dlp process
        std::thread::spawn(move || {
            let args_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
            match ytdlp::runner::run_ytdlp(&bin, &args_refs) {
                Ok(output) => {
                    if output.status.success() {
                        // Parse final progress line if available
                        let stdout = String::from_utf8_lossy(&output.stdout);
                        let (progress, speed, eta) = parse_progress_output(&stdout);
                        // We'd need the conn here, but for now just log
                        eprintln!(
                            "[{}] Download completed. progress={} speed={} eta={}",
                            item_id, progress, speed, eta
                        );
                    } else {
                        let stderr = String::from_utf8_lossy(&output.stderr);
                        eprintln!("[{}] Download failed: {}", item_id, stderr);
                    }
                }
                Err(e) => {
                    eprintln!("[{}] Failed to spawn yt-dlp: {}", item_id, e);
                }
            }
        });
    }
}

/// Parse yt-dlp --progress-template output lines.
fn parse_progress_output(stdout: &str) -> (f64, String, String) {
    let mut progress = 0.0;
    let mut speed = String::new();
    let mut eta = String::new();

    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix("[tydir-progress] ") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            if parts.len() >= 1 {
                // Parse percentage like "45.2%"
                let pct_str = parts[0].trim_end_matches('%');
                progress = pct_str.parse::<f64>().unwrap_or(0.0);
            }
            if parts.len() >= 2 {
                speed = parts[1].to_string();
            }
            if parts.len() >= 3 {
                eta = parts[2..].join(" ");
            }
        }
    }

    (progress, speed, eta)
}