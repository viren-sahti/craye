use unicode_width::UnicodeWidthChar;

use crate::editor::helpers::is_word_char;
use crate::error::{Error, Result};
use crate::file::{Bom, Eol};

#[derive(Debug, Clone)]
pub enum OpKind {
    CharEdit {
        x: usize,
        y: usize,
        is_insert: bool,
        text: String,
    },
    BlockReplace {
        start_y: usize,
        old_block: Vec<String>,
        new_block: Vec<String>,
    },
    DeleteLines {
        start_y: usize,
        lines: Vec<String>,
    },
    InsertLines {
        start_y: usize,
        lines: Vec<String>,
    },
}

#[derive(Debug, Clone)]
pub struct Op {
    pub kind: OpKind,
    pub cursor_before: (usize, usize),
    pub cursor_after: (usize, usize),
}

pub struct Buffer {
    pub lines: Vec<String>,
    pub dirty: bool,
    pub auto_indent: bool,
    pub smart_indent: bool,
    pub trailing_newline: bool,
    pub eol: Eol,
    pub bom: Bom,
    pub use_tabs: bool,
    pub tab_size: usize,
    pub version: u64,
    undo_stack: Vec<Op>,
    redo_stack: Vec<Op>,
}

pub fn comment_prefix_for(filename: &str) -> &'static str {
    let base = filename.rsplit(['/', '\\']).next().unwrap_or(filename);
    if base == "Makefile"
        || base == "makefile"
        || base == "GNUmakefile"
        || base == "Dockerfile"
    {
        return "# ";
    }
    let ext = match base.rfind('.') {
        Some(pos) => &base[pos..],
        None => "",
    };
    match ext {
        ".py" | ".sh" | ".rb" | ".pl" | ".yaml" | ".yml" | ".toml" | ".bash" | ".zsh"
        | ".fish" | ".mk" | ".cmake" | ".dockerfile" | ".nim" | ".cr" => "# ",
        ".lua" | ".hs" | ".sql" | ".elm" | ".ada" | ".adb" | ".ads" => "-- ",
        ".lisp" | ".clj" | ".cljs" | ".asm" | ".s" | ".ini" | ".cfg" | ".conf" | ".el"
        | ".vim" | ".scm" => "; ",
        ".erl" | ".hrl" | ".tex" | ".sty" | ".cls" | ".m" | ".mat" | ".pro" => "% ",
        ".f" | ".f90" | ".f95" | ".for" | ".cob" | ".cbl" => "! ",
        _ => "// ",
    }
}

pub fn expand_tabs_line(line: &str, tab_size: usize) -> String {
    let mut out = String::with_capacity(line.len());
    let mut vcol = 0usize;
    for ch in line.chars() {
        if ch == '\t' {
            let spaces = tab_size.saturating_sub(vcol % tab_size).max(1);
            for _ in 0..spaces {
                out.push(' ');
            }
            vcol += spaces;
        } else {
            out.push(ch);
            vcol += ch.width().unwrap_or(1);
        }
    }
    out
}

pub fn retab_line(line: &str, tab_size: usize, use_tabs: bool) -> String {
    if tab_size == 0 {
        return line.to_string();
    }
    let indent_len =
        line.len() - line.trim_start_matches([' ', '\t']).len();
    let indent = &line[..indent_len];
    let rest = &line[indent_len..];
    let mut col = 0usize;
    for ch in indent.chars() {
        if ch == '\t' {
            col += tab_size - (col % tab_size);
        } else if ch == ' ' {
            col += 1;
        }
    }
    if use_tabs {
        let tabs = col / tab_size;
        let spaces = col % tab_size;
        format!("{}{}{}", "\t".repeat(tabs), " ".repeat(spaces), rest)
    } else {
        format!("{}{}", " ".repeat(col), rest)
    }
}

fn classify_char(c: char) -> u8 {
    if is_word_char(c) {
        1
    } else if c.is_whitespace() {
        2
    } else {
        3
    }
}

fn next_char_boundary(line: &str, from: usize, forward: bool) -> usize {
    if forward {
        let mut i = from + 1;
        while i < line.len() && !line.is_char_boundary(i) {
            i += 1;
        }
        i.min(line.len())
    } else {
        if from == 0 {
            return 0;
        }
        let mut i = from - 1;
        while i > 0 && !line.is_char_boundary(i) {
            i -= 1;
        }
        i
    }
}

fn char_at(line: &str, byte_pos: usize) -> Option<char> {
    if byte_pos < line.len() {
        line[byte_pos..].chars().next()
    } else {
        None
    }
}

fn step_back_pos(lines: &[String], y: &mut usize, x: &mut usize) -> bool {
    if *x == 0 {
        if *y == 0 {
            return false;
        }
        *y -= 1;
        *x = lines[*y].len();
        true
    } else {
        *x = next_char_boundary(&lines[*y], *x, false);
        true
    }
}

fn dedent_one_level(ws: &str, tab_size: usize) -> String {
    if let Some(rest) = ws.strip_prefix('\t') {
        rest.to_string()
    } else {
        let spaces = ws.chars().take_while(|&c| c == ' ').count();
        let remove = spaces.min(tab_size);
        ws[remove..].to_string()
    }
}

fn find_comment_start(line: &str, marker: &str) -> Option<usize> {
    let marker_bytes = marker.as_bytes();
    if marker_bytes.is_empty() {
        return None;
    }
    let bytes = line.as_bytes();
    let mut in_quote: Option<u8> = None;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = in_quote {
            if b == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if b == q {
                in_quote = None;
            }
        } else if b == b'"' || b == b'\'' || b == b'`' {
            in_quote = Some(b);
        } else if bytes[i..].starts_with(marker_bytes) {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn visual_col_at_byte(line: &str, byte_col: usize, tab_size: usize) -> usize {
    let mut vcol = 0usize;
    let mut byte = 0usize;
    for ch in line.chars() {
        if byte >= byte_col {
            break;
        }
        if ch == '\t' {
            vcol += tab_size.saturating_sub(vcol % tab_size);
        } else {
            vcol += ch.width().unwrap_or(1);
        }
        byte += ch.len_utf8();
    }
    vcol
}

fn byte_for_visual_col(line: &str, vcol: usize, tab_size: usize) -> usize {
    let mut cur = 0usize;
    let mut byte = 0usize;
    for ch in line.chars() {
        if cur >= vcol {
            break;
        }
        let w = if ch == '\t' {
            tab_size.saturating_sub(cur % tab_size)
        } else {
            ch.width().unwrap_or(1)
        };
        cur += w;
        byte += ch.len_utf8();
    }
    byte
}

impl Buffer {
    pub fn new() -> Self {
        Self {
            lines: vec![String::new()],
            dirty: false,
            auto_indent: true,
            smart_indent: true,
            trailing_newline: false,
            eol: Eol::Lf,
            bom: Bom::None,
            use_tabs: false,
            tab_size: 4,
            version: 0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn reset_history(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    pub fn num_lines(&self) -> usize {
        self.lines.len()
    }

    pub fn line(&self, y: usize) -> Option<&str> {
        self.lines.get(y).map(|s| s.as_str())
    }

    pub fn line_len(&self, y: usize) -> usize {
        self.lines.get(y).map(|s| s.len()).unwrap_or(0)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    fn push_op(&mut self, op: Op) {
        self.undo_stack.push(op);
        self.redo_stack.clear();
        self.version = self.version.wrapping_add(1);
    }

    fn apply_insert_raw(&mut self, x: usize, y: usize, text: &str) -> Result<()> {
        if y >= self.lines.len() {
            return Err(Error::Message(format!("insert: line {y} out of range")));
        }
        let line = &mut self.lines[y];
        if x > line.len() {
            return Err(Error::Message(format!("insert: x {x} out of range")));
        }
        if !line.is_char_boundary(x) {
            return Err(Error::Message("insert: x not on char boundary".into()));
        }
        line.insert_str(x, text);
        Ok(())
    }

    fn apply_delete_raw(&mut self, x: usize, y: usize, len: usize) -> Result<()> {
        if y >= self.lines.len() {
            return Err(Error::Message(format!("delete: line {y} out of range")));
        }
        let line = &mut self.lines[y];
        if x + len > line.len() {
            return Err(Error::Message("delete: range out of bounds".into()));
        }
        if !line.is_char_boundary(x) || !line.is_char_boundary(x + len) {
            return Err(Error::Message("delete: not on char boundary".into()));
        }
        line.drain(x..x + len);
        Ok(())
    }

    fn apply_block_raw(
        &mut self,
        start_y: usize,
        count: usize,
        replacement: &[String],
    ) -> Result<()> {
        if start_y + count > self.lines.len() {
            return Err(Error::Message("block: range out of bounds".into()));
        }
        self.lines
            .splice(start_y..start_y + count, replacement.iter().cloned());
        Ok(())
    }

    fn apply_inverse(&mut self, op: &Op) -> Result<()> {
        match &op.kind {
            OpKind::CharEdit {
                x,
                y,
                is_insert,
                text,
            } => {
                if *is_insert {
                    self.apply_delete_raw(*x, *y, text.len())
                } else {
                    self.apply_insert_raw(*x, *y, text)
                }
            }
            OpKind::BlockReplace {
                start_y,
                old_block,
                new_block,
            } => self.apply_block_raw(*start_y, new_block.len(), old_block),
            OpKind::DeleteLines { start_y, lines } => {
                if *start_y > self.lines.len() {
                    return Err(Error::Message("undo delete: start out of bounds".into()));
                }
                for (i, line) in lines.iter().enumerate() {
                    self.lines.insert(start_y + i, line.clone());
                }
                Ok(())
            }
            OpKind::InsertLines { start_y, lines } => {
                if start_y + lines.len() > self.lines.len() {
                    return Err(Error::Message("undo insert: range out of bounds".into()));
                }
                self.lines.drain(*start_y..start_y + lines.len());
                Ok(())
            }
        }
    }

    fn apply_forward(&mut self, op: &Op) -> Result<()> {
        match &op.kind {
            OpKind::CharEdit {
                x,
                y,
                is_insert,
                text,
            } => {
                if *is_insert {
                    self.apply_insert_raw(*x, *y, text)
                } else {
                    self.apply_delete_raw(*x, *y, text.len())
                }
            }
            OpKind::BlockReplace {
                start_y,
                old_block,
                new_block,
            } => self.apply_block_raw(*start_y, old_block.len(), new_block),
            OpKind::DeleteLines { start_y, lines } => {
                if start_y + lines.len() > self.lines.len() {
                    return Err(Error::Message("redo delete: range out of bounds".into()));
                }
                self.lines.drain(*start_y..start_y + lines.len());
                Ok(())
            }
            OpKind::InsertLines { start_y, lines } => {
                if *start_y > self.lines.len() {
                    return Err(Error::Message("redo insert: start out of bounds".into()));
                }
                for (i, line) in lines.iter().enumerate() {
                    self.lines.insert(start_y + i, line.clone());
                }
                Ok(())
            }
        }
    }

    pub fn insert_char(&mut self, x: usize, y: usize, c: char) -> Result<(usize, usize)> {
        let mut buf = [0u8; 4];
        let s = c.encode_utf8(&mut buf);
        self.insert_str(x, y, s)
    }

    pub fn insert_str(&mut self, x: usize, y: usize, text: &str) -> Result<(usize, usize)> {
        if text.is_empty() {
            return Ok((x, y));
        }
        self.apply_insert_raw(x, y, text)?;
        let cursor_after = (x + text.len(), y);
        self.push_op(Op {
            kind: OpKind::CharEdit {
                x,
                y,
                is_insert: true,
                text: text.to_string(),
            },
            cursor_before: (x, y),
            cursor_after,
        });
        self.dirty = true;
        Ok(cursor_after)
    }

    pub fn delete_str(&mut self, x: usize, y: usize, len: usize) -> Result<(usize, usize)> {
        if len == 0 {
            return Ok((x, y));
        }
        if y >= self.lines.len() {
            return Err(Error::Message(format!("delete: line {y} out of range")));
        }
        let line = &self.lines[y];
        if x + len > line.len() {
            return Err(Error::Message("delete: range out of bounds".into()));
        }
        if !line.is_char_boundary(x) || !line.is_char_boundary(x + len) {
            return Err(Error::Message("delete: not on char boundary".into()));
        }
        let text = line[x..x + len].to_string();
        self.apply_delete_raw(x, y, len)?;
        let cursor_after = (x, y);
        self.push_op(Op {
            kind: OpKind::CharEdit {
                x,
                y,
                is_insert: false,
                text,
            },
            cursor_before: (x, y),
            cursor_after,
        });
        self.dirty = true;
        Ok(cursor_after)
    }

    pub fn delete_to_eol(&mut self, cx: usize, cy: usize) -> Result<(usize, usize)> {
        if cy >= self.lines.len() {
            return Err(Error::Message("delete_to_eol: line out of range".into()));
        }
        let len = self.lines[cy].len();
        if cx >= len {
            return Ok((cx, cy));
        }
        if !self.lines[cy].is_char_boundary(cx) {
            return Err(Error::Message("delete_to_eol: not on char boundary".into()));
        }
        self.delete_str(cx, cy, len - cx)
    }

    pub fn replace_char(&mut self, cx: usize, cy: usize, new_char: char) -> Result<()> {
        if cy >= self.lines.len() {
            return Err(Error::Message("replace: line out of range".into()));
        }
        let line = self.lines[cy].clone();
        if cx >= line.len() {
            return Err(Error::Message("replace: x out of range".into()));
        }
        if !line.is_char_boundary(cx) {
            return Err(Error::Message("replace: not on char boundary".into()));
        }
        let old_char = line[cx..].chars().next().unwrap();
        if old_char == new_char {
            return Ok(());
        }
        let mut b = [0u8; 4];
        let new_s = new_char.encode_utf8(&mut b);
        let old_block = vec![line.clone()];
        let mut new_line = line;
        new_line.replace_range(cx..cx + old_char.len_utf8(), new_s);
        let new_block = vec![new_line];
        self.lines[cy] = new_block[0].clone();
        self.record_block_change(cy, old_block, new_block, (cx, cy), (cx, cy));
        Ok(())
    }

    pub fn toggle_case_at(&mut self, cx: usize, cy: usize) -> Result<usize> {
        if cy >= self.lines.len() {
            return Ok(0);
        }
        let line = self.lines[cy].clone();
        if cx >= line.len() {
            return Ok(0);
        }
        if !line.is_char_boundary(cx) {
            return Ok(0);
        }
        let old_char = line[cx..].chars().next().unwrap();
        let new_str: String = if old_char.is_uppercase() {
            old_char.to_lowercase().collect()
        } else if old_char.is_lowercase() {
            old_char.to_uppercase().collect()
        } else {
            return Ok(old_char.len_utf8());
        };
        if new_str == old_char.to_string() {
            return Ok(old_char.len_utf8());
        }
        let old_block = vec![line.clone()];
        let mut new_line = line;
        new_line.replace_range(cx..cx + old_char.len_utf8(), &new_str);
        let new_block = vec![new_line];
        self.lines[cy] = new_block[0].clone();
        self.record_block_change(cy, old_block, new_block, (cx, cy), (cx, cy));
        Ok(new_str.len())
    }

    pub fn insert_newline(&mut self, x: usize, y: usize) -> Result<(usize, usize)> {
        if y >= self.lines.len() {
            return Err(Error::Message(format!("newline: line {y} out of range")));
        }
        if x > self.lines[y].len() {
            return Err(Error::Message("newline: x out of range".into()));
        }
        if !self.lines[y].is_char_boundary(x) {
            return Err(Error::Message("newline: x not on char boundary".into()));
        }

        let old_line = self.lines[y].clone();
        let split = self.lines[y].split_off(x);

        let base_indent: String = if self.auto_indent {
            old_line
                .chars()
                .take_while(|&c| c == ' ' || c == '\t')
                .collect()
        } else {
            String::new()
        };

        let original_indent_len = old_line
            .chars()
            .take_while(|&c| c == ' ' || c == '\t')
            .count();
        let split_for_display: String = if x < original_indent_len {
            split.trim_start().to_string()
        } else {
            split.clone()
        };

        let (indent, new_line_content): (String, String) =
            if self.smart_indent && self.auto_indent {
                let trimmed_original = self.lines[y].trim_end();
                let wants_indent = trimmed_original.ends_with('{')
                    || trimmed_original.ends_with('[')
                    || trimmed_original.ends_with('(');
                let split_trimmed = split_for_display.trim_start();
                let wants_dedent = split_trimmed.starts_with('}')
                    || split_trimmed.starts_with(']')
                    || split_trimmed.starts_with(')');
                if wants_dedent {
                    let dedented = dedent_one_level(&base_indent, self.tab_size);
                    (dedented, split_for_display)
                } else if wants_indent {
                    let extra = if self.use_tabs {
                        "\t".to_string()
                    } else {
                        " ".repeat(self.tab_size)
                    };
                    (format!("{}{}", base_indent, extra), split_for_display)
                } else {
                    (base_indent, split_for_display)
                }
            } else {
                (base_indent, split_for_display)
            };

        let new_line = format!("{}{}", indent, new_line_content);
        let cursor_col = indent.len();
        self.lines.insert(y + 1, new_line);

        let new_block = vec![self.lines[y].clone(), self.lines[y + 1].clone()];
        let cursor_after = (cursor_col, y + 1);
        self.push_op(Op {
            kind: OpKind::BlockReplace {
                start_y: y,
                old_block: vec![old_line],
                new_block,
            },
            cursor_before: (x, y),
            cursor_after,
        });
        self.dirty = true;
        Ok(cursor_after)
    }

    pub fn join_lines(&mut self, y: usize) -> Result<(usize, usize)> {
        if y == 0 || y >= self.lines.len() {
            return Err(Error::Message(format!("join: line {y} out of range")));
        }
        let prev_len = self.lines[y - 1].len();
        let old_block = vec![self.lines[y - 1].clone(), self.lines[y].clone()];
        let merged = format!("{}{}", self.lines[y - 1], self.lines[y].trim_start());
        self.lines[y - 1] = merged;
        self.lines.remove(y);

        let cursor = (prev_len, y - 1);
        let new_block = vec![self.lines[y - 1].clone()];
        self.push_op(Op {
            kind: OpKind::BlockReplace {
                start_y: y - 1,
                old_block,
                new_block,
            },
            cursor_before: cursor,
            cursor_after: cursor,
        });
        self.dirty = true;
        Ok(cursor)
    }

    pub fn undo(&mut self) -> Result<Option<(usize, usize)>> {
        let Some(op) = self.undo_stack.pop() else {
            return Ok(None);
        };
        match self.apply_inverse(&op) {
            Ok(()) => {
                let cursor = op.cursor_before;
                self.redo_stack.push(op);
                self.dirty = true;
                self.version = self.version.wrapping_add(1);
                Ok(Some(cursor))
            }
            Err(e) => {
                self.undo_stack.push(op);
                Err(e)
            }
        }
    }

    pub fn redo(&mut self) -> Result<Option<(usize, usize)>> {
        let Some(op) = self.redo_stack.pop() else {
            return Ok(None);
        };
        match self.apply_forward(&op) {
            Ok(()) => {
                let cursor = op.cursor_after;
                self.undo_stack.push(op);
                self.dirty = true;
                self.version = self.version.wrapping_add(1);
                Ok(Some(cursor))
            }
            Err(e) => {
                self.redo_stack.push(op);
                Err(e)
            }
        }
    }

    fn apply_block_edit<F>(
        &mut self,
        start_y: usize,
        end_y: usize,
        cursor: (usize, usize),
        f: F,
    ) -> Result<(usize, usize)>
    where
        F: FnOnce(&[String]) -> Vec<String>,
    {
        let (start, end) = if start_y > end_y {
            (end_y, start_y)
        } else {
            (start_y, end_y)
        };
        if self.lines.is_empty() {
            return Ok(cursor);
        }
        let end = end.min(self.lines.len() - 1);
        if start > end {
            return Ok(cursor);
        }
        let old_block: Vec<String> = (start..=end).map(|i| self.lines[i].clone()).collect();
        let new_block = f(&old_block);
        if new_block.len() != old_block.len() {
            return Err(Error::Message(
                "block edit must preserve line count".into(),
            ));
        }
        if new_block == old_block {
            return Ok(cursor);
        }
        for (i, line) in new_block.iter().enumerate() {
            self.lines[start + i] = line.clone();
        }
        self.push_op(Op {
            kind: OpKind::BlockReplace {
                start_y: start,
                old_block,
                new_block,
            },
            cursor_before: cursor,
            cursor_after: cursor,
        });
        self.dirty = true;
        Ok(cursor)
    }

    pub fn toggle_comment(
        &mut self,
        start_y: usize,
        end_y: usize,
        filename: &str,
        cursor: (usize, usize),
    ) -> Result<(usize, usize)> {
        let (start, end) = if start_y > end_y {
            (end_y, start_y)
        } else {
            (start_y, end_y)
        };
        if self.lines.is_empty() {
            return Ok(cursor);
        }
        let end = end.min(self.lines.len() - 1);
        if start > end {
            return Ok(cursor);
        }

        let prefix = comment_prefix_for(filename);

        let mut all_commented = true;
        let mut any_nonempty = false;
        for line in self.lines.iter().take(end + 1).skip(start) {
            if line.trim().is_empty() {
                continue;
            }
            any_nonempty = true;
            let indent_len = line.len() - line.trim_start().len();
            if !line[indent_len..].starts_with(prefix) {
                all_commented = false;
                break;
            }
        }
        if !any_nonempty {
            return Ok(cursor);
        }

        let old_block: Vec<String> = (start..=end).map(|i| self.lines[i].clone()).collect();

        if all_commented {
            for line in self.lines.iter_mut().take(end + 1).skip(start) {
                if line.trim().is_empty() {
                    continue;
                }
                let indent_len = line.len() - line.trim_start().len();
                if line[indent_len..].starts_with(prefix) {
                    line.replace_range(indent_len..indent_len + prefix.len(), "");
                }
            }
        } else {
            for line in self.lines.iter_mut().take(end + 1).skip(start) {
                if line.trim().is_empty() {
                    continue;
                }
                let indent_len = line.len() - line.trim_start().len();
                if !line[indent_len..].starts_with(prefix) {
                    line.insert_str(indent_len, prefix);
                }
            }
        }

        let new_block: Vec<String> = (start..=end).map(|i| self.lines[i].clone()).collect();
        if new_block == old_block {
            return Ok(cursor);
        }
        self.push_op(Op {
            kind: OpKind::BlockReplace {
                start_y: start,
                old_block,
                new_block,
            },
            cursor_before: cursor,
            cursor_after: cursor,
        });
        self.dirty = true;
        Ok(cursor)
    }

    pub fn sort_lines(
        &mut self,
        start_y: usize,
        end_y: usize,
        cursor: (usize, usize),
    ) -> Result<(usize, usize)> {
        self.apply_block_edit(start_y, end_y, cursor, |block| {
            let mut v = block.to_vec();
            v.sort();
            v
        })
    }

    pub fn reverse_lines(
        &mut self,
        start_y: usize,
        end_y: usize,
        cursor: (usize, usize),
    ) -> Result<(usize, usize)> {
        self.apply_block_edit(start_y, end_y, cursor, |block| {
            let mut v = block.to_vec();
            v.reverse();
            v
        })
    }

    pub fn upper_case(
        &mut self,
        start_y: usize,
        end_y: usize,
        cursor: (usize, usize),
    ) -> Result<(usize, usize)> {
        self.apply_block_edit(start_y, end_y, cursor, |block| {
            block.iter().map(|l| l.to_uppercase()).collect()
        })
    }

    pub fn lower_case(
        &mut self,
        start_y: usize,
        end_y: usize,
        cursor: (usize, usize),
    ) -> Result<(usize, usize)> {
        self.apply_block_edit(start_y, end_y, cursor, |block| {
            block.iter().map(|l| l.to_lowercase()).collect()
        })
    }

    pub fn trim_spaces(
        &mut self,
        start_y: usize,
        end_y: usize,
        cursor: (usize, usize),
    ) -> Result<(usize, usize)> {
        self.apply_block_edit(start_y, end_y, cursor, |block| {
            block.iter().map(|l| l.trim_end().to_string()).collect()
        })
    }

    pub fn strip_comments(
        &mut self,
        start_y: usize,
        end_y: usize,
        filename: &str,
        cursor: (usize, usize),
    ) -> Result<(usize, usize)> {
        let prefix = comment_prefix_for(filename).trim_end().to_string();
        self.apply_block_edit(start_y, end_y, cursor, move |block| {
            block
                .iter()
                .map(|l| match find_comment_start(l, &prefix) {
                    Some(pos) => l[..pos].trim_end().to_string(),
                    None => l.clone(),
                })
                .collect()
        })
    }

    pub fn indent_lines(
        &mut self,
        start_y: usize,
        end_y: usize,
        tab_size: usize,
        use_tabs: bool,
        cursor: (usize, usize),
    ) -> Result<(usize, usize)> {
        let prefix = if use_tabs {
            "\t".to_string()
        } else {
            " ".repeat(tab_size)
        };
        self.apply_block_edit(start_y, end_y, cursor, move |block| {
            block
                .iter()
                .map(|l| {
                    if l.is_empty() {
                        String::new()
                    } else {
                        format!("{}{}", prefix, l)
                    }
                })
                .collect()
        })
    }

    pub fn unindent_lines(
        &mut self,
        start_y: usize,
        end_y: usize,
        tab_size: usize,
        cursor: (usize, usize),
    ) -> Result<(usize, usize)> {
        self.apply_block_edit(start_y, end_y, cursor, move |block| {
            block
                .iter()
                .map(|l| {
                    if let Some(rest) = l.strip_prefix('\t') {
                        rest.to_string()
                    } else {
                        let spaces = l.chars().take_while(|&c| c == ' ').count().min(tab_size);
                        l[spaces..].to_string()
                    }
                })
                .collect()
        })
    }

    pub fn record_block_change(
        &mut self,
        start_y: usize,
        old_block: Vec<String>,
        new_block: Vec<String>,
        cursor_before: (usize, usize),
        cursor_after: (usize, usize),
    ) {
        if old_block == new_block {
            return;
        }
        self.push_op(Op {
            kind: OpKind::BlockReplace {
                start_y,
                old_block,
                new_block,
            },
            cursor_before,
            cursor_after,
        });
        self.dirty = true;
    }

    pub fn word_forward(&self, cx: usize, cy: usize) -> (usize, usize) {
        let num = self.lines.len();
        if num == 0 {
            return (0, 0);
        }
        let mut y = cy.min(num - 1);
        let mut x = cx.min(self.lines[y].len());

        if x < self.lines[y].len() {
            let c = self.lines[y][x..].chars().next().unwrap();
            let k = classify_char(c);
            if k != 2 {
                while x < self.lines[y].len() {
                    let c2 = self.lines[y][x..].chars().next().unwrap();
                    if classify_char(c2) != k {
                        break;
                    }
                    x += c2.len_utf8();
                }
            }
        }

        loop {
            if x < self.lines[y].len() {
                let c = self.lines[y][x..].chars().next().unwrap();
                if c.is_whitespace() {
                    x += c.len_utf8();
                    continue;
                }
                return (x, y);
            }
            if y + 1 < num {
                y += 1;
                x = 0;
                continue;
            }
            return (self.lines[y].len(), y);
        }
    }

    pub fn word_backward(&self, cx: usize, cy: usize) -> (usize, usize) {
        let num = self.lines.len();
        if num == 0 {
            return (0, 0);
        }
        let mut y = cy.min(num - 1);
        let mut x = cx.min(self.lines[y].len());

        if !step_back_pos(&self.lines, &mut y, &mut x) {
            return (0, 0);
        }

        loop {
            match char_at(&self.lines[y], x) {
                Some(c) if !c.is_whitespace() => break,
                _ => {
                    if !step_back_pos(&self.lines, &mut y, &mut x) {
                        return (0, 0);
                    }
                }
            }
        }

        let ch = char_at(&self.lines[y], x).unwrap_or('\0');
        let k = classify_char(ch);
        while x > 0 {
            let p = next_char_boundary(&self.lines[y], x, false);
            if p == x {
                break;
            }
            let cp = char_at(&self.lines[y], p).unwrap_or('\0');
            if classify_char(cp) != k {
                break;
            }
            x = p;
        }
        (x, y)
    }

    pub fn word_end(&self, cx: usize, cy: usize) -> (usize, usize) {
        let num = self.lines.len();
        if num == 0 {
            return (0, 0);
        }
        let mut y = cy.min(num - 1);
        let mut x = cx.min(self.lines[y].len());

        if x < self.lines[y].len() {
            let c = self.lines[y][x..].chars().next().unwrap();
            x += c.len_utf8();
        }

        loop {
            if x < self.lines[y].len() {
                let c = self.lines[y][x..].chars().next().unwrap();
                if c.is_whitespace() {
                    x += c.len_utf8();
                    continue;
                }
                break;
            }
            if y + 1 < num {
                y += 1;
                x = 0;
                continue;
            }
            return (self.lines[y].len().saturating_sub(1), y);
        }

        if x < self.lines[y].len() {
            let c = self.lines[y][x..].chars().next().unwrap();
            let k = classify_char(c);
            while x < self.lines[y].len() {
                let c2 = self.lines[y][x..].chars().next().unwrap();
                if classify_char(c2) != k {
                    break;
                }
                x += c2.len_utf8();
            }
        }

        if x > 0 {
            x = next_char_boundary(&self.lines[y], x, false);
        }
        (x, y)
    }

    pub fn delete_lines(
        &mut self,
        start_y: usize,
        end_y: usize,
        cursor_before: (usize, usize),
    ) -> Result<(Vec<String>, (usize, usize))> {
        let (start, end) = if start_y > end_y {
            (end_y, start_y)
        } else {
            (start_y, end_y)
        };
        if self.lines.is_empty() {
            return Ok((Vec::new(), cursor_before));
        }
        let end = end.min(self.lines.len() - 1);
        if start > end {
            return Ok((Vec::new(), cursor_before));
        }
        let deleted: Vec<String> = (start..=end).map(|i| self.lines[i].clone()).collect();
        let count = end - start + 1;

        if count == self.lines.len() {
            let old_block = self.lines.clone();
            let new_block = vec![String::new()];
            self.lines = new_block.clone();
            self.record_block_change(0, old_block, new_block, cursor_before, (0, 0));
            return Ok((deleted, (0, 0)));
        }

        self.lines.drain(start..=end);
        let new_y = start.min(self.lines.len() - 1);
        let new_cursor = (0, new_y);
        self.push_op(Op {
            kind: OpKind::DeleteLines {
                start_y: start,
                lines: deleted.clone(),
            },
            cursor_before,
            cursor_after: new_cursor,
        });
        self.dirty = true;
        Ok((deleted, new_cursor))
    }

    pub fn insert_lines_at(
        &mut self,
        y: usize,
        lines: &[String],
        cursor_before: (usize, usize),
    ) -> Result<(usize, usize)> {
        if y > self.lines.len() {
            return Err(Error::Message("insert_lines: bad y".into()));
        }
        if lines.is_empty() {
            return Ok(cursor_before);
        }
        for (i, line) in lines.iter().enumerate() {
            self.lines.insert(y + i, line.clone());
        }
        let new_cursor = (0, y);
        self.push_op(Op {
            kind: OpKind::InsertLines {
                start_y: y,
                lines: lines.to_vec(),
            },
            cursor_before,
            cursor_after: new_cursor,
        });
        self.dirty = true;
        Ok(new_cursor)
    }

    pub fn yank_lines(&self, start_y: usize, end_y: usize) -> Vec<String> {
        let (start, end) = if start_y > end_y {
            (end_y, start_y)
        } else {
            (start_y, end_y)
        };
        if self.lines.is_empty() {
            return Vec::new();
        }
        let end = end.min(self.lines.len() - 1);
        (start..=end).map(|i| self.lines[i].clone()).collect()
    }

    pub fn duplicate_line(
        &mut self,
        y: usize,
        cursor_before: (usize, usize),
    ) -> Result<(usize, usize)> {
        if y >= self.lines.len() {
            return Err(Error::Message("duplicate_line: bad y".into()));
        }
        let line = self.lines[y].clone();
        self.insert_lines_at(y + 1, &[line], cursor_before)
    }

    pub fn move_line_up(&mut self, y: usize, cursor: (usize, usize)) -> Result<usize> {
        if y == 0 || y >= self.lines.len() {
            return Ok(y);
        }
        let old_block = vec![self.lines[y - 1].clone(), self.lines[y].clone()];
        let new_block = vec![self.lines[y].clone(), self.lines[y - 1].clone()];
        self.lines[y - 1] = new_block[0].clone();
        self.lines[y] = new_block[1].clone();
        self.record_block_change(y - 1, old_block, new_block, cursor, (cursor.0, y - 1));
        Ok(y - 1)
    }

    pub fn move_line_down(&mut self, y: usize, cursor: (usize, usize)) -> Result<usize> {
        if y + 1 >= self.lines.len() {
            return Ok(y);
        }
        let old_block = vec![self.lines[y].clone(), self.lines[y + 1].clone()];
        let new_block = vec![self.lines[y + 1].clone(), self.lines[y].clone()];
        self.lines[y] = new_block[0].clone();
        self.lines[y + 1] = new_block[1].clone();
        self.record_block_change(y, old_block, new_block, cursor, (cursor.0, y + 1));
        Ok(y + 1)
    }

    pub fn expand_tabs_all(
        &mut self,
        tab_size: usize,
        cursor: (usize, usize),
    ) -> Result<(usize, usize)> {
        let (cx, cy) = cursor;
        let old_vcol = self
            .lines
            .get(cy)
            .map(|l| visual_col_at_byte(l, cx, tab_size))
            .unwrap_or(0);
        let old_block = self.lines.clone();
        let new_block: Vec<String> = old_block
            .iter()
            .map(|l| expand_tabs_line(l, tab_size))
            .collect();
        if new_block == old_block {
            return Ok(cursor);
        }
        self.lines = new_block.clone();
        let new_cx = self
            .lines
            .get(cy)
            .map(|l| byte_for_visual_col(l, old_vcol, tab_size))
            .unwrap_or(0);
        self.record_block_change(0, old_block, new_block, cursor, (new_cx, cy));
        Ok((new_cx, cy))
    }

    pub fn retab_all(
        &mut self,
        tab_size: usize,
        use_tabs: bool,
        cursor: (usize, usize),
    ) -> Result<(usize, usize)> {
        let (cx, cy) = cursor;
        let old_vcol = self
            .lines
            .get(cy)
            .map(|l| visual_col_at_byte(l, cx, tab_size))
            .unwrap_or(0);
        let old_block = self.lines.clone();
        let new_block: Vec<String> = old_block
            .iter()
            .map(|l| retab_line(l, tab_size, use_tabs))
            .collect();
        if new_block == old_block {
            return Ok(cursor);
        }
        self.lines = new_block.clone();
        let new_cx = self
            .lines
            .get(cy)
            .map(|l| byte_for_visual_col(l, old_vcol, tab_size))
            .unwrap_or(0);
        self.record_block_change(0, old_block, new_block, cursor, (new_cx, cy));
        Ok((new_cx, cy))
    }
}

impl Default for Buffer {
    fn default() -> Self {
        Self::new()
    }
}