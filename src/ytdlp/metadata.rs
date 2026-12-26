use serde::Deserialize;

use super::runner;

/// Represents video/playlist metadata from yt-dlp --dump-json.
/// Fields are Option<T> to tolerate schema changes across yt-dlp versions.
#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct VideoInfo {
    pub id: Option<String>,
    pub title: Option<String>,
    pub duration: Option<f64>,
    pub uploader: Option<String>,
    pub webpage_url: Option<String>,
    pub thumbnail: Option<String>,
    #[serde(rename = "_type")]
    pub entry_type: Option<String>,
    /// Present when querying a playlist
    pub playlist_id: Option<String>,
    pub playlist_index: Option<u32>,
}

/// Fetch metadata for a single video URL without downloading.
pub fn fetch_metadata(bin: &str, url: &str) -> Result<VideoInfo, String> {
    let output = runner::run_ytdlp(bin, &["--dump-json", "--no-download", url])
        .map_err(|e| format!("Failed to run yt-dlp: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("yt-dlp error: {stderr}"));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str(&stdout).map_err(|e| format!("Failed to parse JSON: {e}"))
}

/// Fetch metadata for all items in a playlist without downloading.
/// Uses --flat-playlist for speed (fewer fields but much faster).
pub fn fetch_playlist_info(bin: &str, url: &str) -> Result<Vec<VideoInfo>, String> {
    let output = runner::run_ytdlp(
        bin,
        &["--flat-playlist", "--dump-json", "--no-download", url],
    )
    .map_err(|e| format!("Failed to run yt-dlp: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("yt-dlp error: {stderr}"));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut items = Vec::new();

    // yt-dlp outputs one JSON object per line for playlists
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        match serde_json::from_str::<VideoInfo>(line) {
            Ok(info) => items.push(info),
            Err(e) => eprintln!("Warning: failed to parse playlist entry: {e}"),
        }
    }

    Ok(items)
}

