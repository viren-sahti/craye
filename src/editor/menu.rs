use std::fmt::Write;
use std::path::Path;

use crossterm::event::{KeyCode, KeyEvent};

use crate::commands;
use crate::error::Result;
use crate::marks::Mark;
use crate::mode::MenuKind;
use crate::platform;
use crate::theme;

use super::state::{display_tab_name, load_recent};
use super::Editor;

impl Editor {
    pub(crate) fn handle_menu_key(&mut self, key: KeyEvent) -> Result<()> {
        let last = self.menu_items.len().saturating_sub(1);
        let page = self.screen.height.saturating_sub(4) as usize;

        match key.code {
            KeyCode::Esc => {
                self.close_menu();
                return Ok(());
            }
            KeyCode::Up => {
                if self.menu_selected > 0 {
                    self.menu_selected -= 1;
                }
                return Ok(());
            }
            KeyCode::Down => {
                if self.menu_selected < last {
                    self.menu_selected += 1;
                }
                return Ok(());
            }
            KeyCode::Char('g') => {
                self.menu_selected = 0;
                return Ok(());
            }
            KeyCode::Char('G') => {
                self.menu_selected = last;
                return Ok(());
            }
            KeyCode::PageUp => {
                self.menu_selected = self.menu_selected.saturating_sub(page);
                return Ok(());
            }
            KeyCode::PageDown => {
                self.menu_selected = (self.menu_selected + page).min(last);
                return Ok(());
            }
            _ => {}
        }

        match self.menu_kind {
            MenuKind::Theme => self.handle_theme_menu_key(key),
            MenuKind::Buffer => self.handle_buffer_menu_key(key),
            MenuKind::FileFinder => self.handle_filefinder_menu_key(key),
            MenuKind::Recent => self.handle_recent_menu_key(key),
            MenuKind::Marks => self.handle_marks_menu_key(key),
            MenuKind::Help => self.handle_help_menu_key(key),
            MenuKind::None => Ok(()),
        }
    }

    fn handle_theme_menu_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Enter => {
                if let Some(name) = self.menu_items.get(self.menu_selected).cloned() {
                    self.apply_theme(&name)?;
                }
                self.close_menu();
            }
            KeyCode::Char('d' | 'D') => {
                if let Some(name) = self.menu_items.get(self.menu_selected).cloned() {
                    match theme::remove_user_theme(&name) {
                        Ok(true) => {
                            self.menu_items.remove(self.menu_selected);
                            if self.menu_selected >= self.menu_items.len()
                                && self.menu_selected > 0
                            {
                                self.menu_selected -= 1;
                            }
                            if self.menu_items.is_empty() {
                                self.close_menu();
                            }
                            self.status = format!("Deleted: {}", name);
                        }
                        Ok(false) => self.status = format!("Not found: {}", name),
                        Err(e) => self.status = format!("Error: {}", e),
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_buffer_menu_key(&mut self, key: KeyEvent) -> Result<()> {
        if let KeyCode::Enter = key.code {
            let idx = self.menu_selected;
            if idx < self.tabs.len() {
                self.active_tab = idx;
                self.cancel_visual();
                let name = self.tab().filename.clone();
                self.close_menu();
                self.fire_event("buffer_switch", &name);
            }
        }
        Ok(())
    }

    fn handle_filefinder_menu_key(&mut self, key: KeyEvent) -> Result<()> {
        if let KeyCode::Enter = key.code {
            if let Some(path) = self.menu_items.get(self.menu_selected).cloned() {
                self.close_menu();
                self.open_file(&path)?;
            }
        }
        Ok(())
    }

    fn handle_recent_menu_key(&mut self, key: KeyEvent) -> Result<()> {
        if let KeyCode::Enter = key.code {
            if let Some(path) = self.menu_items.get(self.menu_selected).cloned() {
                self.close_menu();
                self.open_file(&path)?;
            }
        }
        Ok(())
    }

    fn handle_marks_menu_key(&mut self, key: KeyEvent) -> Result<()> {
        if let KeyCode::Enter = key.code {
            if let Some(item) = self.menu_items.get(self.menu_selected).cloned() {
                if let Some(name_char) = item.chars().nth(1) {
                    self.goto_mark(name_char);
                }
                self.close_menu();
            }
        }
        Ok(())
    }

    fn handle_help_menu_key(&mut self, key: KeyEvent) -> Result<()> {
        let last = self.menu_items.len().saturating_sub(1);
        match key.code {
            KeyCode::Enter | KeyCode::Char('q') => {
                self.close_menu();
            }
            KeyCode::Char('j') => {
                if self.menu_selected < last {
                    self.menu_selected += 1;
                }
            }
            KeyCode::Char('k') if self.menu_selected > 0 => {
                self.menu_selected -= 1;
            }
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn close_menu(&mut self) {
        self.menu_kind = MenuKind::None;
        self.menu_items.clear();
        self.menu_selected = 0;
    }

    pub(crate) fn show_help_menu(&mut self) {
        self.menu_kind = MenuKind::Help;
        self.menu_items = commands::help_lines();
        self.menu_selected = 0;
        self.status.clear();
    }

    pub(crate) fn show_theme_menu(&mut self) {
        let items = theme::list_all();
        if items.is_empty() {
            self.status = "No themes found".into();
            return;
        }
        self.menu_kind = MenuKind::Theme;
        self.menu_items = items;
        self.menu_selected = self
            .menu_items
            .iter()
            .position(|t| t == &self.config.theme_name)
            .unwrap_or(0);
        self.status = "Theme menu".into();
    }

    pub(crate) fn show_theme_list(&mut self) {
        let names = theme::list_all();
        self.status = format!("Themes: {}", names.join(" "));
    }

    pub(crate) fn do_theme_delete(&mut self, name: &str) {
        match theme::remove_user_theme(name) {
            Ok(true) => self.status = format!("Deleted: {}", name),
            Ok(false) => self.status = format!("Not found: {}", name),
            Err(e) => self.status = format!("Error: {}", e),
        }
    }

    pub(crate) fn do_theme_save(&mut self, name: &str) {
        match theme::save_user_theme(&self.screen.theme, name) {
            Ok(path) => self.status = format!("Saved theme: {}", path.display()),
            Err(e) => self.status = format!("Error: {}", e),
        }
    }

    pub(crate) fn show_buffer_menu(&mut self) {
        if self.tabs.len() < 2 {
            self.status = "Only one buffer".into();
            return;
        }
        self.menu_kind = MenuKind::Buffer;
        self.menu_items = self
            .tabs
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let name = display_tab_name(&t.filename);
                let marker = if i == self.active_tab { "*" } else { " " };
                let dirty = if t.buffer.dirty { "*" } else { "" };
                format!("{} {}{}", marker, name, dirty)
            })
            .collect();
        self.menu_selected = self.active_tab;
    }

    pub(crate) fn show_marks_menu(&mut self) {
        let filename = self.tab().filename.clone();
        let local: Vec<(char, &Mark)> = self.marks.list_local(&filename);
        let global: Vec<(char, &Mark)> = self.marks.list_global();
        if local.is_empty() && global.is_empty() {
            self.status = "No marks set".into();
            return;
        }
        self.menu_kind = MenuKind::Marks;
        self.menu_items = Vec::new();
        for (c, m) in local {
            self.menu_items.push(format!(
                "'{}'  line {} col {}",
                c,
                m.line + 1,
                m.col + 1
            ));
        }
        for (c, m) in global {
            self.menu_items.push(format!(
                "'{}'  {}:{}:{}",
                c,
                m.file,
                m.line + 1,
                m.col + 1
            ));
        }
        self.menu_selected = 0;
    }

    pub(crate) fn show_registers(&mut self) {
        let regs = self.registers.list_with_unnamed();
        if regs.is_empty() {
            self.status = "No registers".into();
            return;
        }
        let mut parts = Vec::new();
        for (name, reg) in regs.iter().take(5) {
            let label = match name {
                None => "\"".to_string(),
                Some(c) => c.to_string(),
            };
            let preview = reg.as_string().replace('\n', "\\n");
            let preview: String = preview.chars().take(20).collect();
            parts.push(format!("{}=\"{}\"", label, preview));
        }
        self.status = format!("Registers: {}", parts.join(" "));
    }

    pub(crate) fn show_findfile_menu(&mut self, pattern: Option<&str>) {
        let cwd = std::env::current_dir().unwrap_or_default();
        let mut results: Vec<String> = Vec::new();
        if let Some(pat) = pattern {
            search_recursive(&cwd, &cwd, pat, &mut results, 200);
        } else {
            if let Ok(entries) = std::fs::read_dir(&cwd) {
                for e in entries.flatten() {
                    if e.path().is_file() {
                        if let Some(name) = e.file_name().to_str() {
                            results.push(name.to_string());
                        }
                    }
                }
            }
            results.sort();
        }
        if results.is_empty() {
            self.status = "No files found".into();
            return;
        }
        self.menu_kind = MenuKind::FileFinder;
        self.menu_items = results
            .into_iter()
            .map(|rel| cwd.join(&rel).to_string_lossy().to_string())
            .collect();
        self.menu_selected = 0;
        self.status = format!("Find file ({} results)", self.menu_items.len());
    }

    pub(crate) fn show_recent_menu(&mut self) {
        let recent = load_recent();
        if recent.files.is_empty() {
            self.status = "No recent files".into();
            return;
        }
        self.menu_kind = MenuKind::Recent;
        self.menu_items = recent.files;
        self.menu_selected = 0;
    }

    pub(crate) fn show_plugins(&mut self) {
        if !self.config.plugins_enabled {
            self.status = "Plugins disabled — use :set plugins on".into();
            return;
        }
        let names = self.plugins.list_plugins();
        let cmds = self.plugins.list_commands();
        let errs = self.plugins.list_errors();
        if names.is_empty() && errs.is_empty() {
            let dirs = platform::plugin_dirs();
            let dir_list: Vec<String> = dirs
                .iter()
                .map(|p| p.display().to_string())
                .collect();
            self.status = format!(
                "No plugins loaded. Searched: {} — see :plugindir",
                dir_list.join(", ")
            );
            return;
        }
        let mut msg = format!(
            "Plugins [{}]: {} | Commands [{}]",
            names.len(),
            if names.is_empty() {
                "(none)".to_string()
            } else {
                names.join(", ")
            },
            cmds.len()
        );
        if !errs.is_empty() {
            let _ = write!(msg, " | {} error(s) — :pluginerrors", errs.len());
        }
        self.status = msg;
    }

    pub(crate) fn show_plugin_dir(&mut self) {
        let dirs = platform::plugin_dirs();
        let mut parts: Vec<String> = Vec::new();
        for dir in &dirs {
            if !dir.exists() {
                parts.push(format!("{} (missing)", dir.display()));
                continue;
            }
            let files: Vec<String> = std::fs::read_dir(dir)
                .ok()
                .map(|rd| {
                    rd.flatten()
                        .filter(|e| {
                            e.path().extension().and_then(|s| s.to_str()) == Some("lua")
                        })
                        .filter_map(|e| e.file_name().to_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            if files.is_empty() {
                parts.push(format!("{} (no .lua files)", dir.display()));
            } else {
                parts.push(format!("{} [{}]", dir.display(), files.join(", ")));
            }
        }
        let enabled = if self.config.plugins_enabled {
            "on"
        } else {
            "OFF"
        };
        self.status = format!("plugins={} | {}", enabled, parts.join(" | "));
    }

    pub(crate) fn show_plugin_errors(&mut self) {
        let errs = self.plugins.list_errors();
        if errs.is_empty() {
            self.status = format!(
                "No plugin errors. Log: {}",
                self.plugins.log_path().display()
            );
            return;
        }
        let joined = errs.join(" ; ");
        let short: String = joined.chars().take(200).collect();
        self.status = format!("Errors: {}", short);
    }

    pub(crate) fn reload_plugins(&mut self) -> Result<()> {
        if !self.config.plugins_enabled {
            self.status = "Plugins disabled — use :set plugins on".into();
            return Ok(());
        }
        let dirs = platform::plugin_dirs();
        let errors = self.plugins.load_all(&dirs);
        let count = self.plugins.list_plugins().len();
        if errors.is_empty() {
            self.status = format!("Reloaded {} plugin(s)", count);
        } else {
            self.status = format!(
                "Reloaded {} plugin(s), {} error(s) — :pluginerrors",
                count,
                errors.len()
            );
        }
        Ok(())
    }
}

fn search_recursive(root: &Path, dir: &Path, pat: &str, results: &mut Vec<String>, cap: usize) {
    if results.len() >= cap {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        if results.len() >= cap {
            return;
        }
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str.starts_with('.') && name_str != "." && name_str != ".." {
            continue;
        }
        if path.is_dir() {
            search_recursive(root, &path, pat, results, cap);
        } else if path.is_file() && name_str.to_lowercase().contains(&pat.to_lowercase()) {
            if let Ok(rel) = path.strip_prefix(root) {
                results.push(rel.to_string_lossy().to_string());
            }
        }
    }
}