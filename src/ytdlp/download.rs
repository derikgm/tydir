use crate::config::Config;

/// Represents a single download task to be passed to yt-dlp.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct DownloadItem {
    pub url: String,
    pub title: Option<String>,
    pub format: Option<String>,
    pub write_subs: bool,
    pub sub_langs: Option<String>,
    pub playlist_items: Option<String>,
}

/// Build the argument list for a yt-dlp download command.
/// Separated from execution so flags can be adjusted without touching process logic.
pub fn build_download_args(item: &DownloadItem, config: &Config) -> Vec<String> {
    let mut args = Vec::new();

    // Output template
    args.push("-o".to_string());
    args.push(
        config
            .download_dir
            .join("%(title)s.%(ext)s")
            .to_string_lossy()
            .to_string(),
    );

    // Format selection
    let fmt = item
        .format
        .as_deref()
        .unwrap_or(&config.default_format);
    args.push("-f".to_string());
    args.push(fmt.to_string());

    // Subtitles
    if item.write_subs || config.write_subs {
        args.push("--write-subs".to_string());
        let langs = item
            .sub_langs
            .as_deref()
            .unwrap_or(&config.sub_langs);
        args.push("--sub-langs".to_string());
        args.push(langs.to_string());
    }

    // Playlist items (e.g., "1-5" or "1,3,5")
    if let Some(ref items) = item.playlist_items {
        args.push("--playlist-items".to_string());
        args.push(items.clone());
    }

    // Progress output in a parseable format
    args.push("--newline".to_string());
    args.push("--progress-template".to_string());
    args.push("[tydir-progress] %(progress._percent_str)s %(progress._speed_str)s %(progress._eta_str)s".to_string());

    // URL goes last
    args.push(item.url.clone());

    args
}

