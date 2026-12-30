use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use regex::Regex;

use crate::commands::{self, Command};
use crate::error::Result;
use crate::file;
use crate::mode::Mode;
use crate::platform;
use crate::version;

use super::state::add_recent;
use super::{Editor, InputAction};

impl Editor {
    pub(crate) fn enter_command_mode(&mut self) {
        self.saved_selection = if self.mode.is_visual() {
            self.selection.clone()
        } else {
            None
        };
        self.mode = Mode::Command;
        self.command_buffer.clear();
        self.status = ":".into();
    }

    pub(crate) fn handle_command_key(&mut self, key: KeyEvent) -> Result<()> {
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            if let KeyCode::Char('c') = key.code {
                self.saved_selection = None;
                self.mode = Mode::Normal;
                self.command_buffer.clear();
                self.status.clear();
                self.selection = None;
                return Ok(());
            }
        }
        match key.code {
            KeyCode::Esc => {
                self.saved_selection = None;
                self.mode = Mode::Normal;
                self.command_buffer.clear();
                self.status.clear();
                self.selection = None;
            }
            KeyCode::Enter => {
                let cmd = self.command_buffer.clone();
                self.command_buffer.clear();
                self.mode = Mode::Normal;
                self.status.clear();
                self.execute_command(&cmd)?;
                self.saved_selection = None;
                if !self.mode.is_visual() {
                    self.selection = None;
                }
            }
            KeyCode::Backspace => {
                self.command_buffer.pop();
                self.status = format!(":{}", self.command_buffer);
            }
            KeyCode::Char(c) => {
                self.command_buffer.push(c);
                self.status = format!(":{}", self.command_buffer);
            }
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn enter_input(&mut self, action: InputAction) {
        self.mode = Mode::Input;
        self.command_buffer.clear();
        self.input_action = Some(action);
        self.selection = None;
        self.saved_selection = None;
        self.update_input_status();
    }

    fn update_input_status(&mut self) {
        let prompt = match self.input_action {
            Some(InputAction::Save | InputAction::SaveAndQuit) => "Filename: ",
            None => "",
        };
        self.status = format!("{}{}", prompt, self.command_buffer);
    }

    fn cancel_input(&mut self) {
        self.mode = Mode::Normal;
        self.command_buffer.clear();
        self.status.clear();
        self.input_action = None;
    }

    pub(crate) fn handle_input_key(&mut self, key: KeyEvent) -> Result<()> {
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            if let KeyCode::Char('c') = key.code {
                self.cancel_input();
                return Ok(());
            }
        }
        match key.code {
            KeyCode::Esc => self.cancel_input(),
            KeyCode::Enter => {
                let input = self.command_buffer.clone();
                self.command_buffer.clear();
                self.mode = Mode::Normal;
                self.status.clear();
                self.execute_input_action(&input)?;
            }
            KeyCode::Backspace => {
                self.command_buffer.pop();
                self.update_input_status();
            }
            KeyCode::Char(c) => {
                self.command_buffer.push(c);
                self.update_input_status();
            }
            _ => {}
        }
        Ok(())
    }

    fn execute_input_action(&mut self, input: &str) -> Result<()> {
        let action = self.input_action.take();
        let filename = platform::expand_path(input.trim());
        if filename.is_empty() {
            self.status = "Cancelled".into();
            return Ok(());
        }
        self.tab_mut().filename = filename;
        match action {
            Some(InputAction::Save) => {
                self.save_current()?;
            }
            Some(InputAction::SaveAndQuit) if self.save_current()? => {
                self.quit = true;
            }
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn request_quit(&mut self, force: bool) -> Result<()> {
        if force || !self.config.confirm_quit || !self.any_dirty() {
            self.quit = true;
        } else {
            self.status = "Unsaved changes - use :q! to force quit".into();
        }
        Ok(())
    }

    pub(crate) fn any_dirty(&self) -> bool {
        self.tabs.iter().any(|t| t.buffer.dirty)
    }

    pub(crate) fn save_current(&mut self) -> Result<bool> {
        let trim = self.config.trim_trailing_on_save;
        let eol = self.config.line_ending;
        let (filename, result) = {
            let tab = self.tab_mut();
            if tab.filename.is_empty() {
                self.status = "No filename - use :open <file>".into();
                return Ok(false);
            }
            let res = file::save_file(&mut tab.buffer, &tab.filename, trim, eol);
            (tab.filename.clone(), res)
        };
        match result {
            Ok(()) => {
                let _ = file::remove_backup(&filename);
                add_recent(&filename);
                self.status = format!("Saved: {}", filename);
                self.fire_event("save", &filename);
                Ok(true)
            }
            Err(e) => {
                self.status = format!("Save failed: {}", e);
                Ok(false)
            }
        }
    }

    fn do_replace(&mut self, pattern: &str, replacement: &str) -> Result<()> {
        let re = match Regex::new(pattern) {
            Ok(r) => r,
            Err(e) => {
                self.status = format!("Invalid regex: {}", e);
                return Ok(());
            }
        };
        let (sy, ey) = self.block_range_sort();
        let old_block: Vec<String> = (sy..=ey)
            .map(|y| {
                self.tabs[self.active_tab]
                    .buffer
                    .line(y)
                    .unwrap_or("")
                    .to_string()
            })
            .collect();
        let mut new_block: Vec<String> = Vec::with_capacity(old_block.len());
        let mut count = 0usize;
        for line in &old_block {
            let replaced = re.replace_all(line, replacement).to_string();
            if replaced != *line {
                count += 1;
            }
            new_block.push(replaced);
        }
        if count == 0 {
            self.status = "No matches".into();
            return Ok(());
        }
        let cursor = (self.tab().cursor.cx, self.tab().cursor.cy);
        for (i, line) in new_block.iter().enumerate() {
            self.tab_mut().buffer.lines[sy + i] = line.clone();
        }
        self.tab_mut()
            .buffer
            .record_block_change(sy, old_block, new_block, cursor, cursor);
        self.cancel_visual();
        self.status = format!("Replaced in {} line(s)", count);
        Ok(())
    }

    fn show_stats(&mut self) {
        let tab = self.tab();
        let mut chars = 0usize;
        let mut words = 0usize;
        for line in &tab.buffer.lines {
            chars += line.chars().count();
            words += line.split_whitespace().count();
        }
        self.status = format!(
            "Lines: {} Words: {} Chars: {}",
            tab.buffer.num_lines(),
            words,
            chars
        );
    }

    fn show_word_count(&mut self) {
        let tab = self.tab();
        let mut words = 0usize;
        for line in &tab.buffer.lines {
            words += line.split_whitespace().count();
        }
        self.status = format!("Words: {}", words);
    }

    fn do_insert_date(&mut self) -> Result<()> {
        let text = format_now("%Y-%m-%d");
        self.insert_multiline(&text)
    }

    fn do_insert_time(&mut self) -> Result<()> {
        let text = format_now("%H:%M:%S");
        self.insert_multiline(&text)
    }

    fn do_insert_uuid(&mut self) -> Result<()> {
        let text = generate_uuid();
        self.insert_multiline(&text)
    }

    fn show_pwd(&mut self) {
        match std::env::current_dir() {
            Ok(p) => self.status = p.display().to_string(),
            Err(e) => self.status = format!("Error: {}", e),
        }
    }

    fn do_change_dir(&mut self, path: &str) -> Result<()> {
        let expanded = platform::expand_path(path);
        match std::env::set_current_dir(&expanded) {
            Ok(()) => self.status = format!("cd: {}", expanded),
            Err(e) => self.status = format!("cd failed: {}", e),
        }
        Ok(())
    }

    fn do_run_shell(&mut self, cmdline: &str) -> Result<()> {
        self.status = format!("(shell) {}", cmdline);
        #[cfg(unix)]
        {
            let _ = std::process::Command::new("sh")
                .arg("-c")
                .arg(cmdline)
                .status();
        }
        #[cfg(windows)]
        {
            let _ = std::process::Command::new("cmd")
                .arg("/C")
                .arg(cmdline)
                .status();
        }
        Ok(())
    }

    pub(crate) fn execute_command(&mut self, input: &str) -> Result<()> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Ok(());
        }

        let (cmd_str, force) = if trimmed.ends_with('!')
            && !trimmed.contains(' ')
            && trimmed.len() > 1
        {
            (trimmed.trim_end_matches('!'), true)
        } else {
            (trimmed, false)
        };

        if let Some(sel) = self.saved_selection.take() {
            self.selection = Some(sel);
        }

        let cmd = commands::parse(cmd_str);
        match cmd {
            Command::None => {}
            Command::Save => {
                if self.tab().filename.is_empty() {
                    self.enter_input(InputAction::Save);
                } else {
                    self.save_current()?;
                }
            }
            Command::SaveAs(filename) => {
                let expanded = platform::expand_path(&filename);
                self.tab_mut().filename = expanded;
                self.save_current()?;
            }
            Command::Quit => self.request_quit(force)?,
            Command::SaveQuit => {
                if self.tab().filename.is_empty() {
                    self.enter_input(InputAction::SaveAndQuit);
                } else if self.save_current()? {
                    self.quit = true;
                }
            }
            Command::Open(path) => self.open_file(&path)?,
            Command::NewFile => self.open_empty_tab()?,
            Command::Close | Command::BufferClose => self.close_tab(force)?,
            Command::Reload => self.reload_file(force)?,
            Command::Find(pattern) => {
                if pattern.is_empty() {
                    self.enter_search_mode();
                } else {
                    self.execute_search_pattern(&pattern)?;
                }
            }
            Command::Replace(p, r) => self.do_replace(&p, &r)?,
            Command::Goto(line) => self.goto_line(line)?,
            Command::GotoColumn(col) => self.goto_col(col)?,
            Command::Stats => self.show_stats(),
            Command::WordCount => self.show_word_count(),
            Command::Undo => self.undo()?,
            Command::Redo => self.redo()?,
            Command::Copy(reg) => self.do_yank_line(reg)?,
            Command::Cut(reg) => self.do_delete_line(reg)?,
            Command::Paste(reg) => self.do_paste(reg, true)?,
            Command::DeleteLines => self.do_delete_line(None)?,
            Command::DuplicateLine => self.do_duplicate_line()?,
            Command::MoveLineUp => self.do_move_line_up()?,
            Command::MoveLineDown => self.do_move_line_down()?,
            Command::JoinLines => self.do_join()?,
            Command::DeleteWordForward => self.delete_word_forward()?,
            Command::DeleteWordBackward => self.delete_word_backward()?,
            Command::ToggleCase => self.do_toggle_case()?,
            Command::UpperCase => self.do_upper()?,
            Command::LowerCase => self.do_lower()?,
            Command::TrimSpaces => self.do_trim()?,
            Command::SortLines => self.do_sort()?,
            Command::ReverseLines => self.do_reverse()?,
            Command::StripComments => self.do_strip()?,
            Command::IndentLines => self.do_indent()?,
            Command::UnindentLines => self.do_unindent()?,
            Command::ToggleComment => self.do_comment()?,
            Command::ExpandTabs => self.do_expand_tabs()?,
            Command::Retab => self.do_retab()?,
            Command::SetTab(n) => self.set_tab_size(n)?,
            Command::SetUseTabs(b) => self.set_use_tabs(b)?,
            Command::SetAutoIndent(b) => self.set_auto_indent(b)?,
            Command::SetSmartIndent(b) => self.set_smart_indent(b)?,
            Command::SetGutter(b) => self.set_gutter(b)?,
            Command::SetTheme(name) => self.apply_theme(&name)?,
            Command::SetBackup(b) => self.set_backup(b)?,
            Command::SetBackupInterval(n) => self.set_backup_interval(n)?,
            Command::SetSyntax(b) => self.set_syntax(b)?,
            Command::SetMouse(b) => self.set_mouse(b)?,
            Command::SetPlugins(b) => self.set_plugins(b)?,
            Command::SetAutoPair(b) => self.set_auto_pair(b)?,
            Command::SetBracketMatch(b) => self.set_bracket_match(b)?,
            Command::SetConfirmQuit(b) => self.set_confirm_quit(b)?,
            Command::SetTrimTrailing(b) => self.set_trim_trailing(b)?,
            Command::SetLineEnding(s) => self.set_line_ending(&s)?,
            Command::SetCaseSensitive(b) => self.set_case_sensitive(b)?,
            Command::SetSmartCase(b) => self.set_smart_case(b)?,
            Command::SetWordWrap(b) => self.set_word_wrap(b)?,
            Command::SetWhitespace(b) => self.set_whitespace(b)?,
            Command::SetHighlightLine(b) => self.set_highlight_line(b)?,
            Command::SetTabBar(b) => self.set_tab_bar(b)?,
            Command::SetSessionRestore(b) => self.set_session_restore(b)?,
            Command::ThemeMenu => self.show_theme_menu(),
            Command::ThemeList => self.show_theme_list(),
            Command::ThemeDelete(name) => self.do_theme_delete(&name),
            Command::ThemeSave(name) => self.do_theme_save(&name),
            Command::BufferNext => self.next_tab(),
            Command::BufferPrev => self.prev_tab(),
            Command::BufferFirst => self.first_tab(),
            Command::BufferLast => self.last_tab(),
            Command::BufferList => self.show_buffer_menu(),
            Command::MarkSet(name) => self.set_mark(name),
            Command::MarkGoto(name) => self.goto_mark(name),
            Command::MarkList => self.show_marks_menu(),
            Command::MarkDelete(name) => self.do_delete_mark(name),
            Command::RegisterList => self.show_registers(),
            Command::RegisterClear => {
                self.registers.clear();
                self.status = "Registers cleared".into();
            }
            Command::InsertDate => self.do_insert_date()?,
            Command::InsertTime => self.do_insert_time()?,
            Command::InsertUuid => self.do_insert_uuid()?,
            Command::ShowPwd => self.show_pwd(),
            Command::ChangeDir(path) => self.do_change_dir(&path)?,
            Command::RunShell(cmdline) => self.do_run_shell(&cmdline)?,
            Command::FindFile => self.show_findfile_menu(None),
            Command::RecentFiles => self.show_recent_menu(),
            Command::SessionSave => {
                self.save_session();
                self.status = "Session saved".into();
            }
            Command::SessionRestore => self.try_restore_session(),
            Command::PluginList => self.show_plugins(),
            Command::PluginReload => self.reload_plugins()?,
            Command::PluginDir => self.show_plugin_dir(),
            Command::PluginErrors => self.show_plugin_errors(),
            Command::Version => {
                self.status = format!("{} v{}", version::NAME, version::VERSION);
            }
            Command::Help => {
                self.show_help_menu();
            }
            Command::About => {
                self.status = format!("{} v{} - MIT license", version::NAME, version::VERSION);
            }
            Command::Unknown(raw) => {
                if !self.config.plugins_enabled {
                    self.status = format!("Unknown command: {}", raw);
                    return Ok(());
                }
                let (name, rest) = match raw.split_once(' ') {
                    Some((n, r)) => (n.to_string(), r.to_string()),
                    None => (raw.clone(), String::new()),
                };
                let state = self.current_plugin_state();
                self.plugins.set_state(state);
                if self.plugins.call_command(&name, &rest) {
                    self.drain_plugin_actions()?;
                } else {
                    self.status = format!("Unknown command: {}", raw);
                }
            }
        }
        Ok(())
    }
}

fn format_now(fmt: &str) -> String {
    use std::fmt::Write;
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs / 86_400;
    let sod = secs % 86_400;
    let h = sod / 3600;
    let m = (sod % 3600) / 60;
    let s = sod % 60;
    let (year, month, day) = civil_from_days(days);
    let mut out = String::new();
    let bytes = fmt.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 1 < bytes.len() {
            match bytes[i + 1] as char {
                'Y' => {
                    let _ = write!(out, "{:04}", year);
                }
                'm' => {
                    let _ = write!(out, "{:02}", month);
                }
                'd' => {
                    let _ = write!(out, "{:02}", day);
                }
                'H' => {
                    let _ = write!(out, "{:02}", h);
                }
                'M' => {
                    let _ = write!(out, "{:02}", m);
                }
                'S' => {
                    let _ = write!(out, "{:02}", s);
                }
                _ => {
                    out.push('%');
                    out.push(bytes[i + 1] as char);
                }
            }
            i += 2;
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    out
}

fn civil_from_days(epoch_days: i64) -> (i64, u32, u32) {
    let shifted = epoch_days + 719_468;
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era = (shifted - era * 146_097) as u64;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year_est = (year_of_era as i64) + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_part = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_part + 2) / 5 + 1;
    let month = if month_part < 10 {
        month_part + 3
    } else {
        month_part - 9
    };
    let year = if month <= 2 { year_est + 1 } else { year_est };
    (year, month as u32, day as u32)
}

fn generate_uuid() -> String {
    use rand::Rng;
    let mut bytes = [0u8; 16];
    rand::thread_rng().fill(&mut bytes);
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0], bytes[1], bytes[2], bytes[3],
        bytes[4], bytes[5], bytes[6], bytes[7],
        bytes[8], bytes[9], bytes[10], bytes[11],
        bytes[12], bytes[13], bytes[14], bytes[15],
    )
}