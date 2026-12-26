use chrono::Utc;
use rusqlite::{params, Connection, Result};

use crate::app::DownloadRecord;

/// Insert a new download record into the database.
pub fn insert_download(conn: &Connection, rec: &DownloadRecord) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO downloads (id, url, title, status, progress, speed, eta, format, file_path, playlist_id, error_msg, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            rec.id,
            rec.url,
            rec.title,
            rec.status,
            rec.progress,
            rec.speed,
            rec.eta,
            rec.format,
            rec.file_path,
            rec.playlist_id,
            rec.error_msg,
            now,
            now,
        ],
    )?;
    Ok(())
}

/// Update progress and speed for an active download.
#[allow(dead_code)]
pub fn update_progress(
    conn: &Connection,
    id: &str,
    progress: f64,
    speed: Option<&str>,
    eta: Option<&str>,
) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE downloads SET progress = ?1, speed = ?2, eta = ?3, updated_at = ?4 WHERE id = ?5",
        params![progress, speed, eta, now, id],
    )?;
    Ok(())
}

/// Change the status of a download.
pub fn update_status(conn: &Connection, id: &str, status: &str, error_msg: Option<&str>) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE downloads SET status = ?1, error_msg = ?2, updated_at = ?3 WHERE id = ?4",
        params![status, error_msg, now, id],
    )?;
    Ok(())
}

/// Load all downloads with a given status.
#[allow(dead_code)]
pub fn get_downloads_by_status(conn: &Connection, status: &str) -> Result<Vec<DownloadRecord>> {
    let mut stmt = conn.prepare(
        "SELECT id, url, title, status, progress, speed, eta, format, file_path, playlist_id, error_msg
         FROM downloads WHERE status = ?1 ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map(params![status], |row| {
        Ok(DownloadRecord {
            id: row.get(0)?,
            url: row.get(1)?,
            title: row.get(2)?,
            status: row.get(3)?,
            progress: row.get(4)?,
            speed: row.get(5)?,
            eta: row.get(6)?,
            format: row.get(7)?,
            file_path: row.get(8)?,
            playlist_id: row.get(9)?,
            error_msg: row.get(10)?,
        })
    })?;
    rows.collect()
}

/// Load all downloads regardless of status.
pub fn get_all_downloads(conn: &Connection) -> Result<Vec<DownloadRecord>> {
    let mut stmt = conn.prepare(
        "SELECT id, url, title, status, progress, speed, eta, format, file_path, playlist_id, error_msg
         FROM downloads ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(DownloadRecord {
            id: row.get(0)?,
            url: row.get(1)?,
            title: row.get(2)?,
            status: row.get(3)?,
            progress: row.get(4)?,
            speed: row.get(5)?,
            eta: row.get(6)?,
            format: row.get(7)?,
            file_path: row.get(8)?,
            playlist_id: row.get(9)?,
            error_msg: row.get(10)?,
        })
    })?;
    rows.collect()
}

