use std::process::{Command, Output};

/// Central wrapper for all yt-dlp invocations.
/// If yt-dlp changes its binary name or requires global flags,
/// this is the single place to update.
pub fn run_ytdlp(bin: &str, args: &[&str]) -> std::io::Result<Output> {
    Command::new(bin).args(args).output()
}

/// Spawn yt-dlp as a child process (for downloads that need streaming progress).
#[allow(dead_code)]
pub fn spawn_ytdlp(bin: &str, args: &[&str]) -> std::io::Result<std::process::Child> {
    Command::new(bin)
        .args(args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
}

