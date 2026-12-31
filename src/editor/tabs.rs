use std::path::Path;

use crate::buffer::Buffer;
use crate::error::Result;
use crate::file;
use crate::platform;

use super::movement::byte_for_vcol;
use super::state::{apply_config_to_buffer, Session, SessionTab};
use super::{DocumentTab, Editor};

impl Editor {
    pub(crate) fn next_tab(&mut self) {
        if self.tabs.len() > 1 {
            self.active_tab = (self.active_tab + 1) % self.tabs.len();
            self.cancel_visual();
        }
    }

    pub(crate) fn prev_tab(&mut self) {
        if self.tabs.len() > 1 {
            self.active_tab = (self.active_tab + self.tabs.len() - 1) % self.tabs.len();
            self.cancel_visual();
        }
    }

    pub(crate) fn first_tab(&mut self) {
        self.active_tab = 0;
        self.cancel_visual();
    }

    pub(crate) fn last_tab(&mut self) {
        self.active_tab = self.tabs.len().saturating_sub(1);
        self.cancel_visual();
    }

    pub(crate) fn open_file(&mut self, filename: &str) -> Result<()> {
        let expanded = platform::expand_path(filename);
        let filename = expanded.as_str();

        if !filename.is_empty() {
            if let Some(idx) = self.tabs.iter().position(|t| t.filename == filename) {
                self.active_tab = idx;
                self.cancel_visual();
                self.status = format!("Switched to: {}", filename);
                self.fire_event("buffer_switch", filename);
                return Ok(());
            }
        }

        let mut tab = DocumentTab::new_empty();
        tab.filename = filename.to_string();
        apply_config_to_buffer(&mut tab.buffer, &self.config);
        if !filename.is_empty() {
            match file::open_file(&mut tab.buffer, filename) {
                Ok(true) => {
                    if file::has_backup(filename) && self.config.backup_enabled {
                        let _ = file::restore_backup(&mut tab.buffer, filename);
                        self.status = format!("Restored backup: {}", filename);
                    } else {
                        self.status = format!("Opened: {}", filename);
                    }
                    super::state::add_recent(filename);
                }
                Ok(false) => {
                    if file::has_backup(filename) && self.config.backup_enabled {
                        let _ = file::restore_backup(&mut tab.buffer, filename);
                        self.status = format!("Restored backup: {}", filename);
                    } else {
                        self.status = format!("New file: {}", filename);
                    }
                }
                Err(e) => {
                    self.status = format!("Open failed: {}", e);
                    return Ok(());
                }
            }
        }
        self.tabs.push(tab);
        self.active_tab = self.tabs.len() - 1;
        self.cancel_visual();
        if !filename.is_empty() {
            self.fire_event("open", filename);
        }
        Ok(())
    }

    pub(crate) fn open_empty_tab(&mut self) -> Result<()> {
        let mut tab = DocumentTab::new_empty();
        apply_config_to_buffer(&mut tab.buffer, &self.config);
        self.tabs.push(tab);
        self.active_tab = self.tabs.len() - 1;
        self.cancel_visual();
        self.status = "New buffer".into();
        Ok(())
    }

    pub(crate) fn close_tab(&mut self, force: bool) -> Result<()> {
        if self.tabs.len() == 1 {
            if self.tabs[0].buffer.dirty && !force {
                self.status = "Unsaved changes - use :close! to force".into();
                return Ok(());
            }
            let was_dirty = self.tabs[0].buffer.dirty;
            self.tabs[0] = DocumentTab::new_empty();
            apply_config_to_buffer(&mut self.tabs[0].buffer, &self.config);
            self.active_tab = 0;
            self.cancel_visual();
            self.status = if was_dirty {
                "Closed (discarded changes)".into()
            } else {
                "Closed (empty buffer)".into()
            };
            return Ok(());
        }
        if self.tabs[self.active_tab].buffer.dirty && !force {
            self.status = "Unsaved changes - use :close! to force".into();
            return Ok(());
        }
        let was_dirty = self.tabs[self.active_tab].buffer.dirty;
        self.tabs.remove(self.active_tab);
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
        self.cancel_visual();
        self.status = if was_dirty {
            "Closed (discarded changes)".into()
        } else {
            "Closed".into()
        };
        Ok(())
    }

    pub(crate) fn reload_file(&mut self, force: bool) -> Result<()> {
        let name = self.tab().filename.clone();
        if name.is_empty() {
            self.status = "No filename".into();
            return Ok(());
        }
        if self.tab().buffer.dirty && !force {
            self.status = "Unsaved changes - use :reload! to force".into();
            return Ok(());
        }
        let mut buf = Buffer::new();
        match file::open_file(&mut buf, &name) {
            Ok(true) => {
                let active = self.active_tab;
                {
                    let Self { tabs, config, .. } = self;
                    let tab = &mut tabs[active];
                    tab.buffer = buf;
                    apply_config_to_buffer(&mut tab.buffer, config);
                    tab.cursor.reset();
                }
                let _ = file::remove_backup(&name);
                self.status = format!("Reloaded: {}", name);
            }
            Ok(false) => {
                self.status = format!("File not found: {}", name);
            }
            Err(e) => self.status = format!("Reload failed: {}", e),
        }
        Ok(())
    }

    pub(crate) fn goto_line(&mut self, line: usize) -> Result<()> {
        let idx = line.saturating_sub(1);
        let num = self.tab().buffer.num_lines();
        if idx < num {
            let tab = self.tab_mut();
            tab.cursor.cy = idx;
            tab.cursor.cx = 0;
            tab.preferred_col = None;
            self.cancel_visual();
        } else {
            self.status = format!("Line {} out of range (1-{})", line, num);
        }
        Ok(())
    }

    pub(crate) fn goto_col(&mut self, col: usize) -> Result<()> {
        let tab_size = self.screen.tab_size;
        let tab = self.tab_mut();
        let line = tab.buffer.line(tab.cursor.cy).unwrap_or("");
        let target = col.saturating_sub(1);
        tab.cursor.cx = byte_for_vcol(line, target, tab_size);
        tab.preferred_col = None;
        self.sync_selection();
        Ok(())
    }

    pub(crate) fn save_session(&self) {
        let tabs: Vec<SessionTab> = self
            .tabs
            .iter()
            .map(|t| SessionTab {
                filename: t.filename.clone(),
                cx: t.cursor.cx,
                cy: t.cursor.cy,
            })
            .collect();
        let session = Session {
            tabs,
            active: self.active_tab,
        };
        let path = platform::state_dir().join("session.json");
        if let Ok(json) = serde_json::to_string_pretty(&session) {
            let _ = std::fs::write(&path, json);
        }
    }

    pub fn try_restore_session(&mut self) {
        let path = platform::state_dir().join("session.json");
        let Ok(content) = std::fs::read_to_string(&path) else {
            return;
        };
        let Ok(session) = serde_json::from_str::<Session>(&content) else {
            return;
        };
        if session.tabs.is_empty() {
            return;
        }
        let valid: Vec<(String, usize, usize)> = session
            .tabs
            .iter()
            .map(|t| (platform::expand_path(&t.filename), t.cx, t.cy))
            .filter(|(name, _, _)| name.is_empty() || Path::new(name).exists())
            .collect();
        if valid.is_empty() {
            return;
        }
        if self.tabs.len() == 1 && self.tabs[0].filename.is_empty() && !self.tabs[0].buffer.dirty {
            self.tabs.clear();
        }
        let mut restored_names: Vec<String> = Vec::new();
        for (name, cx, cy) in &valid {
            let mut tab = DocumentTab::new_empty();
            tab.filename = name.clone();
            apply_config_to_buffer(&mut tab.buffer, &self.config);
            if !name.is_empty() {
                let _ = file::open_file(&mut tab.buffer, name);
            }
            let max_cy = tab.buffer.num_lines().saturating_sub(1);
            tab.cursor.cy = (*cy).min(max_cy);
            let line = tab.buffer.line(tab.cursor.cy).unwrap_or("");
            let mut new_cx = (*cx).min(line.len());
            while new_cx > 0 && !line.is_char_boundary(new_cx) {
                new_cx -= 1;
            }
            tab.cursor.cx = new_cx;
            self.tabs.push(tab);
            if !name.is_empty() {
                restored_names.push(name.clone());
            }
        }
        if !self.tabs.is_empty() {
            self.active_tab = session.active.min(self.tabs.len() - 1);
        }
        for name in restored_names {
            self.fire_event("open", &name);
        }
    }
}
