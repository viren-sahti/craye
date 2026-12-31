use unicode_width::UnicodeWidthChar;

use crate::error::Result;

use super::Editor;

pub(crate) fn byte_for_vcol(line: &str, target: usize, tab_size: usize) -> usize {
    let mut vcol = 0usize;
    let mut byte = 0usize;
    for ch in line.chars() {
        if vcol >= target {
            break;
        }
        let cw = if ch == '\t' {
            tab_size.saturating_sub(vcol % tab_size).max(1)
        } else {
            ch.width().unwrap_or(1).max(1)
        };
        vcol += cw;
        byte += ch.len_utf8();
    }
    byte
}

pub(crate) fn visual_col_of_byte(line: &str, byte_col: usize, tab_size: usize) -> usize {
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

impl Editor {
    pub(crate) fn move_left(&mut self) -> Result<()> {
        let tab = self.tab_mut();
        let line = tab.buffer.line(tab.cursor.cy).unwrap_or("");
        if tab.cursor.cx > 0 {
            let mut cx = tab.cursor.cx - 1;
            while cx > 0 && !line.is_char_boundary(cx) {
                cx -= 1;
            }
            tab.cursor.cx = cx;
        } else if tab.cursor.cy > 0 {
            tab.cursor.cy -= 1;
            tab.cursor.cx = tab.buffer.line_len(tab.cursor.cy);
        }
        tab.preferred_col = None;
        self.sync_selection();
        Ok(())
    }

    pub(crate) fn move_right(&mut self) -> Result<()> {
        let tab = self.tab_mut();
        let line = tab.buffer.line(tab.cursor.cy).unwrap_or("");
        if tab.cursor.cx < line.len() {
            let mut cx = tab.cursor.cx + 1;
            while cx < line.len() && !line.is_char_boundary(cx) {
                cx += 1;
            }
            tab.cursor.cx = cx;
        } else if tab.cursor.cy + 1 < tab.buffer.num_lines() {
            tab.cursor.cy += 1;
            tab.cursor.cx = 0;
        }
        tab.preferred_col = None;
        self.sync_selection();
        Ok(())
    }

    pub(crate) fn move_up(&mut self) -> Result<()> {
        let tab_size = self.screen.tab_size;
        let tab = self.tab_mut();
        if tab.preferred_col.is_none() {
            let line = tab.buffer.line(tab.cursor.cy).unwrap_or("");
            tab.preferred_col = Some(visual_col_of_byte(line, tab.cursor.cx, tab_size));
        }
        if tab.cursor.cy > 0 {
            tab.cursor.cy -= 1;
            let target = tab.preferred_col.unwrap_or(0);
            let line = tab.buffer.line(tab.cursor.cy).unwrap_or("");
            tab.cursor.cx = byte_for_vcol(line, target, tab_size);
        }
        self.sync_selection();
        Ok(())
    }

    pub(crate) fn move_down(&mut self) -> Result<()> {
        let tab_size = self.screen.tab_size;
        let tab = self.tab_mut();
        if tab.preferred_col.is_none() {
            let line = tab.buffer.line(tab.cursor.cy).unwrap_or("");
            tab.preferred_col = Some(visual_col_of_byte(line, tab.cursor.cx, tab_size));
        }
        if tab.cursor.cy + 1 < tab.buffer.num_lines() {
            tab.cursor.cy += 1;
            let target = tab.preferred_col.unwrap_or(0);
            let line = tab.buffer.line(tab.cursor.cy).unwrap_or("");
            tab.cursor.cx = byte_for_vcol(line, target, tab_size);
        }
        self.sync_selection();
        Ok(())
    }

    pub(crate) fn move_word_forward(&mut self) -> Result<()> {
        let (x, y) = {
            let tab = self.tab();
            tab.buffer.word_forward(tab.cursor.cx, tab.cursor.cy)
        };
        let tab = self.tab_mut();
        tab.cursor.cx = x;
        tab.cursor.cy = y;
        tab.preferred_col = None;
        self.sync_selection();
        Ok(())
    }

    pub(crate) fn move_word_backward(&mut self) -> Result<()> {
        let (x, y) = {
            let tab = self.tab();
            tab.buffer.word_backward(tab.cursor.cx, tab.cursor.cy)
        };
        let tab = self.tab_mut();
        tab.cursor.cx = x;
        tab.cursor.cy = y;
        tab.preferred_col = None;
        self.sync_selection();
        Ok(())
    }

    pub(crate) fn move_word_end(&mut self) -> Result<()> {
        let (x, y) = {
            let tab = self.tab();
            tab.buffer.word_end(tab.cursor.cx, tab.cursor.cy)
        };
        let tab = self.tab_mut();
        tab.cursor.cx = x;
        tab.cursor.cy = y;
        tab.preferred_col = None;
        self.sync_selection();
        Ok(())
    }

    pub(crate) fn move_home(&mut self) -> Result<()> {
        let tab = self.tab_mut();
        tab.cursor.cx = 0;
        tab.preferred_col = None;
        self.sync_selection();
        Ok(())
    }

    pub(crate) fn move_end(&mut self) -> Result<()> {
        let len = self.tab().buffer.line_len(self.tab().cursor.cy);
        let tab = self.tab_mut();
        tab.cursor.cx = len;
        tab.preferred_col = None;
        self.sync_selection();
        Ok(())
    }

    pub(crate) fn move_top(&mut self) -> Result<()> {
        let tab = self.tab_mut();
        tab.cursor.cy = 0;
        tab.cursor.cx = 0;
        tab.preferred_col = None;
        self.sync_selection();
        Ok(())
    }

    pub(crate) fn move_bottom(&mut self) -> Result<()> {
        let num = self.tab().buffer.num_lines();
        let tab = self.tab_mut();
        tab.cursor.cy = num.saturating_sub(1);
        tab.cursor.cx = 0;
        tab.preferred_col = None;
        self.sync_selection();
        Ok(())
    }

    pub(crate) fn move_first_non_blank(&mut self) -> Result<()> {
        let tab = self.tab_mut();
        let line = tab.buffer.line(tab.cursor.cy).unwrap_or("");
        let cx = line
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .map(|c| c.len_utf8())
            .sum();
        tab.cursor.cx = cx;
        tab.preferred_col = None;
        self.sync_selection();
        Ok(())
    }

    pub(crate) fn move_page_up(&mut self) -> Result<()> {
        let page = self.screen.height.saturating_sub(3) as usize;
        let tab = self.tab_mut();
        tab.cursor.cy = tab.cursor.cy.saturating_sub(page);
        let len = tab.buffer.line_len(tab.cursor.cy);
        if tab.cursor.cx > len {
            tab.cursor.cx = len;
        }
        tab.preferred_col = None;
        self.sync_selection();
        Ok(())
    }

    pub(crate) fn move_page_down(&mut self) -> Result<()> {
        let page = self.screen.height.saturating_sub(3) as usize;
        let tab = self.tab_mut();
        let last = tab.buffer.num_lines().saturating_sub(1);
        tab.cursor.cy = (tab.cursor.cy + page).min(last);
        let len = tab.buffer.line_len(tab.cursor.cy);
        if tab.cursor.cx > len {
            tab.cursor.cx = len;
        }
        tab.preferred_col = None;
        self.sync_selection();
        Ok(())
    }
}
