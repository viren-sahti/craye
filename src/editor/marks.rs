use crossterm::event::{KeyCode, KeyEvent};

use crate::error::Result;
use crate::marks::Mark;

use super::{Editor, PendingMark};

impl Editor {
    pub(crate) fn handle_pending_mark(&mut self, key: KeyEvent) -> Result<()> {
        let op = self.pending_mark.take();
        match (op, key.code) {
            (_, KeyCode::Esc) => Ok(()),
            (Some(PendingMark::Set), KeyCode::Char(c)) if c.is_ascii_alphabetic() => {
                self.set_mark(c);
                Ok(())
            }
            (Some(PendingMark::Goto), KeyCode::Char(c)) if c.is_ascii_alphabetic() => {
                self.goto_mark(c);
                Ok(())
            }
            _ => {
                self.status = "Invalid mark name".into();
                Ok(())
            }
        }
    }

    pub(crate) fn set_mark(&mut self, name: char) {
        let tab = self.tab();
        let mark = Mark {
            file: tab.filename.clone(),
            line: tab.cursor.cy,
            col: tab.cursor.cx,
        };
        self.marks.set(name, mark);
        self.status = format!("Mark '{}' set", name);
    }

    pub(crate) fn goto_mark(&mut self, name: char) {
        let Some(mark) = self.marks.get(name).cloned() else {
            self.status = format!("Mark '{}' not set", name);
            return;
        };
        if mark.file != self.tab().filename && !mark.file.is_empty() {
            if let Err(e) = self.open_file(&mark.file) {
                self.status = format!("Could not open '{}': {}", mark.file, e);
                return;
            }
        }
        let tab = self.tab_mut();
        tab.cursor.cy = mark.line.min(tab.buffer.num_lines().saturating_sub(1));
        tab.cursor.cx = mark.col.min(tab.buffer.line_len(tab.cursor.cy));
        self.status = format!("Jumped to mark '{}'", name);
    }

    pub(crate) fn do_delete_mark(&mut self, name: char) {
        self.marks.remove(name);
        self.status = format!("Mark '{}' deleted", name);
    }
}
