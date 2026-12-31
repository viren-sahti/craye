use super::movement::{byte_for_vcol, visual_col_of_byte};
use super::Editor;

impl Editor {
    pub(crate) fn get_selection_text(&self) -> Option<String> {
        let sel = self.selection.as_ref()?;
        let tab = self.tab();
        let (sx, sy, ex, ey) = sel.ordered();
        if sy == ey {
            let line = tab.buffer.line(sy)?;
            let sx = sx.min(line.len());
            let ex = ex.min(line.len());
            if sx <= ex {
                Some(line[sx..ex].to_string())
            } else {
                None
            }
        } else {
            let mut out = String::new();
            let first = tab.buffer.line(sy).unwrap_or("");
            let sx = sx.min(first.len());
            out.push_str(&first[sx..]);
            for y in (sy + 1)..ey {
                out.push('\n');
                out.push_str(tab.buffer.line(y).unwrap_or(""));
            }
            out.push('\n');
            let last = tab.buffer.line(ey).unwrap_or("");
            let ex = ex.min(last.len());
            out.push_str(&last[..ex]);
            Some(out)
        }
    }

    pub(crate) fn get_block_selection_lines(&self) -> Vec<String> {
        let Some(sel) = self.selection.as_ref() else {
            return Vec::new();
        };
        let tab_size = self.screen.tab_size;
        let tab = self.tab();
        let (sx, sy, ex, ey) = sel.ordered();
        let (y1, y2) = (sy.min(ey), sy.max(ey));
        let v1 = visual_col_of_byte(tab.buffer.line(sy).unwrap_or(""), sx, tab_size);
        let v2 = visual_col_of_byte(tab.buffer.line(ey).unwrap_or(""), ex, tab_size);
        let (a, b) = if v1 <= v2 { (v1, v2) } else { (v2, v1) };

        let mut out = Vec::new();
        for y in y1..=y2 {
            let line = tab.buffer.line(y).unwrap_or("");
            let byte_start = byte_for_vcol(line, a, tab_size);
            let byte_end = byte_for_vcol(line, b + 1, tab_size);
            let bs = byte_start.min(line.len());
            let be = byte_end.min(line.len());
            if bs < be {
                out.push(line[bs..be].to_string());
            } else {
                out.push(String::new());
            }
        }
        out
    }
}
