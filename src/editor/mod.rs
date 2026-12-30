pub(crate) mod block;
pub(crate) mod commands;
pub(crate) mod editing;
pub(crate) mod helpers;
pub(crate) mod marks;
pub(crate) mod menu;
pub(crate) mod movement;
pub(crate) mod plugins;
pub(crate) mod search;
pub(crate) mod selection;
pub(crate) mod settings;
pub(crate) mod state;
pub(crate) mod tabs;

pub use state::DocumentTab;

use std::io;
use std::rc::Rc;
use std::time::Duration;

use crossterm::event::{
    self, EnableBracketedPaste, EnableMouseCapture, Event, KeyCode, KeyEvent, KeyModifiers,
};
use crossterm::execute;
use crossterm::terminal::{enable_raw_mode, EnterAlternateScreen};

use crate::config::Config;
use crate::error::Result;
use crate::file;
use crate::keymap::{self, Action};
use crate::marks::Marks;
use crate::mode::{MenuKind, Mode};
use crate::platform;
use crate::plugin::PluginManager;
use crate::registers::Registers;
use crate::screen::{MenuState, RenderContext, Screen, Selection, TabInfo};
use crate::search::Search;
use crate::syntax::{self, Language, Span};
use crate::theme;
use crate::version;

use state::{apply_config_to_buffer, display_tab_name, TerminalGuard};

#[derive(Debug, Clone)]
pub enum PendingMark {
    Set,
    Goto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingOp {
    Delete,
    Yank,
    Goto,
}

#[derive(Debug, Clone, Copy)]
pub enum InputAction {
    Save,
    SaveAndQuit,
}

pub struct Editor {
    pub tabs: Vec<DocumentTab>,
    pub active_tab: usize,
    pub mode: Mode,
    pub selection: Option<Selection>,
    pub saved_selection: Option<Selection>,
    pub screen: Screen,
    pub config: Config,
    pub plugins: PluginManager,
    pub registers: Registers,
    pub marks: Marks,
    pub search: Search,
    pub status: String,
    pub command_buffer: String,
    pub quit: bool,
    pub menu_kind: MenuKind,
    pub menu_selected: usize,
    pub menu_items: Vec<String>,
    pub pending_mark: Option<PendingMark>,
    pub pending_op: Option<PendingOp>,
    pub input_action: Option<InputAction>,
    pub clipboard: Vec<String>,
    pub paste_buffer: String,
    syntax_cache: Option<(usize, u64, String, Rc<Vec<Vec<Span>>>)>,
}

impl Editor {
    pub fn new(config: Config, files: &[String]) -> Result<Self> {
        let theme_obj = theme::load(&config.theme_name);
        let mut screen = Screen::new(theme_obj);
        screen.syntax_enabled = config.syntax_highlight;
        screen.show_gutter = config.show_gutter;
        screen.tab_size = config.tab_size;
        screen.bracket_match = config.bracket_match;
        screen.scroll_off = config.scroll_off;
        screen.scroll_off_pad = config.scroll_off_pad;
        screen.show_whitespace = config.show_whitespace;
        screen.highlight_current_line = config.highlight_current_line;
        screen.show_tab_bar = config.show_tab_bar;
        screen.word_wrap = config.word_wrap;

        let plugins = PluginManager::new()?;

        let mut tabs: Vec<DocumentTab> = Vec::new();
        if files.is_empty() {
            let mut t = DocumentTab::new_empty();
            apply_config_to_buffer(&mut t.buffer, &config);
            tabs.push(t);
        } else {
            for f in files {
                let mut t = DocumentTab::new_empty();
                t.filename = f.clone();
                apply_config_to_buffer(&mut t.buffer, &config);
                match file::open_file(&mut t.buffer, f) {
                    Ok(_) => {}
                    Err(e) => eprintln!("warning: {}: {}", f, e),
                }
                tabs.push(t);
            }
        }

        let mut editor = Self {
            tabs,
            active_tab: 0,
            mode: Mode::Normal,
            selection: None,
            saved_selection: None,
            screen,
            config,
            plugins,
            registers: Registers::new(),
            marks: Marks::new(),
            search: Search::new(),
            status: format!("{} v{}", version::NAME, version::VERSION),
            command_buffer: String::new(),
            quit: false,
            menu_kind: MenuKind::None,
            menu_selected: 0,
            menu_items: Vec::new(),
            pending_mark: None,
            pending_op: None,
            input_action: None,
            clipboard: Vec::new(),
            paste_buffer: String::new(),
            syntax_cache: None,
        };

        if editor.config.plugins_enabled {
            let dirs = platform::plugin_dirs();
            let _ = editor.plugins.load_all(&dirs);
        }

        editor.fire_event("startup", "");
        if !files.is_empty() {
            let names: Vec<String> = editor
                .tabs
                .iter()
                .map(|t| t.filename.clone())
                .filter(|s| !s.is_empty())
                .collect();
            for name in names {
                editor.fire_event("open", &name);
            }
        }

        Ok(editor)
    }

    pub fn run(&mut self) -> Result<()> {
        enable_raw_mode()?;
        execute!(
            io::stdout(),
            EnterAlternateScreen,
            EnableMouseCapture,
            EnableBracketedPaste
        )?;
        let _guard = TerminalGuard;

        self.refresh()?;

        while !self.quit {
            let mut had_event = false;
            if event::poll(Duration::from_millis(50))? {
                loop {
                    match event::read()? {
                        Event::Key(key) => {
                            let more_pending =
                                event::poll(Duration::from_millis(0)).unwrap_or(false);

                            let burst_char = if key.modifiers.contains(KeyModifiers::CONTROL) {
                                None
                            } else {
                                match key.code {
                                    KeyCode::Enter | KeyCode::Char('\r') => Some('\n'),
                                    KeyCode::Tab | KeyCode::Char('\t') => Some('\t'),
                                    KeyCode::Char(c) => Some(c),
                                    _ => None,
                                }
                            };

                            if let Some(c) = burst_char {
                                if !self.paste_buffer.is_empty() || more_pending {
                                    self.paste_buffer.push(c);
                                    had_event = true;
                                    if self.quit {
                                        break;
                                    }
                                    let has_more =
                                        event::poll(Duration::from_millis(0)).unwrap_or(false);
                                    if !has_more {
                                        if let Err(e) = self.flush_paste_burst() {
                                            self.status = format!("paste error: {}", e);
                                        }
                                        break;
                                    }
                                    continue;
                                }
                            } else if !self.paste_buffer.is_empty() {
                                if let Err(e) = self.flush_paste_burst() {
                                    self.status = format!("paste error: {}", e);
                                }
                            }

                            if let Err(e) = self.handle_key(key) {
                                self.status = format!("error: {}", e);
                            }
                            had_event = true;
                        }
                        Event::Mouse(m) => {
                            self.handle_mouse(m);
                            had_event = true;
                        }
                        Event::Resize(w, h) => {
                            self.screen.resize(w, h);
                            had_event = true;
                        }
                        Event::Paste(text) => {
                            if let Err(e) = self.handle_paste(&text) {
                                self.status = format!("paste error: {}", e);
                            }
                            had_event = true;
                        }
                        _ => {}
                    }
                    if self.quit {
                        break;
                    }
                    if !event::poll(Duration::from_millis(0))? {
                        break;
                    }
                }
            }
            if had_event && !self.quit {
                self.refresh()?;
                self.flush_autosave();
            }
        }

        if self.config.session_restore {
            self.save_session();
        }
        self.fire_event("quit", "");
        Ok(())
    }

    fn refresh(&mut self) -> Result<()> {
        let menu_state = self.build_menu_state();
        let mode = self.mode;
        let selection = self.selection.clone();
        let status = self.status.clone();
        let active = self.active_tab;

        let spans_rc: Rc<Vec<Vec<Span>>> = if self.screen.syntax_enabled {
            let active_version = self.tabs[active].buffer.version;
            let active_filename = self.tabs[active].filename.clone();

            let cache_hit = self.syntax_cache.as_ref().is_some_and(|(t, v, n, _)| {
                *t == active && *v == active_version && *n == active_filename
            });

            if cache_hit {
                self.syntax_cache.as_ref().unwrap().3.clone()
            } else {
                let lang = Language::from_filename(&active_filename);
                let computed = Rc::new(syntax::tokenize_all(
                    &self.tabs[active].buffer.lines,
                    lang,
                ));
                self.syntax_cache = Some((
                    active,
                    active_version,
                    active_filename,
                    computed.clone(),
                ));
                computed
            }
        } else {
            Rc::new(Vec::new())
        };

        let tabs_info: Vec<TabInfo> = self
            .tabs
            .iter()
            .map(|t| TabInfo {
                name: display_tab_name(&t.filename),
                modified: t.buffer.dirty,
            })
            .collect();

        let Self {
            tabs,
            screen,
            search,
            ..
        } = self;
        let tab = &mut tabs[active];
        let search_opt = if search.is_active() {
            Some(&*search)
        } else {
            None
        };

        let ctx = RenderContext {
            buffer: &tab.buffer,
            cursor: &mut tab.cursor,
            filename: &tab.filename,
            mode,
            selection: selection.as_ref(),
            status: &status,
            menu: menu_state.as_ref(),
            search: search_opt,
            syntax_spans: if spans_rc.is_empty() {
                None
            } else {
                Some(&spans_rc[..])
            },
            tabs: &tabs_info,
            active_tab: active,
        };
        screen.refresh(ctx)?;
        Ok(())
    }

    fn build_menu_state(&self) -> Option<MenuState> {
        match self.menu_kind {
            MenuKind::None => None,
            MenuKind::Theme => Some(MenuState {
                title: "Select Theme".into(),
                items: self.menu_items.clone(),
                selected: self.menu_selected,
                footer: "Enter: apply | d: delete | Esc: cancel".into(),
            }),
            MenuKind::Buffer => Some(MenuState {
                title: "Switch Buffer".into(),
                items: self.menu_items.clone(),
                selected: self.menu_selected,
                footer: "Enter: switch | Esc: cancel".into(),
            }),
            MenuKind::FileFinder => Some(MenuState {
                title: "Find File".into(),
                items: self.menu_items.clone(),
                selected: self.menu_selected,
                footer: "Enter: open | Esc: cancel".into(),
            }),
            MenuKind::Recent => Some(MenuState {
                title: "Recent Files".into(),
                items: self.menu_items.clone(),
                selected: self.menu_selected,
                footer: "Enter: open | Esc: cancel".into(),
            }),
            MenuKind::Marks => Some(MenuState {
                title: "Marks".into(),
                items: self.menu_items.clone(),
                selected: self.menu_selected,
                footer: "Enter: jump | Esc: cancel".into(),
            }),
            MenuKind::Help => Some(MenuState {
                title: "Help".into(),
                items: self.menu_items.clone(),
                selected: self.menu_selected,
                footer: "jk/updown scroll | g G top/bot | Enter/q close".into(),
            }),
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Result<()> {
        if key.kind == event::KeyEventKind::Release {
            return Ok(());
        }

        if self.menu_kind != MenuKind::None {
            return self.handle_menu_key(key);
        }

        if self.pending_mark.is_some() {
            return self.handle_pending_mark(key);
        }

        if self.pending_op.is_some() {
            return self.handle_pending_op(key);
        }

        match self.mode {
            Mode::Command => return self.handle_command_key(key),
            Mode::Search => return self.handle_search_key(key),
            Mode::Input => return self.handle_input_key(key),
            _ => {}
        }

        if self.mode == Mode::Normal && !key.modifiers.contains(KeyModifiers::CONTROL) {
            if let KeyCode::Char('m') = key.code {
                self.pending_mark = Some(PendingMark::Set);
                return Ok(());
            }
            if let KeyCode::Char('\'') = key.code {
                self.pending_mark = Some(PendingMark::Goto);
                return Ok(());
            }
        }

        let action = keymap::default_action(self.mode, key);
        self.dispatch_action(action)?;
        self.increment_autosave_counter();
        Ok(())
    }

    fn handle_pending_op(&mut self, key: KeyEvent) -> Result<()> {
        let op = self.pending_op.take();
        if key.code == KeyCode::Esc {
            return Ok(());
        }
        match (op, key.code) {
            (Some(PendingOp::Delete), KeyCode::Char('d')) => self.do_delete_line(None),
            (Some(PendingOp::Delete), KeyCode::Char('w')) => self.delete_word_forward(),
            (Some(PendingOp::Delete), KeyCode::Char('b')) => self.delete_word_backward(),
            (Some(PendingOp::Delete), KeyCode::Char('$')) => self.delete_to_eol(),
            (Some(PendingOp::Delete), KeyCode::Char('j')) => self.delete_lines_down(),
            (Some(PendingOp::Delete), KeyCode::Char('k')) => self.delete_lines_up(),
            (Some(PendingOp::Yank), KeyCode::Char('y')) => self.do_yank_line(None),
            (Some(PendingOp::Yank), KeyCode::Char('w')) => self.yank_word(),
            (Some(PendingOp::Yank), KeyCode::Char('$')) => self.yank_to_eol(),
            (Some(PendingOp::Goto), KeyCode::Char('g')) => self.move_top(),
            (Some(PendingOp::Goto), KeyCode::Char('e')) => self.move_bottom(),
            _ => {
                self.status = "Unknown operator".into();
                Ok(())
            }
        }
    }

    fn dispatch_action(&mut self, action: Action) -> Result<()> {
        match action {
            Action::None | Action::ScrollCenter => {}
            Action::Cancel => self.cancel(),
            Action::Quit => self.request_quit(false)?,
            Action::Save => {
                if self.tab().filename.is_empty() {
                    self.enter_input(InputAction::Save);
                } else {
                    self.save_current()?;
                }
            }
            Action::CommandMode => self.enter_command_mode(),
            Action::SearchMode => self.enter_search_mode(),
            Action::SearchNext => self.search_next()?,
            Action::SearchPrev => self.search_prev()?,
            Action::Undo => self.undo()?,
            Action::Redo => self.redo()?,
            Action::ToggleVisual => self.toggle_visual(false)?,
            Action::ToggleVisualBlock => self.toggle_visual(true)?,
            Action::NextTab => self.next_tab(),
            Action::PrevTab => self.prev_tab(),
            Action::MoveLeft => self.move_left()?,
            Action::MoveRight => self.move_right()?,
            Action::MoveUp => self.move_up()?,
            Action::MoveDown => self.move_down()?,
            Action::MoveWordForward => self.move_word_forward()?,
            Action::MoveWordBackward => self.move_word_backward()?,
            Action::MoveWordEnd => self.move_word_end()?,
            Action::MoveHome => self.move_home()?,
            Action::MoveEnd => self.move_end()?,
            Action::MoveTop => self.move_top()?,
            Action::MoveBottom => self.move_bottom()?,
            Action::MovePageUp => self.move_page_up()?,
            Action::MovePageDown => self.move_page_down()?,
            Action::MoveFirstNonBlank => self.move_first_non_blank()?,
            Action::InsertTab => self.insert_tab()?,
            Action::InsertNewline => self.insert_newline()?,
            Action::DeleteBackward => self.delete_backward()?,
            Action::DeleteForward => self.delete_forward()?,
            Action::DeleteWordForward => self.delete_word_forward()?,
            Action::DeleteWordBackward => self.delete_word_backward()?,
            Action::DeleteToEol => self.delete_to_eol()?,
            Action::DeleteLine => self.do_delete_line(None)?,
            Action::YankLine => self.do_yank_line(None)?,
            Action::PasteAfter => self.do_paste(None, true)?,
            Action::PasteBefore => self.do_paste(None, false)?,
            Action::JoinLines => self.do_join()?,
            Action::DuplicateLine => self.do_duplicate_line()?,
            Action::MoveLineUp => self.do_move_line_up()?,
            Action::MoveLineDown => self.do_move_line_down()?,
            Action::ToggleCase => self.do_toggle_case()?,
            Action::CommentToggle => self.do_comment()?,
            Action::Indent => self.do_indent()?,
            Action::Unindent => self.do_unindent()?,
            Action::InsertChar(c) => self.insert_char(c)?,
            Action::CopySelection => self.do_copy_selection()?,
            Action::CutSelection => self.do_cut_selection()?,
            Action::PasteOverSelection => self.do_paste_over_selection()?,
            Action::OpenLineBelow => self.open_line_below()?,
            Action::OpenLineAbove => self.open_line_above()?,
            Action::EnterInsert | Action::AppendInsert => self.enter_insert(),
            Action::InsertLineStart => {
                self.move_home()?;
                self.enter_insert();
            }
            Action::InsertLineEnd => {
                self.move_end()?;
                self.enter_insert();
            }
            Action::PendingDelete => self.pending_op = Some(PendingOp::Delete),
            Action::PendingYank => self.pending_op = Some(PendingOp::Yank),
            Action::PendingGoto => self.pending_op = Some(PendingOp::Goto),
        }
        Ok(())
    }

    fn cancel(&mut self) {
        self.pending_op = None;
        match self.mode {
            Mode::Visual | Mode::VisualBlock => {
                self.mode = Mode::Normal;
                self.selection = None;
            }
            Mode::Insert => {
                self.mode = Mode::Normal;
                self.tab_mut().preferred_col = None;
            }
            Mode::Command | Mode::Search | Mode::Input => {
                self.mode = Mode::Normal;
                self.command_buffer.clear();
                self.status.clear();
                self.input_action = None;
            }
            Mode::Normal => {
                self.selection = None;
            }
            Mode::Menu => {}
        }
    }

    fn tab(&self) -> &DocumentTab {
        &self.tabs[self.active_tab]
    }

    fn tab_mut(&mut self) -> &mut DocumentTab {
        &mut self.tabs[self.active_tab]
    }

    fn cancel_visual(&mut self) {
        if self.mode.is_visual() {
            self.mode = Mode::Normal;
            self.selection = None;
        }
    }

    fn sync_selection(&mut self) {
        if self.mode.is_visual() {
            if let Some(sel) = self.selection.as_mut() {
                let cursor = &self.tabs[self.active_tab].cursor;
                sel.end_x = cursor.cx;
                sel.end_y = cursor.cy;
            }
        }
    }

    fn enter_insert(&mut self) {
        self.cancel_visual();
        self.mode = Mode::Insert;
    }

    fn toggle_visual(&mut self, block: bool) -> Result<()> {
        if self.mode.is_visual() {
            self.mode = Mode::Normal;
            self.selection = None;
            return Ok(());
        }
        self.mode = if block {
            Mode::VisualBlock
        } else {
            Mode::Visual
        };
        let cursor = self.tab().cursor.clone();
        self.selection = Some(Selection {
            start_x: cursor.cx,
            start_y: cursor.cy,
            end_x: cursor.cx,
            end_y: cursor.cy,
        });
        Ok(())
    }

    fn increment_autosave_counter(&mut self) {
        self.tab_mut().autosave_counter += 1;
    }

    fn flush_autosave(&mut self) {
        if !self.config.backup_enabled {
            return;
        }
        let interval = self.config.backup_interval.max(1);
        if self.tab().autosave_counter >= interval {
            if !self.tab().filename.is_empty() && self.tab().buffer.dirty {
                let _ = file::auto_save(&self.tab().buffer, &self.tab().filename);
            }
            self.tab_mut().autosave_counter = 0;
        }
    }
}