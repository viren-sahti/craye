use crate::error::Result;

use super::Editor;

impl Editor {
    pub(crate) fn block_range(&self) -> (usize, usize) {
        if let Some(sel) = self.selection.as_ref() {
            let (_, sy, _, ey) = sel.ordered();
            return (sy, ey);
        }
        let cy = self.tab().cursor.cy;
        (cy, cy)
    }

    pub(crate) fn block_range_sort(&self) -> (usize, usize) {
        if let Some(sel) = self.selection.as_ref() {
            let (_, sy, _, ey) = sel.ordered();
            return (sy, ey);
        }
        let num = self.tab().buffer.num_lines();
        if num == 0 {
            (0, 0)
        } else {
            (0, num - 1)
        }
    }

    pub(crate) fn do_upper(&mut self) -> Result<()> {
        let (sy, ey) = self.block_range();
        let cursor = (self.tab().cursor.cx, self.tab().cursor.cy);
        let (cx, cy) = self.tab_mut().buffer.upper_case(sy, ey, cursor)?;
        self.tab_mut().cursor.cx = cx;
        self.tab_mut().cursor.cy = cy;
        self.cancel_visual();
        self.status = format!("Uppercased {} line(s)", ey - sy + 1);
        Ok(())
    }

    pub(crate) fn do_lower(&mut self) -> Result<()> {
        let (sy, ey) = self.block_range();
        let cursor = (self.tab().cursor.cx, self.tab().cursor.cy);
        let (cx, cy) = self.tab_mut().buffer.lower_case(sy, ey, cursor)?;
        self.tab_mut().cursor.cx = cx;
        self.tab_mut().cursor.cy = cy;
        self.cancel_visual();
        self.status = format!("Lowercased {} line(s)", ey - sy + 1);
        Ok(())
    }

    pub(crate) fn do_trim(&mut self) -> Result<()> {
        let (sy, ey) = self.block_range();
        let cursor = (self.tab().cursor.cx, self.tab().cursor.cy);
        let (cx, cy) = self.tab_mut().buffer.trim_spaces(sy, ey, cursor)?;
        self.tab_mut().cursor.cx = cx;
        self.tab_mut().cursor.cy = cy;
        self.cancel_visual();
        self.status = format!("Trimmed {} line(s)", ey - sy + 1);
        Ok(())
    }

    pub(crate) fn do_sort(&mut self) -> Result<()> {
        let (sy, ey) = self.block_range_sort();
        let cursor = (self.tab().cursor.cx, self.tab().cursor.cy);
        let (cx, cy) = self.tab_mut().buffer.sort_lines(sy, ey, cursor)?;
        self.tab_mut().cursor.cx = cx;
        self.tab_mut().cursor.cy = cy;
        self.cancel_visual();
        self.status = format!("Sorted {} line(s)", ey - sy + 1);
        Ok(())
    }

    pub(crate) fn do_reverse(&mut self) -> Result<()> {
        let (sy, ey) = self.block_range_sort();
        let cursor = (self.tab().cursor.cx, self.tab().cursor.cy);
        let (cx, cy) = self.tab_mut().buffer.reverse_lines(sy, ey, cursor)?;
        self.tab_mut().cursor.cx = cx;
        self.tab_mut().cursor.cy = cy;
        self.cancel_visual();
        self.status = format!("Reversed {} line(s)", ey - sy + 1);
        Ok(())
    }

    pub(crate) fn do_strip(&mut self) -> Result<()> {
        let (sy, ey) = self.block_range();
        let filename = self.tab().filename.clone();
        let cursor = (self.tab().cursor.cx, self.tab().cursor.cy);
        let (cx, cy) = self
            .tab_mut()
            .buffer
            .strip_comments(sy, ey, &filename, cursor)?;
        self.tab_mut().cursor.cx = cx;
        self.tab_mut().cursor.cy = cy;
        self.cancel_visual();
        self.status = format!("Stripped {} line(s)", ey - sy + 1);
        Ok(())
    }

    pub(crate) fn do_indent(&mut self) -> Result<()> {
        let (sy, ey) = self.block_range();
        let tab_size = self.screen.tab_size;
        let use_tabs = self.config.use_tabs;
        let cursor = (self.tab().cursor.cx, self.tab().cursor.cy);
        let (cx, cy) = self
            .tab_mut()
            .buffer
            .indent_lines(sy, ey, tab_size, use_tabs, cursor)?;
        self.tab_mut().cursor.cx = cx;
        self.tab_mut().cursor.cy = cy;
        if self.mode.is_visual() {
            self.sync_selection();
        }
        self.status = format!("Indented {} line(s)", ey - sy + 1);
        Ok(())
    }

    pub(crate) fn do_unindent(&mut self) -> Result<()> {
        let (sy, ey) = self.block_range();
        let tab_size = self.screen.tab_size;
        let cursor = (self.tab().cursor.cx, self.tab().cursor.cy);
        let (cx, cy) = self
            .tab_mut()
            .buffer
            .unindent_lines(sy, ey, tab_size, cursor)?;
        self.tab_mut().cursor.cx = cx;
        self.tab_mut().cursor.cy = cy;
        if self.mode.is_visual() {
            self.sync_selection();
        }
        self.status = format!("Unindented {} line(s)", ey - sy + 1);
        Ok(())
    }

    pub(crate) fn do_comment(&mut self) -> Result<()> {
        let (sy, ey) = self.block_range();
        let filename = self.tab().filename.clone();
        let cursor = (self.tab().cursor.cx, self.tab().cursor.cy);
        let (cx, cy) = self
            .tab_mut()
            .buffer
            .toggle_comment(sy, ey, &filename, cursor)?;
        self.tab_mut().cursor.cx = cx;
        self.tab_mut().cursor.cy = cy;
        self.cancel_visual();
        self.status = format!("Toggled comment on {} line(s)", ey - sy + 1);
        Ok(())
    }

    pub(crate) fn do_expand_tabs(&mut self) -> Result<()> {
        let tab_size = self.screen.tab_size;
        let cursor = (self.tab().cursor.cx, self.tab().cursor.cy);
        self.tab_mut().buffer.expand_tabs_all(tab_size, cursor)?;
        self.status = "Expanded tabs".into();
        Ok(())
    }

    pub(crate) fn do_retab(&mut self) -> Result<()> {
        let tab_size = self.screen.tab_size;
        let use_tabs = self.config.use_tabs;
        let cursor = (self.tab().cursor.cx, self.tab().cursor.cy);
        self.tab_mut()
            .buffer
            .retab_all(tab_size, use_tabs, cursor)?;
        self.status = "Retabbed".into();
        Ok(())
    }
}
