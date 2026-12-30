use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::platform;

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LineEnding {
    #[default]
    Auto,
    Lf,
    Crlf,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub tab_size: usize,
    pub use_tabs: bool,
    pub auto_indent: bool,
    pub smart_indent: bool,
    pub show_gutter: bool,
    pub backup_enabled: bool,
    pub backup_interval: usize,
    pub mouse_enabled: bool,
    pub syntax_highlight: bool,
    pub bracket_match: bool,
    pub auto_pair: bool,
    pub scroll_off: bool,
    pub scroll_off_pad: usize,
    pub theme_name: String,
    pub plugins_enabled: bool,
    pub trim_trailing_on_save: bool,
    pub confirm_quit: bool,
    pub line_ending: LineEnding,
    pub auto_detect_eol: bool,
    pub session_restore: bool,
    pub show_tab_bar: bool,
    pub show_whitespace: bool,
    pub highlight_current_line: bool,
    pub case_sensitive_search: bool,
    pub smart_case: bool,
    pub word_wrap: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            tab_size: 4,
            use_tabs: false,
            auto_indent: true,
            smart_indent: true,
            show_gutter: true,
            backup_enabled: true,
            backup_interval: 20,
            mouse_enabled: true,
            syntax_highlight: true,
            bracket_match: true,
            auto_pair: true,
            scroll_off: true,
            scroll_off_pad: 3,
            theme_name: "default".to_string(),
            plugins_enabled: true,
            trim_trailing_on_save: false,
            confirm_quit: true,
            line_ending: LineEnding::Auto,
            auto_detect_eol: true,
            session_restore: true,
            show_tab_bar: true,
            show_whitespace: false,
            highlight_current_line: true,
            case_sensitive_search: false,
            smart_case: true,
            word_wrap: false,
        }
    }
}

impl Config {
    pub fn path() -> PathBuf {
        platform::config_dir().join("config.json")
    }

    pub fn load() -> Result<Self> {
        let path = Self::path();
        match std::fs::read_to_string(&path) {
            Ok(s) => serde_json::from_str(&s)
                .map_err(|e| Error::Message(format!("config parse error: {e}"))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn load_from(path: &std::path::Path) -> Result<Self> {
        let s = std::fs::read_to_string(path)?;
        serde_json::from_str(&s)
            .map_err(|e| Error::Message(format!("config parse error: {e}")))
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path();
        self.save_to(&path)
    }

    pub fn save_to(&self, path: &std::path::Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| Error::Message(format!("config serialize error: {e}")))?;

        let tmp = format!("{}.tmp", path.display());
        if std::fs::write(&tmp, &json).is_ok() && std::fs::rename(&tmp, path).is_ok() {
            return Ok(());
        }
        let _ = std::fs::remove_file(&tmp);
        std::fs::write(path, &json)?;
        Ok(())
    }
}