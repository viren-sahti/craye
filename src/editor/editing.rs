use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

use crate::error::Result;
use crate::mode::Mode;
use crate::registers::Register;
use crate::screen::Selection;

use super::movement::{byte_for_vcol, visual_col_of_byte};
use super::{Editor, InputAction};

impl Editor {
    pub fn insert_char(&mut self, c: char) -> Result<()> {
        if self.selection.is_some() && self.mode.is_visual() {
            self.do_cut_selection()?;
        }

        if matches!(c, ')' | ']' | '}' | '"' | '\'') {
            let tab = self.tab();
            if let Some(line) = tab.buffer.line(tab.cursor.cy) {
                if line[tab.cursor.cx..].starts_with(c) {
                    self.tab_mut().cursor.cx += c.len_utf8();
                    return Ok(());
                }
            }
        }

        if self.config.auto_pair {
            let close = match c {
                '(' => Some(')'),
                '[' => Some(']'),
                '{' => Some('}'),
                '"' => Some('"'),
                '\'' => Some('\''),
                _ => None,
            };
            if let Some(cl) = close {
                let mut b1 = [0u8; 4];
                let s1 = c.encode_utf8(&mut b1);
                let mut b2 = [0u8; 4];
                let s2 = cl.encode_utf8(&mut b2);
                let combined = format!("{}{}", s1, s2);
                let tab = self.tab_mut();
                let (cx, cy) = (tab.cursor.cx, tab.cursor.cy);
                tab.buffer.insert_str(cx, cy, &combined)?;
                tab.cursor.cx = cx + s1.len();
                tab.preferred_col = None;
                return Ok(());
            }
        }

        let mut b = [0u8; 4];
        let s = c.encode_utf8(&mut b);
        let tab = self.tab_mut();
        let (cx, cy) = (tab.cursor.cx, tab.cursor.cy);
        tab.buffer.insert_str(cx, cy, s)?;
        tab.cursor.cx = cx + s.len();
        tab.preferred_col = None;
        Ok(())
    }

    pub(crate) fn insert_tab(&mut self) -> Result<()> {
        let spaces = " ".repeat(self.screen.tab_size);
        let tab = self.tab_mut();
        let (cx, cy) = (tab.cursor.cx, tab.cursor.cy);
        tab.buffer.insert_str(cx, cy, &spaces)?;
        tab.cursor.cx = cx + spaces.len();
        tab.preferred_col = None;
        Ok(())
    }

    #[allow(clippy::similar_names)]
    pub(crate) fn insert_newline(&mut self) -> Result<()> {
        if self.selection.is_some() && self.mode.is_visual() {
            self.do_cut_selection()?;
        }
        let tab = self.tab_mut();
        let (cx, cy) = (tab.cursor.cx, tab.cursor.cy);
        let (new_cx, new_cy) = tab.buffer.insert_newline(cx, cy)?;
        tab.cursor.cx = new_cx;
        tab.cursor.cy = new_cy;
        tab.preferred_col = None;
        Ok(())
    }

    pub(crate) fn delete_backward(&mut self) -> Result<()> {
        let tab = self.tab_mut();
        let (cx, cy) = (tab.cursor.cx, tab.cursor.cy);
        if cx > 0 {
            let line = tab.buffer.line(cy).unwrap_or("").to_string();
            let mut prev = cx - 1;
            while prev > 0 && !line.is_char_boundary(prev) {
                prev -= 1;
            }
            tab.buffer.delete_str(prev, cy, cx - prev)?;
            tab.cursor.cx = prev;
        } else if cy > 0 {
            let prev_len = tab.buffer.line_len(cy - 1);
            tab.buffer.join_lines(cy)?;
            tab.cursor.cy = cy - 1;
            tab.cursor.cx = prev_len;
        }
        tab.preferred_col = None;
        Ok(())
    }

    pub(crate) fn delete_forward(&mut self) -> Result<()> {
        let tab = self.tab_mut();
        let (cx, cy) = (tab.cursor.cx, tab.cursor.cy);
        let line_len = tab.buffer.line_len(cy);
        if cx < line_len {
            let line = tab.buffer.line(cy).unwrap_or("").to_string();
            let mut next = cx + 1;
            while next < line.len() && !line.is_char_boundary(next) {
                next += 1;
            }
            tab.buffer.delete_str(cx, cy, next - cx)?;
        } else if cy + 1 < tab.buffer.num_lines() {
            tab.buffer.join_lines(cy + 1)?;
        }
        tab.preferred_col = None;
        Ok(())
    }

    pub(crate) fn delete_word_forward(&mut self) -> Result<()> {
        let (cx, cy) = (self.tab().cursor.cx, self.tab().cursor.cy);
        let (tx, ty) = self.tab().buffer.word_forward(cx, cy);
        if ty == cy && tx > cx {
            self.tab_mut().buffer.delete_str(cx, cy, tx - cx)?;
        } else if ty > cy {
            let line_len = self.tab().buffer.line_len(cy);
            if cx < line_len {
                self.tab_mut().buffer.delete_str(cx, cy, line_len - cx)?;
            }
            self.tab_mut().buffer.join_lines(cy + 1)?;
        }
        Ok(())
    }

    pub(crate) fn delete_word_backward(&mut self) -> Result<()> {
        let (cx, cy) = (self.tab().cursor.cx, self.tab().cursor.cy);
        let (tx, ty) = self.tab().buffer.word_backward(cx, cy);
        if ty == cy && cx > tx {
            self.tab_mut().buffer.delete_str(tx, cy, cx - tx)?;
            self.tab_mut().cursor.cx = tx;
        } else if ty < cy {
            let sel = Selection {
                start_x: tx,
                start_y: ty,
                end_x: cx,
                end_y: cy,
            };
            self.selection = Some(sel);
            self.delete_selection()?;
            self.selection = None;
        }
        Ok(())
    }

    pub(crate) fn delete_to_eol(&mut self) -> Result<()> {
        let (cx, cy) = (self.tab().cursor.cx, self.tab().cursor.cy);
        self.tab_mut().buffer.delete_to_eol(cx, cy)?;
        Ok(())
    }

    pub(crate) fn delete_lines_down(&mut self) -> Result<()> {
        let cy = self.tab().cursor.cy;
        let last = self.tab().buffer.num_lines().saturating_sub(1);
        if cy >= last {
            return self.do_delete_line(None);
        }
        let end = cy + 1;
        let cx = self.tab().cursor.cx;
        let (deleted, new_cursor) = self.tab_mut().buffer.delete_lines(cy, end, (cx, cy))?;
        self.registers.set(None, Register::Linewise(deleted));
        let tab = self.tab_mut();
        tab.cursor.cx = new_cursor.0;
        tab.cursor.cy = new_cursor.1;
        self.status = "Deleted 2 lines".into();
        Ok(())
    }

    pub(crate) fn delete_lines_up(&mut self) -> Result<()> {
        let cy = self.tab().cursor.cy;
        if cy == 0 {
            return self.do_delete_line(None);
        }
        let start = cy - 1;
        let cx = self.tab().cursor.cx;
        let (deleted, new_cursor) = self.tab_mut().buffer.delete_lines(start, cy, (cx, cy))?;
        self.registers.set(None, Register::Linewise(deleted));
        let tab = self.tab_mut();
        tab.cursor.cx = new_cursor.0;
        tab.cursor.cy = new_cursor.1;
        self.status = "Deleted 2 lines".into();
        Ok(())
    }

    pub(crate) fn yank_word(&mut self) -> Result<()> {
        let (cx, cy) = (self.tab().cursor.cx, self.tab().cursor.cy);
        let (ex, ey) = self.tab().buffer.word_forward(cx, cy);
        if ey == cy && ex > cx {
            let line = self.tab().buffer.line(cy).unwrap_or("").to_string();
            let text = line[cx..ex].to_string();
            self.registers.set(None, Register::Charwise(text));
            self.status = "Yanked word".into();
        } else {
            self.do_yank_line(None)?;
        }
        Ok(())
    }

    pub(crate) fn yank_to_eol(&mut self) -> Result<()> {
        let (cx, cy) = (self.tab().cursor.cx, self.tab().cursor.cy);
        let line = self.tab().buffer.line(cy).unwrap_or("").to_string();
        if cx < line.len() {
            self.registers
                .set(None, Register::Charwise(line[cx..].to_string()));
            self.status = "Yanked to EOL".into();
        }
        Ok(())
    }

    pub(crate) fn undo(&mut self) -> Result<()> {
        let tab = self.tab_mut();
        if let Some((cx, cy)) = tab.buffer.undo()? {
            tab.cursor.cx = cx;
            tab.cursor.cy = cy;
            tab.preferred_col = None;
            self.status = "Undo".into();
        } else {
            self.status = "Nothing to undo".into();
        }
        Ok(())
    }

    pub(crate) fn redo(&mut self) -> Result<()> {
        let tab = self.tab_mut();
        if let Some((cx, cy)) = tab.buffer.redo()? {
            tab.cursor.cx = cx;
            tab.cursor.cy = cy;
            tab.preferred_col = None;
            self.status = "Redo".into();
        } else {
            self.status = "Nothing to redo".into();
        }
        Ok(())
    }

    pub(crate) fn do_join(&mut self) -> Result<()> {
        let cy = self.tab().cursor.cy;
        if cy + 1 < self.tab().buffer.num_lines() {
            let (cx, _) = self.tab_mut().buffer.join_lines(cy + 1)?;
            self.tab_mut().cursor.cx = cx;
            self.tab_mut().cursor.cy = cy;
        }
        Ok(())
    }

    pub(crate) fn do_duplicate_line(&mut self) -> Result<()> {
        let cy = self.tab().cursor.cy;
        let cursor = (self.tab().cursor.cx, cy);
        self.tab_mut().buffer.duplicate_line(cy, cursor)?;
        Ok(())
    }

    pub(crate) fn do_move_line_up(&mut self) -> Result<()> {
        let cy = self.tab().cursor.cy;
        let cx = self.tab().cursor.cx;
        let new_y = self.tab_mut().buffer.move_line_up(cy, (cx, cy))?;
        self.tab_mut().cursor.cy = new_y;
        Ok(())
    }

    pub(crate) fn do_move_line_down(&mut self) -> Result<()> {
        let cy = self.tab().cursor.cy;
        let cx = self.tab().cursor.cx;
        let new_y = self.tab_mut().buffer.move_line_down(cy, (cx, cy))?;
        self.tab_mut().cursor.cy = new_y;
        Ok(())
    }

    pub(crate) fn do_toggle_case(&mut self) -> Result<()> {
        if self.selection.is_some() && self.mode.is_visual() {
            return self.do_block_toggle_case();
        }
        let cx = self.tab().cursor.cx;
        let cy = self.tab().cursor.cy;
        let n = self.tab_mut().buffer.toggle_case_at(cx, cy)?;
        if n > 0 {
            self.tab_mut().cursor.cx = cx + n;
        }
        Ok(())
    }

    fn do_block_toggle_case(&mut self) -> Result<()> {
        let Some(sel) = self.selection.clone() else {
            return Ok(());
        };
        let (sx, sy, ex, ey) = sel.ordered();
        let old_block: Vec<String> = (sy..=ey)
            .map(|y| {
                self.tabs[self.active_tab]
                    .buffer
                    .line(y)
                    .unwrap_or("")
                    .to_string()
            })
            .collect();
        let new_block: Vec<String> = old_block
            .iter()
            .enumerate()
            .map(|(i, line)| {
                let y = sy + i;
                let start = if y == sy { sx.min(line.len()) } else { 0 };
                let end = if y == ey {
                    ex.min(line.len())
                } else {
                    line.len()
                };
                let mut result = String::new();
                result.push_str(&line[..start]);
                for ch in line[start..end].chars() {
                    if ch.is_uppercase() {
                        result.push_str(&ch.to_lowercase().collect::<String>());
                    } else if ch.is_lowercase() {
                        result.push_str(&ch.to_uppercase().collect::<String>());
                    } else {
                        result.push(ch);
                    }
                }
                result.push_str(&line[end..]);
                result
            })
            .collect();
        if old_block != new_block {
            let tab = self.tab_mut();
            for (i, line) in new_block.iter().enumerate() {
                tab.buffer.lines[sy + i] = line.clone();
            }
            tab.buffer
                .record_block_change(sy, old_block, new_block, (sx, sy), (sx, sy));
        }
        self.cancel_visual();
        Ok(())
    }

    pub(crate) fn do_copy_selection(&mut self) -> Result<()> {
        if self.mode == Mode::VisualBlock {
            let lines = self.get_block_selection_lines();
            if !lines.is_empty() {
                self.registers
                    .set(None, Register::Charwise(lines.join("\n")));
                self.status = format!("Copied {} line(s)", lines.len());
            }
            self.cancel_visual();
            return Ok(());
        }
        if let Some(text) = self.get_selection_text() {
            self.registers.set(None, Register::Charwise(text));
            self.status = "Copied selection".into();
        } else {
            let line = self
                .tab()
                .buffer
                .line(self.tab().cursor.cy)
                .map(|s| s.to_string());
            if let Some(l) = line {
                self.registers.set(None, Register::Linewise(vec![l]));
                self.status = "Copied line".into();
            }
        }
        self.cancel_visual();
        Ok(())
    }

    pub(crate) fn do_cut_selection(&mut self) -> Result<()> {
        self.do_cut_selection_with(None)
    }

    pub(crate) fn do_cut_selection_with(&mut self, reg: Option<char>) -> Result<()> {
        let was_block = self.mode == Mode::VisualBlock;
        if was_block {
            let lines = self.get_block_selection_lines();
            self.registers
                .set(reg, Register::Charwise(lines.join("\n")));
        } else if let Some(text) = self.get_selection_text() {
            self.registers.set(reg, Register::Charwise(text));
        }
        self.delete_selection()?;
        self.cancel_visual();
        self.status = if was_block {
            "Cut block selection".into()
        } else {
            "Cut selection".into()
        };
        Ok(())
    }

    pub fn delete_selection(&mut self) -> Result<()> {
        let Some(sel) = self.selection.clone() else {
            return Ok(());
        };
        if self.mode == Mode::VisualBlock {
            return self.delete_block_selection();
        }
        let (sx, sy, ex, ey) = sel.ordered();
        let tab = self.tab_mut();
        if sy == ey {
            let line = tab.buffer.line(sy).unwrap_or("").to_string();
            let start = sx.min(line.len());
            let end = ex.min(line.len());
            if start < end {
                tab.buffer.delete_str(start, sy, end - start)?;
            }
            tab.cursor.cx = start;
            tab.cursor.cy = sy;
        } else {
            let old_block: Vec<String> = (sy..=ey)
                .map(|y| tab.buffer.line(y).unwrap_or("").to_string())
                .collect();
            let first = &old_block[0];
            let last = &old_block[old_block.len() - 1];
            let start = sx.min(first.len());
            let end = ex.min(last.len());
            let merged = format!("{}{}", &first[..start], &last[end..]);
            tab.buffer.lines.splice(sy..=ey, std::iter::once(merged));
            let new_block = vec![tab.buffer.lines[sy].clone()];
            let cursor = (tab.cursor.cx, tab.cursor.cy);
            tab.buffer
                .record_block_change(sy, old_block, new_block, cursor, (start, sy));
            tab.cursor.cx = start;
            tab.cursor.cy = sy;
        }
        tab.preferred_col = None;
        Ok(())
    }

    fn delete_block_selection(&mut self) -> Result<()> {
        let Some(sel) = self.selection.clone() else {
            return Ok(());
        };
        let tab_size = self.screen.tab_size;
        let (sx, sy, ex, ey) = sel.ordered();
        let v1 = visual_col_of_byte(self.tab().buffer.line(sy).unwrap_or(""), sx, tab_size);
        let v2 = visual_col_of_byte(self.tab().buffer.line(ey).unwrap_or(""), ex, tab_size);
        let (a, b) = if v1 <= v2 { (v1, v2) } else { (v2, v1) };
        let (y1, y2) = (sy.min(ey), sy.max(ey));

        let old_block: Vec<String> = (y1..=y2)
            .map(|y| self.tab().buffer.line(y).unwrap_or("").to_string())
            .collect();
        let mut new_block = Vec::new();
        for line in &old_block {
            let bs = byte_for_vcol(line, a, tab_size).min(line.len());
            let be = byte_for_vcol(line, b + 1, tab_size).min(line.len());
            if bs < be {
                let mut new_line = line.clone();
                new_line.drain(bs..be);
                new_block.push(new_line);
            } else {
                new_block.push(line.clone());
            }
        }
        if old_block != new_block {
            let tab = self.tab_mut();
            for (i, line) in new_block.iter().enumerate() {
                tab.buffer.lines[y1 + i] = line.clone();
            }
            tab.buffer
                .record_block_change(y1, old_block, new_block, (sx, sy), (sx, sy));
        }
        let new_cx = byte_for_vcol(self.tab().buffer.line(y1).unwrap_or(""), a, tab_size);
        let tab = self.tab_mut();
        tab.cursor.cy = y1;
        tab.cursor.cx = new_cx;
        tab.preferred_col = None;
        Ok(())
    }

    pub(crate) fn do_paste_over_selection(&mut self) -> Result<()> {
        self.delete_selection()?;
        self.do_paste(None, false)?;
        self.cancel_visual();
        Ok(())
    }

    pub(crate) fn do_yank_line(&mut self, reg: Option<char>) -> Result<()> {
        if self.selection.is_some() {
            if self.mode == Mode::VisualBlock {
                let lines = self.get_block_selection_lines();
                self.registers
                    .set(reg, Register::Charwise(lines.join("\n")));
            } else if let Some(text) = self.get_selection_text() {
                self.registers.set(reg, Register::Charwise(text));
            } else {
                let (sy, ey) = self.block_range();
                let lines = self.tab().buffer.yank_lines(sy, ey);
                self.registers.set(reg, Register::Linewise(lines));
            }
            self.cancel_visual();
            self.status = "Yanked".into();
            return Ok(());
        }
        let cy = self.tab().cursor.cy;
        let lines = self.tab().buffer.yank_lines(cy, cy);
        self.registers.set(reg, Register::Linewise(lines));
        self.status = "Yanked line".into();
        Ok(())
    }

    pub(crate) fn do_delete_line(&mut self, reg: Option<char>) -> Result<()> {
        if self.selection.is_some() {
            self.do_cut_selection_with(reg)?;
            self.status = "Deleted selection".into();
            return Ok(());
        }
        let cy = self.tab().cursor.cy;
        let cx = self.tab().cursor.cx;
        let (deleted, new_cursor) = self.tab_mut().buffer.delete_lines(cy, cy, (cx, cy))?;
        self.registers.set(reg, Register::Linewise(deleted));
        let tab = self.tab_mut();
        tab.cursor.cx = new_cursor.0;
        tab.cursor.cy = new_cursor.1;
        self.status = "Deleted line".into();
        Ok(())
    }

    pub(crate) fn do_paste(&mut self, reg: Option<char>, after: bool) -> Result<()> {
        let Some(register) = self.registers.get(reg) else {
            self.status = "Register empty".into();
            return Ok(());
        };
        match register {
            Register::Linewise(lines) => {
                let cy = self.tab().cursor.cy;
                let y = if after { cy + 1 } else { cy };
                let cursor = (self.tab().cursor.cx, cy);
                let new_cursor = self.tab_mut().buffer.insert_lines_at(y, &lines, cursor)?;
                self.tab_mut().cursor.cy = new_cursor.1;
                self.tab_mut().cursor.cx = 0;
            }
            Register::Charwise(text) => {
                self.insert_multiline(&text)?;
            }
        }
        self.status = "Pasted".into();
        Ok(())
    }

    #[allow(clippy::similar_names)]
    pub(crate) fn insert_multiline(&mut self, text: &str) -> Result<()> {
        let lines: Vec<&str> = text.split('\n').collect();
        if lines.len() == 1 {
            let tab = self.tab_mut();
            let (cx, cy) = (tab.cursor.cx, tab.cursor.cy);
            tab.buffer.insert_str(cx, cy, lines[0])?;
            tab.cursor.cx = cx + lines[0].len();
        } else {
            let tab = self.tab_mut();
            let (cx, cy) = (tab.cursor.cx, tab.cursor.cy);
            let current = tab.buffer.line(cy).unwrap_or("").to_string();
            let before = current[..cx].to_string();
            let after = current[cx..].to_string();
            let mut new_lines: Vec<String> = Vec::with_capacity(lines.len());
            new_lines.push(format!("{}{}", before, lines[0]));
            for l in &lines[1..lines.len() - 1] {
                new_lines.push((*l).to_string());
            }
            new_lines.push(format!("{}{}", lines[lines.len() - 1], after));
            tab.buffer.lines.splice(cy..=cy, new_lines.iter().cloned());
            let new_cy = cy + lines.len() - 1;
            let new_cx = lines[lines.len() - 1].len();
            tab.buffer.record_block_change(
                cy,
                vec![current],
                new_lines,
                (cx, cy),
                (new_cx, new_cy),
            );
            tab.cursor.cy = new_cy;
            tab.cursor.cx = new_cx;
        }
        Ok(())
    }

    pub(crate) fn open_line_below(&mut self) -> Result<()> {
        let cy = self.tab().cursor.cy;
        let indent = if self.config.auto_indent {
            self.tab()
                .buffer
                .line(cy)
                .unwrap_or("")
                .chars()
                .take_while(|c| *c == ' ' || *c == '\t')
                .collect::<String>()
        } else {
            String::new()
        };
        let cursor = (self.tab().cursor.cx, cy);
        self.tab_mut()
            .buffer
            .insert_lines_at(cy + 1, std::slice::from_ref(&indent), cursor)?;
        self.tab_mut().cursor.cy = cy + 1;
        self.tab_mut().cursor.cx = indent.len();
        self.enter_insert();
        Ok(())
    }

    pub(crate) fn open_line_above(&mut self) -> Result<()> {
        let cy = self.tab().cursor.cy;
        let indent = if self.config.auto_indent {
            self.tab()
                .buffer
                .line(cy)
                .unwrap_or("")
                .chars()
                .take_while(|c| *c == ' ' || *c == '\t')
                .collect::<String>()
        } else {
            String::new()
        };
        let cursor = (self.tab().cursor.cx, cy);
        self.tab_mut()
            .buffer
            .insert_lines_at(cy, std::slice::from_ref(&indent), cursor)?;
        self.tab_mut().cursor.cy = cy;
        self.tab_mut().cursor.cx = indent.len();
        self.enter_insert();
        Ok(())
    }

    fn input_prompt(&self) -> &'static str {
        match self.input_action {
            Some(InputAction::Save | InputAction::SaveAndQuit) | None => "Filename: ",
        }
    }

    pub fn handle_paste(&mut self, text: &str) -> Result<()> {
        let normalized: String = text
            .chars()
            .filter(|&c| c != '\x1b' && c != '\x07')
            .collect::<String>()
            .replace("\r\n", "\n")
            .replace('\r', "\n");
        match self.mode {
            Mode::Command | Mode::Search | Mode::Input => {
                for ch in normalized.chars() {
                    if ch != '\n' {
                        self.command_buffer.push(ch);
                    }
                }
                let prefix = match self.mode {
                    Mode::Command => ":",
                    Mode::Search => "/",
                    Mode::Input => self.input_prompt(),
                    _ => "",
                };
                self.status = format!("{}{}", prefix, self.command_buffer);
                Ok(())
            }
            Mode::Menu => Ok(()),
            Mode::Visual | Mode::VisualBlock => {
                if self.selection.is_some() {
                    self.do_cut_selection()?;
                }
                self.insert_multiline(&normalized)
            }
            _ => self.insert_multiline(&normalized),
        }
    }

    pub fn flush_paste_burst(&mut self) -> Result<()> {
        let text = std::mem::take(&mut self.paste_buffer);
        if text.is_empty() {
            return Ok(());
        }

        let char_count = text.chars().count();
        let treat_as_paste = match self.mode {
            Mode::Insert | Mode::Command | Mode::Search | Mode::Menu | Mode::Input => true,
            Mode::Normal | Mode::Visual | Mode::VisualBlock => char_count >= 4,
        };

        if treat_as_paste {
            self.handle_paste(&text)
        } else {
            for c in text.chars() {
                let key = if c == '\n' {
                    KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)
                } else if c == '\t' {
                    KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)
                } else {
                    KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)
                };
                if let Err(e) = self.handle_key(key) {
                    self.status = format!("error: {}", e);
                }
            }
            Ok(())
        }
    }

    pub(crate) fn handle_mouse(&mut self, mouse: MouseEvent) {
        if !self.config.mouse_enabled {
            return;
        }
        match mouse.kind {
            MouseEventKind::ScrollUp => {
                let tab = &mut self.tabs[self.active_tab];
                tab.cursor.rowoff = tab.cursor.rowoff.saturating_sub(3);
            }
            MouseEventKind::ScrollDown => {
                let content_h = self.screen.height.saturating_sub(2) as usize;
                let tab = &mut self.tabs[self.active_tab];
                let max_off = tab.buffer.num_lines().saturating_sub(content_h);
                if tab.cursor.rowoff < max_off {
                    tab.cursor.rowoff = (tab.cursor.rowoff + 3).min(max_off);
                }
            }
            MouseEventKind::Down(MouseButton::Left) => {
                let tab_bar_h = usize::from(self.screen.show_tab_bar && self.tabs.len() >= 2);
                let mouse_row = mouse.row as usize;
                let mouse_col = mouse.column as usize;
                if mouse_row < tab_bar_h {
                    return;
                }
                let content_row = mouse_row - tab_bar_h;
                let content_h = self.screen.height.saturating_sub(2) as usize;
                if content_row >= content_h {
                    return;
                }
                let active = self.active_tab;
                let gutter = if self.screen.show_gutter {
                    self.tabs[active]
                        .buffer
                        .num_lines()
                        .max(1)
                        .to_string()
                        .len()
                        + 2
                } else {
                    0
                };
                let tab_size = self.screen.tab_size;
                let tab = &mut self.tabs[active];
                let target_cy = tab.cursor.rowoff + content_row;
                if target_cy < tab.buffer.num_lines() {
                    tab.cursor.cy = target_cy;
                    if mouse_col >= gutter {
                        let target_vcol = mouse_col - gutter;
                        let line = tab.buffer.line(target_cy).unwrap_or("");
                        tab.cursor.cx = byte_for_vcol(line, target_vcol, tab_size);
                    } else {
                        tab.cursor.cx = 0;
                    }
                    tab.preferred_col = None;
                }
                if self.mode.is_visual() {
                    self.mode = Mode::Normal;
                    self.selection = None;
                }
            }
            _ => {}
        }
    }
}
