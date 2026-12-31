use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::error::Result;
use crate::mode::Mode;

use super::Editor;

impl Editor {
    pub(crate) fn enter_search_mode(&mut self) {
        self.cancel_visual();
        self.mode = Mode::Search;
        self.command_buffer.clear();
        self.status = "/".into();
    }

    pub(crate) fn execute_search_pattern(&mut self, pattern: &str) -> Result<()> {
        self.cancel_visual();
        let cs = self.config.case_sensitive_search;
        let sc = self.config.smart_case;
        match self.search.set_pattern(pattern, cs, sc) {
            Ok(()) => {
                self.search_initial()?;
            }
            Err(e) => {
                self.status = format!("Invalid regex: {}", e);
            }
        }
        Ok(())
    }

    pub(crate) fn handle_search_key(&mut self, key: KeyEvent) -> Result<()> {
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            if let KeyCode::Char('c') = key.code {
                self.mode = Mode::Normal;
                self.command_buffer.clear();
                self.status.clear();
                return Ok(());
            }
        }
        match key.code {
            KeyCode::Esc => {
                self.mode = Mode::Normal;
                self.command_buffer.clear();
                self.status.clear();
            }
            KeyCode::Enter => {
                let pattern = self.command_buffer.clone();
                self.command_buffer.clear();
                self.mode = Mode::Normal;
                self.status.clear();
                if !pattern.is_empty() {
                    let cs = self.config.case_sensitive_search;
                    let sc = self.config.smart_case;
                    match self.search.set_pattern(&pattern, cs, sc) {
                        Ok(()) => {
                            self.search_initial()?;
                        }
                        Err(e) => {
                            self.status = format!("Invalid regex: {}", e);
                        }
                    }
                }
            }
            KeyCode::Backspace => {
                self.command_buffer.pop();
                self.status = format!("/{}", self.command_buffer);
            }
            KeyCode::Char(c) => {
                self.command_buffer.push(c);
                self.status = format!("/{}", self.command_buffer);
            }
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn search_next(&mut self) -> Result<()> {
        let (cx, cy) = (self.tab().cursor.cx, self.tab().cursor.cy);
        let active = self.active_tab;
        let found = {
            let Self { tabs, search, .. } = self;
            search.find_next_wrap(&tabs[active].buffer, cx, cy)
        };
        match found {
            Some((nx, ny)) => {
                let tab = self.tab_mut();
                tab.cursor.cx = nx;
                tab.cursor.cy = ny;
                tab.preferred_col = None;
                self.sync_selection();
            }
            None => self.status = "No match".into(),
        }
        Ok(())
    }

    pub(crate) fn search_prev(&mut self) -> Result<()> {
        let (cx, cy) = (self.tab().cursor.cx, self.tab().cursor.cy);
        let active = self.active_tab;
        let found = {
            let Self { tabs, search, .. } = self;
            search.find_prev_wrap(&tabs[active].buffer, cx, cy)
        };
        match found {
            Some((nx, ny)) => {
                let tab = self.tab_mut();
                tab.cursor.cx = nx;
                tab.cursor.cy = ny;
                tab.preferred_col = None;
                self.sync_selection();
            }
            None => self.status = "No match".into(),
        }
        Ok(())
    }

    pub(crate) fn search_initial(&mut self) -> Result<()> {
        let (cx, cy) = (self.tab().cursor.cx, self.tab().cursor.cy);
        let active = self.active_tab;
        let found = {
            let Self { tabs, search, .. } = self;
            search.find_next_wrap_inclusive(&tabs[active].buffer, cx, cy)
        };
        match found {
            Some((nx, ny)) => {
                let tab = self.tab_mut();
                tab.cursor.cx = nx;
                tab.cursor.cy = ny;
                tab.preferred_col = None;
                self.sync_selection();
            }
            None => self.status = "No match".into(),
        }
        Ok(())
    }
}
