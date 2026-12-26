use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub download_dir: PathBuf,
    pub db_path: PathBuf,
    pub ytdlp_bin: String,
    pub default_format: String,
    pub write_subs: bool,
    pub sub_langs: String,
}

impl Default for Config {
    fn default() -> Self {
        let base = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        Self {
            download_dir: base.join("downloads"),
            db_path: base.join("tydir.db"),
            ytdlp_bin: "yt-dlp".to_string(),
            default_format: "bestvideo+bestaudio/best".to_string(),
            write_subs: false,
            sub_langs: "en,es".to_string(),
        }
    }
}

impl Config {
    pub fn ensure_dirs(&self) -> std::io::Result<()> {
        if !self.download_dir.exists() {
            std::fs::create_dir_all(&self.download_dir)?;
        }
        Ok(())
    }
}

