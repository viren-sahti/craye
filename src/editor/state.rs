use std::io;
use std::path::Path;

use crossterm::event::{DisableBracketedPaste, DisableMouseCapture};
use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, LeaveAlternateScreen};
use serde::{Deserialize, Serialize};

use crate::buffer::Buffer;
use crate::config::Config;
use crate::cursor::Cursor;
use crate::platform;

pub struct DocumentTab {
    pub buffer: Buffer,
    pub cursor: Cursor,
    pub filename: String,
    pub preferred_col: Option<usize>,
    pub autosave_counter: usize,
}

impl DocumentTab {
    pub fn new_empty() -> Self {
        Self {
            buffer: Buffer::new(),
            cursor: Cursor::new(),
            filename: String::new(),
            preferred_col: None,
            autosave_counter: 0,
        }
    }
}

pub(crate) struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = execute!(
            io::stdout(),
            DisableBracketedPaste,
            DisableMouseCapture,
            LeaveAlternateScreen
        );
        let _ = disable_raw_mode();
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct SessionTab {
    pub(crate) filename: String,
    pub(crate) cx: usize,
    pub(crate) cy: usize,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Session {
    pub(crate) tabs: Vec<SessionTab>,
    pub(crate) active: usize,
}

#[derive(Serialize, Deserialize, Default)]
pub(crate) struct RecentFiles {
    pub(crate) files: Vec<String>,
}

pub(crate) fn apply_config_to_buffer(buffer: &mut Buffer, config: &Config) {
    buffer.auto_indent = config.auto_indent;
    buffer.smart_indent = config.smart_indent;
    buffer.use_tabs = config.use_tabs;
    buffer.tab_size = config.tab_size;
}

pub(crate) fn display_tab_name(filename: &str) -> String {
    if filename.is_empty() {
        return "[No Name]".into();
    }
    let path = Path::new(filename);
    path.file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| filename.to_string())
}

pub(crate) fn load_recent() -> RecentFiles {
    let path = platform::state_dir().join("recent.json");
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub(crate) fn save_recent(r: &RecentFiles) {
    let path = platform::state_dir().join("recent.json");
    if let Ok(json) = serde_json::to_string_pretty(r) {
        let _ = std::fs::write(&path, json);
    }
}

pub(crate) fn add_recent(filename: &str) {
    if filename.is_empty() {
        return;
    }
    let mut r = load_recent();
    r.files.retain(|f| f != filename);
    r.files.insert(0, filename.to_string());
    r.files.truncate(20);
    save_recent(&r);
}
