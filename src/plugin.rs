use std::cell::RefCell;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use mlua::{Function, Lua, Table, Value};

use crate::error::Result;
use crate::platform;

pub struct PluginState {
    pub filename: String,
    pub lines: Vec<String>,
    pub cursor_x: usize,
    pub cursor_y: usize,
    pub selection: Option<(usize, usize, usize, usize)>,
    pub mode: String,
    pub unnamed_register: Option<String>,
    pub named_registers: Vec<(char, String)>,
    pub marks: Vec<(char, usize, usize)>,
    pub has_unsaved: bool,
    pub num_tabs: usize,
    pub active_tab: usize,
}

impl Default for PluginState {
    fn default() -> Self {
        Self {
            filename: String::new(),
            lines: vec![String::new()],
            cursor_x: 0,
            cursor_y: 0,
            selection: None,
            mode: "normal".to_string(),
            unnamed_register: None,
            named_registers: Vec::new(),
            marks: Vec::new(),
            has_unsaved: false,
            num_tabs: 1,
            active_tab: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginAction {
    SetStatus(String),
    Insert {
        y: usize,
        x: usize,
        text: String,
    },
    Delete {
        y: usize,
        x: usize,
        len: usize,
    },
    SetCursor {
        x: usize,
        y: usize,
    },
    Save,
    Quit,
    SetSelection {
        sx: usize,
        sy: usize,
        ex: usize,
        ey: usize,
    },
    ClearSelection,
    SetMode(String),
    SetRegister {
        name: Option<char>,
        text: String,
    },
    SetMark {
        name: char,
        line: usize,
        col: usize,
    },
    OpenFile(String),
    RunCommand(String),
    CloseTab,
    NextTab,
    PrevTab,
    SetLine {
        y: usize,
        text: String,
    },
}

pub struct PluginManager {
    lua: Lua,
    plugins: Vec<String>,
    errors: Vec<String>,
    actions: Rc<RefCell<Vec<PluginAction>>>,
    state: Rc<RefCell<PluginState>>,
    log_path: PathBuf,
}

fn ensure_log(log_path: &Path) -> std::io::Result<()> {
    if let Some(parent) = log_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    Ok(())
}

fn log_line(log_path: &Path, line: &str) {
    let _ = ensure_log(log_path);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)
    {
        let _ = writeln!(f, "{}", line);
    }
}

fn sandbox_lua(lua: &Lua, log_path: &Path) -> mlua::Result<()> {
    let forbidden = [
        "io",
        "os",
        "package",
        "debug",
        "coroutine",
        "require",
        "dofile",
        "loadfile",
        "load",
        "loadstring",
        "collectgarbage",
    ];
    let globals = lua.globals();
    for name in forbidden {
        let _ = globals.set(name, Value::Nil);
    }
    let lp = log_path.to_path_buf();
    let print_fn = lua.create_function(move |_, args: mlua::Variadic<Value>| {
        let msg = args
            .iter()
            .map(|v| match v {
                Value::String(s) => s.to_string_lossy().to_string(),
                Value::Integer(i) => i.to_string(),
                Value::Number(n) => n.to_string(),
                Value::Boolean(b) => b.to_string(),
                Value::Nil => "nil".to_string(),
                _ => format!("{:?}", v),
            })
            .collect::<Vec<_>>()
            .join("\t");
        log_line(&lp, &format!("[print] {}", msg));
        Ok(())
    })?;
    let _ = globals.set("print", print_fn);
    Ok(())
}

impl PluginManager {
    pub fn new() -> Result<Self> {
        let lua = Lua::new();
        let actions: Rc<RefCell<Vec<PluginAction>>> = Rc::new(RefCell::new(Vec::new()));
        let state: Rc<RefCell<PluginState>> = Rc::new(RefCell::new(PluginState::default()));
        let log_path = platform::data_dir().join("craye_plugin.log");

        sandbox_lua(&lua, &log_path)?;

        {
            let globals = lua.globals();
            let commands_table = lua.create_table()?;
            let events_table = lua.create_table()?;
            globals.set("_craye_commands", commands_table)?;
            globals.set("_craye_events", events_table)?;

            let api = lua.create_table()?;

            api.set(
                "register_command",
                lua.create_function(|lua, (name, f): (String, Function)| {
                    let globals = lua.globals();
                    let commands: Table = globals.get("_craye_commands")?;
                    commands.set(name, f)?;
                    Ok(())
                })?,
            )?;

            api.set(
                "on",
                lua.create_function(|lua, (event, f): (String, Function)| {
                    let globals = lua.globals();
                    let events: Table = globals.get("_craye_events")?;
                    let handlers: Table = if let Ok(t) = events.get(event.as_str()) {
                        t
                    } else {
                        let t = lua.create_table()?;
                        events.set(event.as_str(), t.clone())?;
                        t
                    };
                    let len = handlers.raw_len();
                    handlers.set(len + 1, f)?;
                    Ok(())
                })?,
            )?;

            {
                let act = Rc::clone(&actions);
                api.set(
                    "set_status",
                    lua.create_function(move |_, msg: String| {
                        act.borrow_mut().push(PluginAction::SetStatus(msg));
                        Ok(())
                    })?,
                )?;
            }
            {
                let act = Rc::clone(&actions);
                api.set(
                    "insert",
                    lua.create_function(move |_, (y, x, text): (usize, usize, String)| {
                        act.borrow_mut().push(PluginAction::Insert { y, x, text });
                        Ok(())
                    })?,
                )?;
            }
            {
                let act = Rc::clone(&actions);
                api.set(
                    "delete",
                    lua.create_function(move |_, (y, x, len): (usize, usize, usize)| {
                        act.borrow_mut().push(PluginAction::Delete { y, x, len });
                        Ok(())
                    })?,
                )?;
            }
            {
                let act = Rc::clone(&actions);
                api.set(
                    "set_cursor",
                    lua.create_function(move |_, (x, y): (usize, usize)| {
                        act.borrow_mut().push(PluginAction::SetCursor { x, y });
                        Ok(())
                    })?,
                )?;
            }
            {
                let act = Rc::clone(&actions);
                api.set(
                    "set_line",
                    lua.create_function(move |_, (y, text): (usize, String)| {
                        act.borrow_mut().push(PluginAction::SetLine { y, text });
                        Ok(())
                    })?,
                )?;
            }
            {
                let act = Rc::clone(&actions);
                api.set(
                    "save",
                    lua.create_function(move |_, (): ()| {
                        act.borrow_mut().push(PluginAction::Save);
                        Ok(())
                    })?,
                )?;
            }
            {
                let act = Rc::clone(&actions);
                api.set(
                    "quit",
                    lua.create_function(move |_, (): ()| {
                        act.borrow_mut().push(PluginAction::Quit);
                        Ok(())
                    })?,
                )?;
            }
            {
                let act = Rc::clone(&actions);
                api.set(
                    "set_selection",
                    lua.create_function(
                        move |_, (sx, sy, ex, ey): (usize, usize, usize, usize)| {
                            act.borrow_mut()
                                .push(PluginAction::SetSelection { sx, sy, ex, ey });
                            Ok(())
                        },
                    )?,
                )?;
            }
            {
                let act = Rc::clone(&actions);
                api.set(
                    "clear_selection",
                    lua.create_function(move |_, (): ()| {
                        act.borrow_mut().push(PluginAction::ClearSelection);
                        Ok(())
                    })?,
                )?;
            }
            {
                let act = Rc::clone(&actions);
                api.set(
                    "set_mode",
                    lua.create_function(move |_, mode: String| {
                        act.borrow_mut().push(PluginAction::SetMode(mode));
                        Ok(())
                    })?,
                )?;
            }
            {
                let act = Rc::clone(&actions);
                api.set(
                    "set_register",
                    lua.create_function(move |_, (name, text): (String, String)| {
                        let name_opt = if name.is_empty() {
                            None
                        } else {
                            name.chars().next()
                        };
                        act.borrow_mut().push(PluginAction::SetRegister {
                            name: name_opt,
                            text,
                        });
                        Ok(())
                    })?,
                )?;
            }
            {
                let act = Rc::clone(&actions);
                api.set(
                    "set_mark",
                    lua.create_function(move |_, (name, line, col): (String, usize, usize)| {
                        let c = match name.chars().next() {
                            Some(c) if c.is_ascii_alphabetic() => c,
                            _ => return Ok(()),
                        };
                        act.borrow_mut()
                            .push(PluginAction::SetMark { name: c, line, col });
                        Ok(())
                    })?,
                )?;
            }
            {
                let act = Rc::clone(&actions);
                api.set(
                    "open_file",
                    lua.create_function(move |_, path: String| {
                        act.borrow_mut().push(PluginAction::OpenFile(path));
                        Ok(())
                    })?,
                )?;
            }
            {
                let act = Rc::clone(&actions);
                api.set(
                    "command",
                    lua.create_function(move |_, cmd: String| {
                        act.borrow_mut().push(PluginAction::RunCommand(cmd));
                        Ok(())
                    })?,
                )?;
            }
            {
                let act = Rc::clone(&actions);
                api.set(
                    "close_tab",
                    lua.create_function(move |_, (): ()| {
                        act.borrow_mut().push(PluginAction::CloseTab);
                        Ok(())
                    })?,
                )?;
            }
            {
                let act = Rc::clone(&actions);
                api.set(
                    "next_tab",
                    lua.create_function(move |_, (): ()| {
                        act.borrow_mut().push(PluginAction::NextTab);
                        Ok(())
                    })?,
                )?;
            }
            {
                let act = Rc::clone(&actions);
                api.set(
                    "prev_tab",
                    lua.create_function(move |_, (): ()| {
                        act.borrow_mut().push(PluginAction::PrevTab);
                        Ok(())
                    })?,
                )?;
            }
            {
                let lp = log_path.clone();
                api.set(
                    "log",
                    lua.create_function(move |_, msg: String| {
                        log_line(&lp, &format!("[plugin] {}", msg));
                        Ok(())
                    })?,
                )?;
            }
            {
                let st = Rc::clone(&state);
                api.set(
                    "get_line",
                    lua.create_function(move |_, y: usize| {
                        Ok(st.borrow().lines.get(y).cloned().unwrap_or_default())
                    })?,
                )?;
            }
            {
                let st = Rc::clone(&state);
                api.set(
                    "get_num_lines",
                    lua.create_function(move |_, (): ()| Ok(st.borrow().lines.len()))?,
                )?;
            }
            {
                let st = Rc::clone(&state);
                api.set(
                    "get_filename",
                    lua.create_function(move |_, (): ()| Ok(st.borrow().filename.clone()))?,
                )?;
            }
            {
                let st = Rc::clone(&state);
                api.set(
                    "get_cursor",
                    lua.create_function(move |lua, (): ()| {
                        let s = st.borrow();
                        let t = lua.create_table()?;
                        t.set("x", s.cursor_x)?;
                        t.set("y", s.cursor_y)?;
                        Ok(t)
                    })?,
                )?;
            }
            {
                let st = Rc::clone(&state);
                api.set(
                    "get_selection",
                    lua.create_function(move |lua, (): ()| {
                        let s = st.borrow();
                        match s.selection {
                            Some((sx, sy, ex, ey)) => {
                                let t = lua.create_table()?;
                                t.set("sx", sx)?;
                                t.set("sy", sy)?;
                                t.set("ex", ex)?;
                                t.set("ey", ey)?;
                                Ok(Value::Table(t))
                            }
                            None => Ok(Value::Nil),
                        }
                    })?,
                )?;
            }
            {
                let st = Rc::clone(&state);
                api.set(
                    "get_mode",
                    lua.create_function(move |_, (): ()| Ok(st.borrow().mode.clone()))?,
                )?;
            }
            {
                let st = Rc::clone(&state);
                api.set(
                    "get_register",
                    lua.create_function(move |_, name: String| {
                        let s = st.borrow();
                        let content = if name.is_empty() {
                            s.unnamed_register.clone()
                        } else {
                            name.chars().next().and_then(|c| {
                                s.named_registers
                                    .iter()
                                    .find(|(n, _)| *n == c)
                                    .map(|(_, v)| v.clone())
                            })
                        };
                        Ok(content.unwrap_or_default())
                    })?,
                )?;
            }
            {
                let st = Rc::clone(&state);
                api.set(
                    "get_mark",
                    lua.create_function(move |lua, name: String| {
                        let s = st.borrow();
                        let Some(c) = name.chars().next() else {
                            return Ok(Value::Nil);
                        };
                        if let Some((_, line, col)) = s.marks.iter().find(|(m, _, _)| *m == c) {
                            let t = lua.create_table()?;
                            t.set("line", *line)?;
                            t.set("col", *col)?;
                            Ok(Value::Table(t))
                        } else {
                            Ok(Value::Nil)
                        }
                    })?,
                )?;
            }
            {
                let st = Rc::clone(&state);
                api.set(
                    "get_unsaved",
                    lua.create_function(move |_, (): ()| Ok(st.borrow().has_unsaved))?,
                )?;
            }
            {
                let st = Rc::clone(&state);
                api.set(
                    "get_num_tabs",
                    lua.create_function(move |_, (): ()| Ok(st.borrow().num_tabs))?,
                )?;
            }
            {
                let st = Rc::clone(&state);
                api.set(
                    "get_active_tab",
                    lua.create_function(move |_, (): ()| Ok(st.borrow().active_tab))?,
                )?;
            }

            globals.set("craye", api)?;
        }

        Ok(Self {
            lua,
            plugins: Vec::new(),
            errors: Vec::new(),
            actions,
            state,
            log_path,
        })
    }

    pub fn set_state(&self, new_state: PluginState) {
        *self.state.borrow_mut() = new_state;
    }

    pub fn drain_actions(&self) -> Vec<PluginAction> {
        std::mem::take(&mut *self.actions.borrow_mut())
    }

    pub fn load_all(&mut self, dirs: &[PathBuf]) -> Vec<String> {
        self.plugins.clear();
        self.errors.clear();
        if let Ok(t) = self.lua.globals().get::<_, Table>("_craye_commands") {
            let _ = t.clear();
        }
        if let Ok(t) = self.lua.globals().get::<_, Table>("_craye_events") {
            let _ = t.clear();
        }

        let mut errors = Vec::new();
        for dir in dirs {
            if !dir.exists() {
                continue;
            }
            let Ok(entries) = std::fs::read_dir(dir) else {
                continue;
            };
            let mut paths: Vec<PathBuf> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("lua"))
                .collect();
            paths.sort();
            for path in paths {
                let Some(name) = path.file_stem().and_then(|s| s.to_str()) else {
                    continue;
                };
                match self.load_file(&path) {
                    Ok(()) => self.plugins.push(name.to_string()),
                    Err(e) => {
                        let msg = format!("{}: {}", name, e);
                        log_line(&self.log_path, &format!("[error] {}", msg));
                        errors.push(msg);
                    }
                }
            }
        }
        self.errors = errors.clone();
        errors
    }

    fn load_file(&self, path: &Path) -> std::result::Result<(), String> {
        let raw = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let code = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
        self.lua.load(code).exec().map_err(|e| e.to_string())
    }

    pub fn fire_event(&self, event: &str, arg: &str) {
        let Ok(globals) = self.lua.globals().get::<_, Table>("_craye_events") else {
            return;
        };
        let Ok(handlers) = globals.get::<_, Table>(event) else {
            return;
        };
        let len = handlers.raw_len();
        for i in 1..=len {
            if let Ok(f) = handlers.get::<_, Function>(i) {
                if let Err(e) = f.call::<_, ()>(arg.to_string()) {
                    log_line(&self.log_path, &format!("[error] event '{}': {}", event, e));
                }
            }
        }
    }

    pub fn call_command(&self, name: &str, args: &str) -> bool {
        let Ok(globals) = self.lua.globals().get::<_, Table>("_craye_commands") else {
            return false;
        };
        let Ok(f) = globals.get::<_, Function>(name) else {
            return false;
        };
        match f.call::<_, ()>(args.to_string()) {
            Ok(()) => true,
            Err(e) => {
                log_line(
                    &self.log_path,
                    &format!("[error] command '{}': {}", name, e),
                );
                self.actions
                    .borrow_mut()
                    .push(PluginAction::SetStatus(format!("plugin '{}': {}", name, e)));
                true
            }
        }
    }

    pub fn list_plugins(&self) -> Vec<String> {
        self.plugins.clone()
    }

    pub fn list_errors(&self) -> Vec<String> {
        self.errors.clone()
    }

    pub fn list_commands(&self) -> Vec<String> {
        let Ok(globals) = self.lua.globals().get::<_, Table>("_craye_commands") else {
            return Vec::new();
        };
        let mut names = Vec::new();
        for (k, _) in globals.pairs::<String, Value>().flatten() {
            names.push(k);
        }
        names.sort();
        names
    }

    pub fn log_path(&self) -> PathBuf {
        self.log_path.clone()
    }

    pub fn available(&self) -> bool {
        true
    }
}

impl Default for PluginManager {
    fn default() -> Self {
        Self::new().expect("failed to initialize lua")
    }
}
