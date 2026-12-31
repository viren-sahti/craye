use crate::error::Result;
use crate::marks::Mark;
use crate::mode::Mode;
use crate::plugin::{PluginAction, PluginState};
use crate::registers::Register;
use crate::screen::Selection;

use super::Editor;

impl Editor {
    pub(crate) fn current_plugin_state(&self) -> PluginState {
        let tab = self.tab();
        PluginState {
            filename: tab.filename.clone(),
            lines: tab.buffer.lines.clone(),
            cursor_x: tab.cursor.cx,
            cursor_y: tab.cursor.cy,
            selection: self.selection.as_ref().map(|s| s.ordered()),
            mode: self.mode.label().to_lowercase(),
            unnamed_register: self.registers.get_unnamed().map(|r| r.as_string()),
            named_registers: self
                .registers
                .list()
                .into_iter()
                .map(|(c, r)| (c, r.as_string()))
                .collect(),
            marks: self
                .marks
                .list_local(&tab.filename)
                .into_iter()
                .map(|(c, m)| (c, m.line, m.col))
                .collect(),
            has_unsaved: self.any_dirty(),
            num_tabs: self.tabs.len(),
            active_tab: self.active_tab,
        }
    }

    pub(crate) fn fire_event(&mut self, event: &str, arg: &str) {
        if !self.config.plugins_enabled {
            return;
        }
        let state = self.current_plugin_state();
        self.plugins.set_state(state);
        self.plugins.fire_event(event, arg);
        if let Err(e) = self.drain_plugin_actions() {
            self.status = format!("plugin error: {}", e);
        }
    }

    pub(crate) fn drain_plugin_actions(&mut self) -> Result<()> {
        let actions = self.plugins.drain_actions();
        for action in actions {
            match action {
                PluginAction::SetStatus(s) => self.status = s,
                PluginAction::Insert { y, x, text } => {
                    let tab = self.tab_mut();
                    if y < tab.buffer.num_lines() && x <= tab.buffer.line_len(y) {
                        let _ = tab.buffer.insert_str(x, y, &text);
                    }
                }
                PluginAction::Delete { y, x, len } => {
                    let tab = self.tab_mut();
                    if y < tab.buffer.num_lines() && x + len <= tab.buffer.line_len(y) {
                        let _ = tab.buffer.delete_str(x, y, len);
                    }
                }
                PluginAction::SetCursor { x, y } => {
                    let tab = self.tab_mut();
                    if y < tab.buffer.num_lines() {
                        tab.cursor.cy = y;
                        tab.cursor.cx = x.min(tab.buffer.line_len(y));
                    }
                }
                PluginAction::SetLine { y, text } => {
                    let tab = self.tab_mut();
                    if y < tab.buffer.num_lines() {
                        let old = tab.buffer.lines[y].clone();
                        if old != text {
                            let cx = tab.cursor.cx;
                            let cy = tab.cursor.cy;
                            tab.buffer.lines[y] = text.clone();
                            tab.buffer.record_block_change(
                                y,
                                vec![old],
                                vec![text],
                                (cx, cy),
                                (cx, cy),
                            );
                        }
                    }
                }
                PluginAction::Save => {
                    self.save_current()?;
                }
                PluginAction::Quit => self.quit = true,
                PluginAction::SetSelection { sx, sy, ex, ey } => {
                    self.selection = Some(Selection {
                        start_x: sx,
                        start_y: sy,
                        end_x: ex,
                        end_y: ey,
                    });
                    self.mode = Mode::Visual;
                }
                PluginAction::ClearSelection => {
                    self.selection = None;
                    if self.mode.is_visual() {
                        self.mode = Mode::Normal;
                    }
                }
                PluginAction::SetMode(name) => match name.as_str() {
                    "normal" => {
                        self.mode = Mode::Normal;
                        self.selection = None;
                    }
                    "visual" => self.mode = Mode::Visual,
                    "visual_block" | "visual-block" => self.mode = Mode::VisualBlock,
                    "insert" => self.mode = Mode::Insert,
                    _ => {}
                },
                PluginAction::SetRegister { name, text } => {
                    let reg = if text.contains('\n') {
                        Register::Linewise(text.split('\n').map(|s| s.to_string()).collect())
                    } else {
                        Register::Charwise(text)
                    };
                    self.registers.set(name, reg);
                }
                PluginAction::SetMark { name, line, col } => {
                    let filename = self.tab().filename.clone();
                    self.marks.set(
                        name,
                        Mark {
                            file: filename,
                            line,
                            col,
                        },
                    );
                }
                PluginAction::OpenFile(path) => {
                    self.open_file(&path)?;
                }
                PluginAction::RunCommand(cmd) => {
                    self.execute_command(&cmd)?;
                }
                PluginAction::CloseTab => self.close_tab(false)?,
                PluginAction::NextTab => self.next_tab(),
                PluginAction::PrevTab => self.prev_tab(),
            }
        }
        Ok(())
    }
}
