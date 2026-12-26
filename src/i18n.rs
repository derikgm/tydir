/// Simple i18n system. Add new languages by adding a match arm to each key.
/// To add a new translatable string, add a function here and call it from the UI.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Es,
    En,
}

#[allow(dead_code)]
impl Lang {
    pub const ALL: [Lang; 2] = [Lang::Es, Lang::En];

    pub fn code(&self) -> &'static str {
        match self {
            Lang::Es => "es",
            Lang::En => "en",
        }
    }

    pub fn next(&self) -> Lang {
        let idx = Lang::ALL.iter().position(|l| l == self).unwrap_or(0);
        Lang::ALL[(idx + 1) % Lang::ALL.len()]
    }

    // ── Tab titles ──────────────────────────────────────────────

    pub fn tab_downloads(&self) -> &'static str {
        match self {
            Lang::Es => "[D]escargas",
            Lang::En => "[D]ownloads",
        }
    }

    pub fn tab_queue(&self) -> &'static str {
        match self {
            Lang::Es => "[Q] Cola",
            Lang::En => "[Q]ueue",
        }
    }

    pub fn tab_history(&self) -> &'static str {
        match self {
            Lang::Es => "[H]istorial",
            Lang::En => "[H]istory",
        }
    }

    pub fn tab_add(&self) -> &'static str {
        match self {
            Lang::Es => "[A]ñadir",
            Lang::En => "[A]dd",
        }
    }

    pub fn tab_config(&self) -> &'static str {
        match self {
            Lang::Es => "[C] Config",
            Lang::En => "[C]onfig",
        }
    }

    pub fn tab_help(&self) -> &'static str {
        match self {
            Lang::Es => "[?] Ayuda",
            Lang::En => "[?] Help",
        }
    }

    // ── Status bar / header ─────────────────────────────────────

    pub fn header_jobs(&self, total: usize, active: usize) -> String {
        match self {
            Lang::Es => format!("{} trabajos · {} activos", total, active),
            Lang::En => format!("{} jobs · {} active", total, active),
        }
    }

    pub fn header_speed(&self, speed: &str) -> String {
        match self {
            Lang::Es => format!("↓ {}", speed),
            Lang::En => format!("↓ {}", speed),
        }
    }

    // ── Downloads view ──────────────────────────────────────────

    pub fn downloads_empty(&self) -> &'static str {
        match self {
            Lang::Es => "No hay descargas activas. Ve a 'Añadir' para empezar.",
            Lang::En => "No active downloads. Go to 'Add' to start.",
        }
    }

    pub fn status_pending(&self) -> &'static str {
        match self {
            Lang::Es => "○ en cola",
            Lang::En => "○ queued",
        }
    }

    pub fn status_resolving(&self) -> &'static str {
        match self {
            Lang::Es => "⋯ resolviendo...",
            Lang::En => "⋯ resolving...",
        }
    }

    pub fn status_completed(&self) -> &'static str {
        match self {
            Lang::Es => "✓ completo",
            Lang::En => "✓ complete",
        }
    }

    pub fn status_failed(&self) -> &'static str {
        match self {
            Lang::Es => "✗ fallido",
            Lang::En => "✗ failed",
        }
    }

    pub fn status_cancelled(&self) -> &'static str {
        match self {
            Lang::Es => "x cancelado",
            Lang::En => "x cancelled",
        }
    }

    pub fn playlist_label(&self, title: &str, done: usize, total: usize, pct: u16) -> String {
        match self {
            Lang::Es => format!("PLAYLIST «{}» {}/{} · {}%", title, done, total, pct),
            Lang::En => format!("PLAYLIST \"{}\" {}/{} · {}%", title, done, total, pct),
        }
    }

    pub fn video_label(&self, title: &str) -> String {
        match self {
            Lang::Es => format!("Vídeo suelto: «{}»", title),
            Lang::En => format!("Video: \"{}\"", title),
        }
    }

    // ── Queue view ──────────────────────────────────────────────

    pub fn queue_empty(&self) -> &'static str {
        match self {
            Lang::Es => "La cola está vacía.",
            Lang::En => "Queue is empty.",
        }
    }

    pub fn queue_title(&self) -> &'static str {
        match self {
            Lang::Es => " Cola de descargas ",
            Lang::En => " Download queue ",
        }
    }

    // ── History view ────────────────────────────────────────────

    pub fn history_empty(&self) -> &'static str {
        match self {
            Lang::Es => "No hay descargas en el historial.",
            Lang::En => "No downloads in history.",
        }
    }

    pub fn history_title(&self) -> &'static str {
        match self {
            Lang::Es => " Historial ",
            Lang::En => " History ",
        }
    }

    // ── Add view ────────────────────────────────────────────────

    pub fn add_title(&self) -> &'static str {
        match self {
            Lang::Es => " Agregar URL (Enter confirmar, Esc volver) ",
            Lang::En => " Add URL (Enter confirm, Esc back) ",
        }
    }

    // ── Quick add modal ─────────────────────────────────────────

    pub fn quick_add_title(&self) -> &'static str {
        match self {
            Lang::Es => " ⚡ Opción rápida — añadir enlace ",
            Lang::En => " ⚡ Quick add — add link ",
        }
    }

    pub fn quick_add_input_title(&self) -> &'static str {
        match self {
            Lang::Es => " URL ",
            Lang::En => " URL ",
        }
    }

    pub fn quick_add_hint(&self) -> &'static str {
        match self {
            Lang::Es => "Enter para agregar · Esc para cancelar\nPuedes pegar varios enlaces, uno por línea.",
            Lang::En => "Enter to add · Esc to cancel\nYou can paste several links, one per line.",
        }
    }

    // ── Detail panel ────────────────────────────────────────────

    pub fn detail_title(&self) -> &'static str {
        match self {
            Lang::Es => " DETALLE ",
            Lang::En => " DETAIL ",
        }
    }

    pub fn detail_id(&self) -> &'static str {
        match self {
            Lang::Es => "id:",
            Lang::En => "id:",
        }
    }

    pub fn detail_format(&self) -> &'static str {
        match self {
            Lang::Es => "perfil:",
            Lang::En => "format:",
        }
    }

    pub fn detail_subs(&self) -> &'static str {
        match self {
            Lang::Es => "subs:",
            Lang::En => "subs:",
        }
    }

    pub fn detail_path(&self) -> &'static str {
        match self {
            Lang::Es => "ruta:",
            Lang::En => "path:",
        }
    }

    pub fn detail_retries(&self) -> &'static str {
        match self {
            Lang::Es => "reintentos:",
            Lang::En => "retries:",
        }
    }

    pub fn detail_log(&self) -> &'static str {
        match self {
            Lang::Es => "log: [l]",
            Lang::En => "log: [l]",
        }
    }

    /// Subtitle languages shown in the detail panel.
    pub fn sub_langs_display(&self) -> &'static str {
        match self {
            Lang::Es => "es,en",
            Lang::En => "es,en",
        }
    }

    // ── Help bar ────────────────────────────────────────────────

    pub fn help_bar(&self) -> &'static str {
        match self {
            Lang::Es => "↑↓ sección  j/k mover  a añadir rápido  l idioma  q salir",
            Lang::En => "↑↓ section  j/k move  a quick add  l language  q quit",
        }
    }

    // ── Messages ────────────────────────────────────────────────

    pub fn msg_fetching(&self, url: &str) -> String {
        match self {
            Lang::Es => format!("Obteniendo metadatos de: {}", url),
            Lang::En => format!("Fetching metadata for: {}", url),
        }
    }

    pub fn msg_added_to_queue(&self) -> &'static str {
        match self {
            Lang::Es => "URL agregada a la cola.",
            Lang::En => "URL added to queue.",
        }
    }

    pub fn msg_playlist_added(&self, count: usize) -> String {
        match self {
            Lang::Es => format!("{} videos de playlist agregados.", count),
            Lang::En => format!("{} playlist videos added.", count),
        }
    }

    pub fn msg_db_error(&self, err: &str) -> String {
        match self {
            Lang::Es => format!("Error guardando en DB: {}", err),
            Lang::En => format!("DB save error: {}", err),
        }
    }

    pub fn msg_error(&self, err: &str) -> String {
        match self {
            Lang::Es => format!("Error: {}", err),
            Lang::En => format!("Error: {}", err),
        }
    }
}