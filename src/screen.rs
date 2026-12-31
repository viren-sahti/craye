use std::io::{self, Write};

use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::queue;
use crossterm::style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor};
use crossterm::terminal::{self, Clear, ClearType};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::buffer::Buffer;
use crate::cursor::Cursor;
use crate::mode::Mode;
use crate::search::Search;
use crate::syntax::{Span, TokenKind};
use crate::theme::Theme;
use crate::version;

#[derive(Clone, Debug)]
pub struct Selection {
    pub start_x: usize,
    pub start_y: usize,
    pub end_x: usize,
    pub end_y: usize,
}

impl Selection {
    pub fn ordered(&self) -> (usize, usize, usize, usize) {
        if (self.start_y, self.start_x) <= (self.end_y, self.end_x) {
            (self.start_x, self.start_y, self.end_x, self.end_y)
        } else {
            (self.end_x, self.end_y, self.start_x, self.start_y)
        }
    }

    pub fn contains(&self, x: usize, y: usize) -> bool {
        let (sx, sy, ex, ey) = self.ordered();
        if y < sy || y > ey {
            return false;
        }
        if y == sy && y == ey {
            return x >= sx && x < ex;
        }
        if y == sy {
            return x >= sx;
        }
        if y == ey {
            return x < ex;
        }
        true
    }

    pub fn is_empty(&self) -> bool {
        self.start_x == self.end_x && self.start_y == self.end_y
    }
}

#[derive(Clone, Debug)]
pub struct TabInfo {
    pub name: String,
    pub modified: bool,
}

#[derive(Clone, Debug)]
pub struct MenuState {
    pub title: String,
    pub items: Vec<String>,
    pub selected: usize,
    pub footer: String,
}

pub struct RenderContext<'a> {
    pub buffer: &'a Buffer,
    pub cursor: &'a mut Cursor,
    pub filename: &'a str,
    pub mode: Mode,
    pub selection: Option<&'a Selection>,
    pub status: &'a str,
    pub menu: Option<&'a MenuState>,
    pub search: Option<&'a Search>,
    pub syntax_spans: Option<&'a [Vec<Span>]>,
    pub tabs: &'a [TabInfo],
    pub active_tab: usize,
}

pub struct Screen {
    pub width: u16,
    pub height: u16,
    pub theme: Theme,
    pub syntax_enabled: bool,
    pub show_gutter: bool,
    pub tab_size: usize,
    pub bracket_match: bool,
    pub scroll_off: bool,
    pub scroll_off_pad: usize,
    pub show_whitespace: bool,
    pub highlight_current_line: bool,
    pub show_tab_bar: bool,
    pub word_wrap: bool,
}

struct Cell {
    content: String,
    byte_idx: usize,
    width: usize,
    is_tab: bool,
}

#[derive(Clone, Copy, Debug)]
struct VisualLine {
    filerow: usize,
    byte_start: usize,
    byte_end: usize,
}

impl Screen {
    pub fn new(theme: Theme) -> Self {
        let (w, h) = terminal::size().unwrap_or((80, 24));
        Self {
            width: w.max(20),
            height: h.max(6),
            theme,
            syntax_enabled: true,
            show_gutter: true,
            tab_size: 4,
            bracket_match: true,
            scroll_off: true,
            scroll_off_pad: 3,
            show_whitespace: false,
            highlight_current_line: true,
            show_tab_bar: true,
            word_wrap: false,
        }
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    pub fn resize(&mut self, w: u16, h: u16) {
        self.width = w.max(20);
        self.height = h.max(6);
    }

    fn tab_bar_height(&self, tabs: &[TabInfo]) -> u16 {
        u16::from(self.show_tab_bar && tabs.len() >= 2)
    }

    fn gutter_width(&self, num_lines: usize) -> usize {
        if !self.show_gutter {
            return 0;
        }
        let digits = num_lines.max(1).to_string().len();
        digits + 2
    }

    fn abs_visual_row(&self, cy: usize, cx: usize, buffer: &Buffer, cols: usize) -> usize {
        let mut row = 0usize;
        for y in 0..cy {
            let line = buffer.line(y).unwrap_or("");
            row += wrap_line_to_chunks(line, cols, self.tab_size).len();
        }
        let line = buffer.line(cy).unwrap_or("");
        let chunks = wrap_line_to_chunks(line, cols, self.tab_size);
        if chunks.is_empty() {
            return row;
        }
        for (i, (_, be)) in chunks.iter().enumerate() {
            if cx < *be {
                return row + i;
            }
        }
        row + chunks.len().saturating_sub(1)
    }

    fn abs_visual_row_start(&self, rowoff: usize, buffer: &Buffer, cols: usize) -> usize {
        let mut row = 0usize;
        for y in 0..rowoff {
            let line = buffer.line(y).unwrap_or("");
            row += wrap_line_to_chunks(line, cols, self.tab_size).len();
        }
        row
    }

    fn rowoff_for_vrow(
        &self,
        target_vrow: usize,
        buffer: &Buffer,
        cols: usize,
        max_rowoff: usize,
    ) -> usize {
        let mut vrow = 0usize;
        let mut rowoff = 0usize;
        while rowoff < max_rowoff {
            let line = buffer.line(rowoff).unwrap_or("");
            let chunks = wrap_line_to_chunks(line, cols, self.tab_size).len();
            if vrow + chunks > target_vrow {
                break;
            }
            vrow += chunks;
            rowoff += 1;
        }
        rowoff
    }

    fn scroll_cursor(&self, cursor: &mut Cursor, buffer: &Buffer, content_height: usize) {
        let num_lines = buffer.num_lines();
        if num_lines == 0 {
            return;
        }
        if cursor.cy >= num_lines {
            cursor.cy = num_lines - 1;
        }
        let line = buffer.line(cursor.cy).unwrap_or("");
        if cursor.cx > line.len() {
            cursor.cx = line.len();
        }
        if !line.is_char_boundary(cursor.cx) {
            cursor.cx = floor_char_boundary(line, cursor.cx);
        }

        cursor.rx = visual_col_of_byte(line, cursor.cx, self.tab_size);

        let gutter = self.gutter_width(num_lines);
        let usable_cols = self.width.saturating_sub(gutter as u16).max(1) as usize;
        let content_height = content_height.max(1);

        let margin = if self.scroll_off {
            self.scroll_off_pad.min(content_height / 2)
        } else {
            0
        };

        if self.word_wrap {
            cursor.coloff = 0;
            let cursor_vrow = self.abs_visual_row(cursor.cy, cursor.cx, buffer, usable_cols);
            let rowoff_vrow = self.abs_visual_row_start(cursor.rowoff, buffer, usable_cols);

            if cursor_vrow < rowoff_vrow + margin {
                let target = cursor_vrow.saturating_sub(margin);
                cursor.rowoff = self.rowoff_for_vrow(target, buffer, usable_cols, cursor.cy);
            } else if cursor_vrow + margin >= rowoff_vrow + content_height {
                let target = cursor_vrow + margin + 1 - content_height;
                cursor.rowoff = self.rowoff_for_vrow(target, buffer, usable_cols, cursor.cy);
            }
            if cursor.cy < cursor.rowoff {
                cursor.rowoff = cursor.cy;
            }
            return;
        }

        if cursor.cy < cursor.rowoff + margin {
            cursor.rowoff = cursor.cy.saturating_sub(margin);
        }
        if cursor.cy + margin >= cursor.rowoff + content_height {
            cursor.rowoff = cursor.cy + margin + 1 - content_height;
        }
        if cursor.cy < cursor.rowoff {
            cursor.rowoff = cursor.cy;
        }

        if cursor.rx < cursor.coloff + margin {
            cursor.coloff = cursor.rx.saturating_sub(margin);
        }
        if cursor.rx + margin >= cursor.coloff + usable_cols {
            cursor.coloff = cursor.rx + margin + 1 - usable_cols;
        }
        if cursor.rx < cursor.coloff {
            cursor.coloff = cursor.rx;
        }
    }

    fn compute_visual_lines(
        &self,
        buffer: &Buffer,
        from_filerow: usize,
        max_rows: usize,
        usable_cols: usize,
    ) -> Vec<VisualLine> {
        let mut result = Vec::new();
        let num_lines = buffer.num_lines();
        let mut y = from_filerow;
        while y < num_lines && result.len() < max_rows {
            let line = buffer.line(y).unwrap_or("");
            if self.word_wrap {
                let chunks = wrap_line_to_chunks(line, usable_cols, self.tab_size);
                for (bs, be) in chunks {
                    if result.len() >= max_rows {
                        break;
                    }
                    result.push(VisualLine {
                        filerow: y,
                        byte_start: bs,
                        byte_end: be,
                    });
                }
            } else {
                result.push(VisualLine {
                    filerow: y,
                    byte_start: 0,
                    byte_end: line.len(),
                });
            }
            y += 1;
        }
        result
    }

    pub fn refresh(&mut self, ctx: RenderContext) -> io::Result<()> {
        let (w, h) = terminal::size().unwrap_or((self.width, self.height));
        self.resize(w, h);

        let RenderContext {
            buffer,
            cursor,
            filename,
            mode,
            selection,
            status,
            menu,
            search,
            syntax_spans,
            tabs,
            active_tab,
        } = ctx;

        let tab_bar_h = self.tab_bar_height(tabs);
        let content_height = self
            .height
            .saturating_sub(2)
            .saturating_sub(tab_bar_h)
            .max(1);
        let content_top = tab_bar_h;
        let status_row = self.height - 2;
        let message_row = self.height - 1;

        self.scroll_cursor(cursor, buffer, content_height as usize);

        let mut out: Vec<u8> = Vec::with_capacity(16384);
        queue!(out, Hide)?;
        queue!(out, SetBackgroundColor(self.theme.bg))?;
        queue!(out, SetForegroundColor(self.theme.fg))?;

        if tab_bar_h > 0 {
            self.draw_tab_bar(&mut out, tabs, active_tab)?;
        }

        self.draw_content(
            &mut out,
            buffer,
            cursor,
            filename,
            mode,
            selection,
            search,
            syntax_spans,
            content_top,
            content_height,
        )?;

        self.draw_status(&mut out, buffer, cursor, filename, mode, status_row)?;
        self.draw_message(&mut out, status, message_row)?;

        if let Some(m) = menu {
            self.draw_menu(&mut out, m, content_top, content_height)?;
        } else {
            let (cx, cy) = self.cursor_screen_pos(cursor, buffer, content_top);
            queue!(out, MoveTo(cx, cy))?;
            queue!(out, Show)?;
        }

        queue!(out, ResetColor)?;

        let mut stdout = io::stdout();
        stdout.write_all(&out)?;
        stdout.flush()?;
        Ok(())
    }

    fn cursor_visual_pos(&self, cursor: &Cursor, buffer: &Buffer, cols: usize) -> (usize, usize) {
        let mut row_offset = 0usize;
        for y in cursor.rowoff..cursor.cy {
            let line = buffer.line(y).unwrap_or("");
            row_offset += wrap_line_to_chunks(line, cols, self.tab_size).len();
        }
        let line = buffer.line(cursor.cy).unwrap_or("");
        let chunks = wrap_line_to_chunks(line, cols, self.tab_size);
        if chunks.is_empty() {
            return (row_offset, 0);
        }
        let mut chunk_idx = chunks.len() - 1;
        for (i, (_, be)) in chunks.iter().enumerate() {
            if cursor.cx < *be {
                chunk_idx = i;
                break;
            }
        }
        row_offset += chunk_idx;
        let (bs, be) = chunks[chunk_idx];
        let chunk_text = &line[bs..be];
        let within_chunk = cursor.cx.saturating_sub(bs).min(chunk_text.len());
        let vcol = visual_col_of_byte(chunk_text, within_chunk, self.tab_size);
        (row_offset, vcol)
    }

    fn cursor_screen_pos(&self, cursor: &Cursor, buffer: &Buffer, content_top: u16) -> (u16, u16) {
        let gutter = self.gutter_width(buffer.num_lines());
        if self.word_wrap {
            let cols = self.width.saturating_sub(gutter as u16).max(1) as usize;
            let (row_offset, vcol) = self.cursor_visual_pos(cursor, buffer, cols);
            let cx = (vcol + gutter) as u16;
            let cy = content_top + row_offset as u16;
            (
                cx.min(self.width.saturating_sub(1)),
                cy.min(self.height.saturating_sub(2)),
            )
        } else {
            let cx = (cursor.rx.saturating_sub(cursor.coloff) + gutter) as u16;
            let cy = content_top + cursor.cy.saturating_sub(cursor.rowoff) as u16;
            (
                cx.min(self.width.saturating_sub(1)),
                cy.min(self.height.saturating_sub(2)),
            )
        }
    }

    fn draw_tab_bar(
        &self,
        out: &mut Vec<u8>,
        tabs: &[TabInfo],
        active_tab: usize,
    ) -> io::Result<()> {
        queue!(out, MoveTo(0, 0))?;
        queue!(out, SetBackgroundColor(self.theme.tab_bar_bg))?;

        let mut col: u16 = 0;
        for (i, tab) in tabs.iter().enumerate() {
            let is_active = i == active_tab;
            let bg = if is_active {
                self.theme.tab_active_bg
            } else {
                self.theme.tab_bar_bg
            };
            let fg = if is_active {
                self.theme.tab_active_fg
            } else {
                self.theme.tab_bar_fg
            };

            let label = format!(" [{}] {} ", i + 1, tab.name);
            let star_w = usize::from(tab.modified);
            let total_w = (label.width() + star_w) as u16;

            if col + total_w > self.width {
                break;
            }

            queue!(out, SetBackgroundColor(bg))?;
            queue!(out, SetForegroundColor(fg))?;
            queue!(out, Print(&label))?;
            if tab.modified {
                queue!(out, SetForegroundColor(self.theme.tab_modified_fg))?;
                queue!(out, Print("*"))?;
            }
            col += total_w;
        }

        if col < self.width {
            queue!(out, SetBackgroundColor(self.theme.tab_bar_bg))?;
            queue!(out, SetForegroundColor(self.theme.tab_bar_fg))?;
            queue!(out, Print(" ".repeat((self.width - col) as usize)))?;
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments, clippy::similar_names)]
    fn draw_content(
        &self,
        out: &mut Vec<u8>,
        buffer: &Buffer,
        cursor: &Cursor,
        filename: &str,
        mode: Mode,
        selection: Option<&Selection>,
        search: Option<&Search>,
        syntax_spans: Option<&[Vec<Span>]>,
        content_top: u16,
        content_height: u16,
    ) -> io::Result<()> {
        let num_lines = buffer.num_lines();
        let gutter = self.gutter_width(num_lines);
        let usable_cols = self.width.saturating_sub(gutter as u16).max(1) as usize;

        let is_visual_charwise = mode == Mode::Visual && selection.is_some();
        let is_visual_block = mode == Mode::VisualBlock && selection.is_some();

        let block_vcols = if is_visual_block {
            selection.and_then(|s| compute_block_vcols(s, buffer, self.tab_size))
        } else {
            None
        };

        let (bm_x, bm_y) = if self.bracket_match && mode == Mode::Normal {
            find_bracket_match(buffer, cursor.cx, cursor.cy)
        } else {
            (usize::MAX, usize::MAX)
        };

        let search_current = search.and_then(|s| s.valid_current(buffer.version));

        let visual_lines =
            self.compute_visual_lines(buffer, cursor.rowoff, content_height as usize, usable_cols);

        for (vrow, vline) in visual_lines.iter().enumerate() {
            let screen_row = content_top + vrow as u16;
            let filerow = vline.filerow;
            let is_cursor_line = filerow == cursor.cy;

            let row_bg = if self.highlight_current_line && is_cursor_line {
                self.theme.current_line_bg
            } else {
                self.theme.bg
            };

            queue!(out, MoveTo(0, screen_row))?;
            queue!(out, SetBackgroundColor(row_bg))?;
            queue!(out, Clear(ClearType::UntilNewLine))?;

            if self.show_gutter {
                let gutter_str = if vline.byte_start == 0 {
                    format!("{:>width$} ", filerow + 1, width = gutter - 1)
                } else {
                    " ".repeat(gutter)
                };
                let (gfg, gbg) = if is_cursor_line {
                    (self.theme.gutter_active_fg, self.theme.gutter_bg)
                } else {
                    (self.theme.gutter_fg, self.theme.gutter_bg)
                };
                queue!(out, SetForegroundColor(gfg))?;
                queue!(out, SetBackgroundColor(gbg))?;
                queue!(out, Print(&gutter_str))?;
            }

            let line = buffer.line(filerow).unwrap_or("");
            let chunk_text = &line[vline.byte_start..vline.byte_end];
            let start_line_vcol = visual_col_of_byte(line, vline.byte_start, self.tab_size);
            let cells =
                build_cells_chunk(chunk_text, self.tab_size, vline.byte_start, start_line_vcol);

            let line_spans: &[Span] = syntax_spans
                .and_then(|s| s.get(filerow))
                .map_or(&[][..], Vec::as_slice);

            let search_matches: Vec<(usize, usize)> =
                search.map(|s| s.matches_in_line(line)).unwrap_or_default();

            let coloff = if self.word_wrap { 0 } else { cursor.coloff };
            let colend = coloff + usable_cols;

            let mut vcol = 0usize;
            let mut last_fg: Option<Color> = None;
            let mut last_bg: Option<Color> = None;

            for cell in &cells {
                let cell_start = vcol;
                let cell_end = vcol + cell.width;
                vcol = cell_end;

                if cell_end <= coloff {
                    continue;
                }
                if cell_start >= colend {
                    break;
                }

                let byte_idx = cell.byte_idx;

                let mut bg = row_bg;
                let mut fg: Option<Color> = None;

                if is_visual_charwise {
                    if let Some(sel) = selection {
                        if sel.contains(byte_idx, filerow) {
                            bg = self.theme.selection_bg;
                            fg = Some(self.theme.selection_fg);
                        }
                    }
                } else if is_visual_block {
                    if let Some((v1, v2, y1, y2)) = block_vcols {
                        if filerow >= y1 && filerow <= y2 && cell_end > v1 && cell_start <= v2 {
                            bg = self.theme.block_selection_bg;
                            fg = Some(self.theme.block_selection_fg);
                        }
                    }
                }

                let mut search_highlighted = false;
                if let Some((cy, cs, ce)) = search_current {
                    if filerow == cy && byte_idx >= cs && byte_idx < ce {
                        bg = self.theme.search_current_bg;
                        fg = Some(self.theme.search_current_fg);
                        search_highlighted = true;
                    }
                }
                if !search_highlighted && !search_matches.is_empty() {
                    for (ms, me) in &search_matches {
                        if byte_idx >= *ms && byte_idx < *me {
                            bg = self.theme.search_bg;
                            fg = Some(self.theme.search_fg);
                            break;
                        }
                    }
                }

                if bm_x != usize::MAX {
                    let is_bracket = (filerow == bm_y && byte_idx == bm_x)
                        || (filerow == cursor.cy && byte_idx == cursor.cx);
                    if is_bracket {
                        bg = self.theme.bracket_match_bg;
                        fg = Some(self.theme.bracket_match_fg);
                    }
                }

                let token_kind = if fg.is_none() && !line_spans.is_empty() {
                    line_spans
                        .iter()
                        .find(|sp| byte_idx >= sp.start && byte_idx < sp.end)
                        .map_or(TokenKind::Normal, |sp| sp.kind)
                } else {
                    TokenKind::Normal
                };

                let final_fg = fg.unwrap_or_else(|| self.kind_color(token_kind));

                let content = if self.show_whitespace && fg.is_none() {
                    if cell.is_tab {
                        let mut s = String::from("→");
                        for _ in 1..cell.width {
                            s.push(' ');
                        }
                        s
                    } else if cell.content == " " {
                        "·".to_string()
                    } else {
                        cell.content.clone()
                    }
                } else {
                    cell.content.clone()
                };

                if last_bg != Some(bg) {
                    queue!(out, SetBackgroundColor(bg))?;
                    last_bg = Some(bg);
                }
                if last_fg != Some(final_fg) {
                    queue!(out, SetForegroundColor(final_fg))?;
                    last_fg = Some(final_fg);
                }

                if cell_start >= coloff && cell_end <= colend {
                    queue!(out, Print(&content))?;
                } else {
                    let visible_start = cell_start.max(coloff);
                    let visible_end = cell_end.min(colend);
                    let count = visible_end - visible_start;
                    if count > 0 {
                        queue!(out, Print(" ".repeat(count)))?;
                    }
                }
            }

            let total_vcol: usize = cells.iter().map(|c| c.width).sum();
            if !self.word_wrap && total_vcol > colend && usable_cols > 1 {
                queue!(
                    out,
                    MoveTo(gutter as u16 + (usable_cols - 1) as u16, screen_row)
                )?;
                queue!(out, SetBackgroundColor(self.theme.bg))?;
                queue!(out, SetForegroundColor(self.theme.hint))?;
                queue!(out, Print(">"))?;
            }

            queue!(out, ResetColor)?;
        }

        let first_empty_row = visual_lines.len() as u16;
        for row in first_empty_row..content_height {
            let screen_row = content_top + row;
            queue!(out, MoveTo(0, screen_row))?;
            queue!(out, SetBackgroundColor(self.theme.bg))?;
            queue!(out, Clear(ClearType::UntilNewLine))?;
            if self.show_gutter {
                queue!(out, SetForegroundColor(self.theme.comment))?;
                queue!(out, Print(" ".repeat(gutter)))?;
            }
            let is_welcome = num_lines == 1
                && buffer.line(0).unwrap_or("").is_empty()
                && filename.is_empty()
                && row == content_height / 3;
            if is_welcome {
                let welcome = format!("{} v{}", version::NAME, version::VERSION);
                let wlen = welcome.width();
                let pad = usable_cols.saturating_sub(wlen) / 2;
                queue!(out, SetForegroundColor(self.theme.comment))?;
                queue!(out, Print("~"))?;
                if pad > 0 {
                    queue!(out, SetForegroundColor(self.theme.fg))?;
                    queue!(out, Print(" ".repeat(pad)))?;
                    queue!(out, Print(&welcome))?;
                }
            } else {
                queue!(out, SetForegroundColor(self.theme.comment))?;
                queue!(out, Print("~"))?;
            }
            queue!(out, ResetColor)?;
        }

        Ok(())
    }

    fn kind_color(&self, kind: TokenKind) -> Color {
        match kind {
            TokenKind::Normal => self.theme.fg,
            TokenKind::Keyword => self.theme.keyword,
            TokenKind::Type => self.theme.type_,
            TokenKind::Number => self.theme.number,
            TokenKind::String => self.theme.string,
            TokenKind::Comment => self.theme.comment,
            TokenKind::Operator => self.theme.operator,
            TokenKind::Function => self.theme.function,
            TokenKind::Constant => self.theme.constant,
            TokenKind::Punctuation => self.theme.punctuation,
        }
    }

    fn draw_status(
        &self,
        out: &mut Vec<u8>,
        buffer: &Buffer,
        cursor: &Cursor,
        filename: &str,
        mode: Mode,
        row: u16,
    ) -> io::Result<()> {
        let (bg, fg) = match mode {
            Mode::Normal => (self.theme.status_normal_bg, self.theme.status_normal_fg),
            Mode::Insert | Mode::Search => {
                (self.theme.status_search_bg, self.theme.status_search_fg)
            }
            Mode::Visual | Mode::VisualBlock => {
                (self.theme.status_visual_bg, self.theme.status_visual_fg)
            }
            Mode::Command | Mode::Input => {
                (self.theme.status_command_bg, self.theme.status_command_fg)
            }
            Mode::Menu => (self.theme.status_menu_bg, self.theme.status_menu_fg),
        };

        queue!(out, MoveTo(0, row))?;
        queue!(out, SetBackgroundColor(bg))?;
        queue!(out, SetForegroundColor(fg))?;

        let w = self.width as usize;
        let name = display_name(filename);
        let dirty = if buffer.dirty { "*" } else { "" };
        let left = format!(
            " [{}] {}{}  {}L",
            mode.label(),
            name,
            dirty,
            buffer.num_lines()
        );
        let right = format!(" {}:{} ", cursor.cy + 1, cursor.rx + 1);

        let left_w = left.width();
        let right_w = right.width();

        if left_w + right_w < w {
            let pad = w - left_w - right_w;
            queue!(out, Print(&left))?;
            queue!(out, Print(" ".repeat(pad)))?;
            queue!(out, Print(&right))?;
        } else {
            let truncated = truncate_to_width(&left, w.saturating_sub(right_w));
            let tw = truncated.width();
            queue!(out, Print(&truncated))?;
            if tw + right_w <= w {
                queue!(out, Print(" ".repeat(w - tw - right_w)))?;
                queue!(out, Print(&right))?;
            }
        }
        queue!(out, ResetColor)?;
        Ok(())
    }

    fn draw_message(&self, out: &mut Vec<u8>, status: &str, row: u16) -> io::Result<()> {
        queue!(out, MoveTo(0, row))?;
        queue!(out, SetBackgroundColor(self.theme.message_bg))?;
        queue!(out, SetForegroundColor(self.theme.message_fg))?;

        let w = self.width as usize;
        let shown = truncate_to_width(status, w);
        queue!(out, Print(&shown))?;
        let pad = w.saturating_sub(shown.width());
        if pad > 0 {
            queue!(out, Print(" ".repeat(pad)))?;
        }
        queue!(out, ResetColor)?;
        Ok(())
    }

    fn draw_menu(
        &self,
        out: &mut Vec<u8>,
        menu: &MenuState,
        content_top: u16,
        content_height: u16,
    ) -> io::Result<()> {
        let longest_item = menu.items.iter().map(|s| s.width()).max().unwrap_or(0);
        let title_w = menu.title.width() + 2;
        let footer_w = menu.footer.width() + 3;
        let content_w = longest_item.max(title_w).max(footer_w) + 5;
        let max_width = (self.width as usize).saturating_sub(4);
        let width = content_w.min(max_width).max(20) as u16;

        let max_items = (content_height as usize).saturating_sub(4).max(1);
        let shown_items = menu.items.len().min(max_items);

        let mut view_offset = 0usize;
        if menu.selected >= shown_items {
            view_offset = menu.selected - shown_items + 1;
        }

        let height = (shown_items + 4) as u16;
        let x = self.width.saturating_sub(width) / 2;
        let y = content_top + content_height.saturating_sub(height) / 2;

        queue!(out, MoveTo(x, y))?;
        queue!(out, SetBackgroundColor(self.theme.menu_bg))?;
        queue!(out, SetForegroundColor(self.theme.menu_fg))?;

        let title_pad = (width as usize).saturating_sub(menu.title.width() + 2);
        let title_line = format!(" {} {}", menu.title, " ".repeat(title_pad));
        queue!(out, Print(&title_line))?;

        for i in 0..shown_items {
            let item_idx = view_offset + i;
            if item_idx >= menu.items.len() {
                break;
            }
            queue!(out, MoveTo(x, y + 1 + i as u16))?;
            let item = &menu.items[item_idx];
            if item_idx == menu.selected {
                queue!(out, SetBackgroundColor(self.theme.menu_selected_bg))?;
                queue!(out, SetForegroundColor(self.theme.menu_selected_fg))?;
                let text = format!(" > {}", item);
                let line = pad_or_truncate(&text, width as usize);
                queue!(out, Print(&line))?;
                queue!(out, SetBackgroundColor(self.theme.menu_bg))?;
                queue!(out, SetForegroundColor(self.theme.menu_fg))?;
            } else {
                let text = format!("   {}", item);
                let line = pad_or_truncate(&text, width as usize);
                queue!(out, Print(&line))?;
            }
        }

        let has_above = view_offset > 0;
        let has_below = view_offset + shown_items < menu.items.len();
        let indicator = match (has_above, has_below) {
            (true, true) => "▲▼ ",
            (true, false) => "▲ ",
            (false, true) => "▼ ",
            (false, false) => "",
        };
        let footer_text = format!("{}{}", indicator, menu.footer);

        queue!(out, MoveTo(x, y + height - 1))?;
        let footer = pad_or_truncate(&footer_text, width as usize);
        queue!(out, Print(&footer))?;
        queue!(out, ResetColor)?;
        Ok(())
    }
}

fn display_name(filename: &str) -> String {
    if filename.is_empty() {
        return "[No Name]".into();
    }
    let path = std::path::Path::new(filename);
    let Some(name) = path.file_name() else {
        return filename.to_string();
    };
    let name_str = name.to_string_lossy();
    if name_str.len() < 20 {
        if let Some(parent) = path.parent() {
            if let Some(parent_name) = parent.file_name() {
                if !parent_name.is_empty() {
                    return format!("{}/{}", parent_name.to_string_lossy(), name_str);
                }
            }
        }
    }
    name_str.to_string()
}

fn build_cells_chunk(
    line: &str,
    tab_size: usize,
    base_offset: usize,
    start_line_vcol: usize,
) -> Vec<Cell> {
    let mut cells = Vec::with_capacity(line.len());
    let mut vcol = 0usize;
    let mut line_vcol = start_line_vcol;
    let bytes = line.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\t' {
            let w = tab_size.saturating_sub(line_vcol % tab_size).max(1);
            cells.push(Cell {
                content: " ".repeat(w),
                byte_idx: base_offset + i,
                width: w,
                is_tab: true,
            });
            vcol += w;
            line_vcol += w;
            i += 1;
        } else if b < 0x80 {
            let ch = b as char;
            let w = ch.width().unwrap_or(1).max(1);
            cells.push(Cell {
                content: ch.to_string(),
                byte_idx: base_offset + i,
                width: w,
                is_tab: false,
            });
            vcol += w;
            line_vcol += w;
            i += 1;
        } else {
            let start = i;
            let mut end = i + 1;
            while end <= line.len() && !line.is_char_boundary(end) {
                end += 1;
            }
            if end > line.len() {
                end = line.len();
            }
            let ch = line[start..end].chars().next().unwrap_or('\0');
            i = end;
            let w = ch.width().unwrap_or(0);
            if w == 0 && !cells.is_empty() {
                cells
                    .last_mut()
                    .unwrap()
                    .content
                    .push_str(&line[start..end]);
            } else {
                cells.push(Cell {
                    content: line[start..end].to_string(),
                    byte_idx: base_offset + start,
                    width: w.max(1),
                    is_tab: false,
                });
                vcol += w.max(1);
                line_vcol += w.max(1);
            }
        }
    }

    let _ = vcol;
    cells
}

fn wrap_line_to_chunks(line: &str, width: usize, tab_size: usize) -> Vec<(usize, usize)> {
    if width == 0 || line.is_empty() {
        return vec![(0, line.len())];
    }
    let mut chunks: Vec<(usize, usize)> = Vec::new();
    let mut start = 0usize;
    let mut vcol = 0usize;
    let mut last_space_end: Option<usize> = None;
    let mut i = 0usize;

    for ch in line.chars() {
        let ch_len = ch.len_utf8();
        let cw = if ch == '\t' {
            tab_size.saturating_sub(vcol % tab_size).max(1)
        } else {
            ch.width().unwrap_or(1).max(1)
        };

        if vcol + cw > width {
            let break_at = match last_space_end {
                Some(sp) if sp > start + 1 => sp,
                _ => i,
            };
            if break_at > start {
                chunks.push((start, break_at));
                start = break_at;
            } else if i > start {
                chunks.push((start, i));
                start = i;
            } else {
                chunks.push((start, i + ch_len));
                start = i + ch_len;
                vcol = 0;
                last_space_end = None;
                i += ch_len;
                continue;
            }
            vcol = 0;
            for ch2 in line[start..i].chars() {
                let cw2 = if ch2 == '\t' {
                    tab_size.saturating_sub(vcol % tab_size).max(1)
                } else {
                    ch2.width().unwrap_or(1).max(1)
                };
                vcol += cw2;
            }
            last_space_end = None;
            if vcol + cw > width {
                chunks.push((start, i + ch_len));
                start = i + ch_len;
                vcol = 0;
                i += ch_len;
                continue;
            }
        }

        vcol += cw;
        i += ch_len;
        if ch == ' ' {
            last_space_end = Some(i);
        }
    }

    if start < line.len() || chunks.is_empty() {
        chunks.push((start, line.len()));
    }

    chunks
}

fn visual_col_of_byte(line: &str, byte_col: usize, tab_size: usize) -> usize {
    let mut vcol = 0usize;
    let mut byte = 0usize;
    for ch in line.chars() {
        if byte >= byte_col {
            break;
        }
        if ch == '\t' {
            vcol += tab_size - (vcol % tab_size);
        } else {
            vcol += ch.width().unwrap_or(0);
        }
        byte += ch.len_utf8();
    }
    vcol
}

#[allow(clippy::similar_names)]
fn compute_block_vcols(
    sel: &Selection,
    buffer: &Buffer,
    tab_size: usize,
) -> Option<(usize, usize, usize, usize)> {
    let line_sy = buffer.line(sel.start_y).unwrap_or("");
    let line_ey = buffer.line(sel.end_y).unwrap_or("");
    let v1 = visual_col_of_byte(line_sy, sel.start_x, tab_size);
    let v2 = visual_col_of_byte(line_ey, sel.end_x, tab_size);
    let (y1, y2) = if sel.start_y <= sel.end_y {
        (sel.start_y, sel.end_y)
    } else {
        (sel.end_y, sel.start_y)
    };
    let (a, b) = if v1 <= v2 { (v1, v2) } else { (v2, v1) };
    Some((a, b, y1, y2))
}

fn floor_char_boundary(s: &str, mut i: usize) -> usize {
    if i > s.len() {
        return s.len();
    }
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

fn truncate_to_width(s: &str, max: usize) -> String {
    let mut acc = String::new();
    let mut w = 0;
    for ch in s.chars() {
        let cw = ch.width().unwrap_or(0);
        if w + cw > max {
            break;
        }
        acc.push(ch);
        w += cw;
    }
    acc
}

fn pad_or_truncate(s: &str, width: usize) -> String {
    let mut t = truncate_to_width(s, width);
    let w = t.width();
    if w < width {
        t.push_str(&" ".repeat(width - w));
    }
    t
}

fn next_pos(buffer: &Buffer, y: usize, x: usize) -> Option<(usize, usize)> {
    let cur_len = buffer.line(y).map_or(0, str::len);
    if x + 1 < cur_len {
        return Some((y, x + 1));
    }
    let num = buffer.num_lines();
    let mut ny = y + 1;
    while ny < num {
        let len = buffer.line(ny).map_or(0, str::len);
        if len > 0 {
            return Some((ny, 0));
        }
        ny += 1;
    }
    None
}

fn prev_pos(buffer: &Buffer, y: usize, x: usize) -> Option<(usize, usize)> {
    if x > 0 {
        return Some((y, x - 1));
    }
    if y == 0 {
        return None;
    }
    let mut py = y - 1;
    loop {
        let len = buffer.line(py).map_or(0, str::len);
        if len > 0 {
            return Some((py, len - 1));
        }
        if py == 0 {
            return None;
        }
        py -= 1;
    }
}

fn find_bracket_match(buffer: &Buffer, cx: usize, cy: usize) -> (usize, usize) {
    let Some(line) = buffer.line(cy) else {
        return (usize::MAX, usize::MAX);
    };
    let bytes = line.as_bytes();
    if cx >= bytes.len() {
        return (usize::MAX, usize::MAX);
    }
    let c = bytes[cx];
    let (open_char, close_char, dir): (u8, u8, isize) = match c {
        b'{' => (b'{', b'}', 1),
        b'}' => (b'}', b'{', -1),
        b'[' => (b'[', b']', 1),
        b']' => (b']', b'[', -1),
        b'(' => (b'(', b')', 1),
        b')' => (b')', b'(', -1),
        _ => return (usize::MAX, usize::MAX),
    };

    let mut depth = 0usize;
    let mut pos = if dir == 1 {
        next_pos(buffer, cy, cx)
    } else {
        prev_pos(buffer, cy, cx)
    };

    while let Some((y, x)) = pos {
        let l = buffer.line(y).unwrap_or("");
        if let Some(&bx) = l.as_bytes().get(x) {
            if bx == open_char {
                depth += 1;
            } else if bx == close_char {
                if depth == 0 {
                    return (x, y);
                }
                depth -= 1;
            }
        }
        pos = if dir == 1 {
            next_pos(buffer, y, x)
        } else {
            prev_pos(buffer, y, x)
        };
    }
    (usize::MAX, usize::MAX)
}
