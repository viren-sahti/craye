use crate::config::LineEnding;
use crate::error::Result;
use crate::theme;

use super::Editor;

impl Editor {
    fn save_config_and_status(&mut self, msg: String) {
        if let Err(e) = self.config.save() {
            self.status = format!("{} (config save failed: {})", msg, e);
        } else {
            self.status = msg;
        }
    }

    pub(crate) fn apply_theme(&mut self, name: &str) -> Result<()> {
        let t = theme::load(name);
        self.screen.set_theme(t);
        self.config.theme_name = name.to_string();
        let msg = format!("Theme: {}", name);
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_tab_size(&mut self, n: usize) -> Result<()> {
        self.config.tab_size = n;
        self.screen.tab_size = n;
        for t in &mut self.tabs {
            t.buffer.tab_size = n;
        }
        let msg = format!("Tab size: {}", n);
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_use_tabs(&mut self, b: bool) -> Result<()> {
        self.config.use_tabs = b;
        for t in &mut self.tabs {
            t.buffer.use_tabs = b;
        }
        let msg = format!("Use tabs: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_auto_indent(&mut self, b: bool) -> Result<()> {
        self.config.auto_indent = b;
        for t in &mut self.tabs {
            t.buffer.auto_indent = b;
        }
        let msg = format!("Auto-indent: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_smart_indent(&mut self, b: bool) -> Result<()> {
        self.config.smart_indent = b;
        for t in &mut self.tabs {
            t.buffer.smart_indent = b;
        }
        let msg = format!("Smart indent: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_gutter(&mut self, b: bool) -> Result<()> {
        self.config.show_gutter = b;
        self.screen.show_gutter = b;
        let msg = format!("Gutter: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_backup(&mut self, b: bool) -> Result<()> {
        self.config.backup_enabled = b;
        let msg = format!("Backup: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_backup_interval(&mut self, n: usize) -> Result<()> {
        self.config.backup_interval = n;
        let msg = format!("Backup interval: {}", n);
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_syntax(&mut self, b: bool) -> Result<()> {
        self.config.syntax_highlight = b;
        self.screen.syntax_enabled = b;
        let msg = format!("Syntax: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_mouse(&mut self, b: bool) -> Result<()> {
        self.config.mouse_enabled = b;
        let msg = format!("Mouse: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_plugins(&mut self, b: bool) -> Result<()> {
        self.config.plugins_enabled = b;
        if b {
            let dirs = crate::platform::plugin_dirs();
            let _ = self.plugins.load_all(&dirs);
        } else {
            let _ = self.plugins.load_all(&[]);
        }
        let msg = format!("Plugins: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_auto_pair(&mut self, b: bool) -> Result<()> {
        self.config.auto_pair = b;
        let msg = format!("Auto-pair: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_bracket_match(&mut self, b: bool) -> Result<()> {
        self.config.bracket_match = b;
        self.screen.bracket_match = b;
        let msg = format!("Bracket match: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_confirm_quit(&mut self, b: bool) -> Result<()> {
        self.config.confirm_quit = b;
        let msg = format!("Confirm quit: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_trim_trailing(&mut self, b: bool) -> Result<()> {
        self.config.trim_trailing_on_save = b;
        let msg = format!("Trim trailing: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_line_ending(&mut self, s: &str) -> Result<()> {
        let eol = match s {
            "lf" => LineEnding::Lf,
            "crlf" => LineEnding::Crlf,
            _ => LineEnding::Auto,
        };
        self.config.line_ending = eol;
        let msg = format!("Line ending: {}", s);
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_case_sensitive(&mut self, b: bool) -> Result<()> {
        self.config.case_sensitive_search = b;
        let msg = format!("Case sensitive: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_smart_case(&mut self, b: bool) -> Result<()> {
        self.config.smart_case = b;
        let msg = format!("Smart case: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_word_wrap(&mut self, b: bool) -> Result<()> {
        self.config.word_wrap = b;
        self.screen.word_wrap = b;
        let msg = format!("Word wrap: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_whitespace(&mut self, b: bool) -> Result<()> {
        self.config.show_whitespace = b;
        self.screen.show_whitespace = b;
        let msg = format!("Whitespace: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_highlight_line(&mut self, b: bool) -> Result<()> {
        self.config.highlight_current_line = b;
        self.screen.highlight_current_line = b;
        let msg = format!("Highlight line: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_tab_bar(&mut self, b: bool) -> Result<()> {
        self.config.show_tab_bar = b;
        self.screen.show_tab_bar = b;
        let msg = format!("Tab bar: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }

    pub(crate) fn set_session_restore(&mut self, b: bool) -> Result<()> {
        self.config.session_restore = b;
        let msg = format!("Session restore: {}", if b { "on" } else { "off" });
        self.save_config_and_status(msg);
        Ok(())
    }
}
