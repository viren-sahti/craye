#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    None,
    Save,
    SaveAs(String),
    Quit,
    SaveQuit,
    Open(String),
    NewFile,
    Close,
    Reload,
    Find(String),
    Replace(String, String),
    Goto(usize),
    GotoColumn(usize),
    Stats,
    WordCount,
    Undo,
    Redo,
    Copy(Option<char>),
    Cut(Option<char>),
    Paste(Option<char>),
    DeleteLines,
    DuplicateLine,
    MoveLineUp,
    MoveLineDown,
    JoinLines,
    DeleteWordForward,
    DeleteWordBackward,
    ToggleCase,
    UpperCase,
    LowerCase,
    TrimSpaces,
    SortLines,
    ReverseLines,
    StripComments,
    IndentLines,
    UnindentLines,
    ToggleComment,
    ExpandTabs,
    Retab,
    SetTab(usize),
    SetUseTabs(bool),
    SetAutoIndent(bool),
    SetSmartIndent(bool),
    SetGutter(bool),
    SetTheme(String),
    SetBackup(bool),
    SetBackupInterval(usize),
    SetSyntax(bool),
    SetMouse(bool),
    SetPlugins(bool),
    SetAutoPair(bool),
    SetBracketMatch(bool),
    SetConfirmQuit(bool),
    SetTrimTrailing(bool),
    SetLineEnding(String),
    SetCaseSensitive(bool),
    SetSmartCase(bool),
    SetWordWrap(bool),
    SetWhitespace(bool),
    SetHighlightLine(bool),
    SetTabBar(bool),
    SetSessionRestore(bool),
    ThemeMenu,
    ThemeList,
    ThemeDelete(String),
    ThemeSave(String),
    BufferNext,
    BufferPrev,
    BufferList,
    BufferClose,
    BufferFirst,
    BufferLast,
    MarkSet(char),
    MarkGoto(char),
    MarkList,
    MarkDelete(char),
    RegisterList,
    RegisterClear,
    InsertDate,
    InsertTime,
    InsertUuid,
    ShowPwd,
    ChangeDir(String),
    RunShell(String),
    FindFile,
    RecentFiles,
    SessionSave,
    SessionRestore,
    PluginList,
    PluginReload,
    PluginDir,
    PluginErrors,
    Version,
    Help,
    About,
    Unknown(String),
}

fn parse_bool(s: &str) -> Option<bool> {
    match s.to_lowercase().as_str() {
        "on" | "1" | "true" | "yes" | "y" => Some(true),
        "off" | "0" | "false" | "no" | "n" => Some(false),
        _ => None,
    }
}

fn parse_usize(s: &str) -> Option<usize> {
    s.parse::<usize>().ok()
}

fn parse_tab(s: &str) -> Option<usize> {
    let n = parse_usize(s)?;
    if (1..=16).contains(&n) {
        Some(n)
    } else {
        None
    }
}

fn parse_register(arg: &str) -> Option<char> {
    let mut chars = arg.chars();
    let c = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    if c.is_ascii_alphanumeric() || c == '+' || c == '*' || c == '_' || c == '"' {
        Some(c)
    } else {
        None
    }
}

pub fn parse(input: &str) -> Command {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Command::None;
    }
    let mut parts = trimmed.split_whitespace();
    let action = parts.next().unwrap_or("");
    let args: Vec<&str> = parts.collect();
    let first = args.first().copied();

    match action {
        "w" | "save" => {
            if args.is_empty() {
                Command::Save
            } else {
                Command::SaveAs(args.join(" "))
            }
        }
        "saveas" | "writeas" => {
            if args.is_empty() {
                Command::Unknown(trimmed.to_string())
            } else {
                Command::SaveAs(args.join(" "))
            }
        }
        "q" | "quit" => Command::Quit,
        "wq" | "x" => Command::SaveQuit,
        "open" | "o" | "e" | "edit" => {
            if args.is_empty() {
                Command::Unknown(trimmed.to_string())
            } else {
                Command::Open(args.join(" "))
            }
        }
        "new" | "enew" => {
            if args.is_empty() {
                Command::NewFile
            } else {
                Command::Open(args.join(" "))
            }
        }
        "close" | "bclose" => Command::Close,
        "reload" => Command::Reload,
        "find" | "search" => {
            if args.is_empty() {
                Command::Find(String::new())
            } else {
                Command::Find(args.join(" "))
            }
        }
        "replace" | "sub" => {
            if args.len() < 2 {
                Command::Unknown(trimmed.to_string())
            } else {
                Command::Replace(args[0].to_string(), args[1..].join(" "))
            }
        }
        "goto" | "line" | "g" => match first.and_then(parse_usize) {
            Some(n) if n >= 1 => Command::Goto(n),
            _ => Command::Unknown(trimmed.to_string()),
        },
        "gocol" | "gc" | "vcol" => match first.and_then(parse_usize) {
            Some(n) => Command::GotoColumn(n),
            _ => Command::Unknown(trimmed.to_string()),
        },
        "stats" => Command::Stats,
        "count" | "wc" => Command::WordCount,
        "undo" | "u" => Command::Undo,
        "redo" | "r" => Command::Redo,
        "copy" | "y" | "yank" => match first {
            None => Command::Copy(None),
            Some(a) => match parse_register(a) {
                Some(c) => Command::Copy(Some(c)),
                None => Command::Unknown(trimmed.to_string()),
            },
        },
        "cut" | "d" | "delete" => match first {
            None => Command::Cut(None),
            Some(a) => match parse_register(a) {
                Some(c) => Command::Cut(Some(c)),
                None => Command::Unknown(trimmed.to_string()),
            },
        },
        "paste" | "p" | "put" => match first {
            None => Command::Paste(None),
            Some(a) => match parse_register(a) {
                Some(c) => Command::Paste(Some(c)),
                None => Command::Unknown(trimmed.to_string()),
            },
        },
        "dl" | "dd" | "deleteline" => Command::DeleteLines,
        "dup" | "duplicate" => Command::DuplicateLine,
        "moveup" | "mup" => Command::MoveLineUp,
        "movedown" | "mdown" => Command::MoveLineDown,
        "join" | "j" => Command::JoinLines,
        "dw" => Command::DeleteWordForward,
        "db" => Command::DeleteWordBackward,
        "togglecase" | "tc" => Command::ToggleCase,
        "upper" => Command::UpperCase,
        "lower" => Command::LowerCase,
        "trim" => Command::TrimSpaces,
        "sort" => Command::SortLines,
        "reverse" => Command::ReverseLines,
        "strip" => Command::StripComments,
        "indent" => Command::IndentLines,
        "unindent" => Command::UnindentLines,
        "comment" | "togglecomment" => Command::ToggleComment,
        "expandtabs" | "expand" => Command::ExpandTabs,
        "retab" => Command::Retab,
        "theme" => match first {
            None => Command::Unknown(trimmed.to_string()),
            Some("save") => match args.get(1) {
                Some(n) => Command::ThemeSave((*n).to_string()),
                None => Command::Unknown(trimmed.to_string()),
            },
            Some(name) => Command::SetTheme(name.to_string()),
        },
        "themesave" => match first {
            Some(n) => Command::ThemeSave(n.to_string()),
            None => Command::Unknown(trimmed.to_string()),
        },
        "themes" | "themepicker" => Command::ThemeMenu,
        "themelist" => Command::ThemeList,
        "themedelete" | "themeremove" | "themedel" => match first {
            Some(n) => Command::ThemeDelete(n.to_string()),
            None => Command::Unknown(trimmed.to_string()),
        },
        "next" | "nextbuf" | "bn" => Command::BufferNext,
        "prev" | "prevbuf" | "bp" => Command::BufferPrev,
        "first" | "bfirst" => Command::BufferFirst,
        "last" | "blast" => Command::BufferLast,
        "buffers" | "ls" => Command::BufferList,
        "mark" | "m" => match first {
            Some(a) => match parse_register(a) {
                Some(c) if c.is_ascii_alphabetic() => Command::MarkSet(c),
                _ => Command::Unknown(trimmed.to_string()),
            },
            None => Command::MarkList,
        },
        "marks" => Command::MarkList,
        "goto_mark" | "gm" => match first.and_then(parse_register) {
            Some(c) if c.is_ascii_alphabetic() => Command::MarkGoto(c),
            _ => Command::Unknown(trimmed.to_string()),
        },
        "delmark" | "dm" => match first.and_then(parse_register) {
            Some(c) if c.is_ascii_alphabetic() => Command::MarkDelete(c),
            _ => Command::Unknown(trimmed.to_string()),
        },
        "registers" | "regs" => Command::RegisterList,
        "clearregs" => Command::RegisterClear,
        "date" => Command::InsertDate,
        "time" => Command::InsertTime,
        "uuid" => Command::InsertUuid,
        "pwd" => Command::ShowPwd,
        "cd" => {
            if args.is_empty() {
                Command::Unknown(trimmed.to_string())
            } else {
                Command::ChangeDir(args.join(" "))
            }
        }
        "shell" | "run" | "!" => {
            if args.is_empty() {
                Command::Unknown(trimmed.to_string())
            } else {
                Command::RunShell(args.join(" "))
            }
        }
        "findfile" | "ff" => Command::FindFile,
        "recent" | "recentfiles" => Command::RecentFiles,
        "sessionsave" => Command::SessionSave,
        "sessionrestore" | "sessionload" => Command::SessionRestore,
        "plugins" => Command::PluginList,
        "pluginreload" => Command::PluginReload,
        "plugindir" | "pluginpath" => Command::PluginDir,
        "pluginerrors" | "pluginerr" => Command::PluginErrors,
        "version" | "v" => Command::Version,
        "help" | "h" | "?" => Command::Help,
        "about" => Command::About,
        "set" => parse_set(&args, trimmed),
        _ => Command::Unknown(trimmed.to_string()),
    }
}

fn parse_set(args: &[&str], raw: &str) -> Command {
    if args.is_empty() {
        return Command::Unknown(raw.to_string());
    }
    let key = args[0];
    let val = args.get(1).copied();
    match key {
        "tab" | "tab_size" | "tabsize" => match val.and_then(parse_tab) {
            Some(n) => Command::SetTab(n),
            None => Command::Unknown(raw.to_string()),
        },
        "use_tabs" | "usetabs" | "expandtab" => match val.and_then(parse_bool) {
            Some(b) => Command::SetUseTabs(b),
            None => Command::Unknown(raw.to_string()),
        },
        "ai" | "autoindent" | "auto_indent" => match val.and_then(parse_bool) {
            Some(b) => Command::SetAutoIndent(b),
            None => Command::Unknown(raw.to_string()),
        },
        "si" | "smartindent" | "smart_indent" => match val.and_then(parse_bool) {
            Some(b) => Command::SetSmartIndent(b),
            None => Command::Unknown(raw.to_string()),
        },
        "gutter" | "show_gutter" | "number" | "nu" => match val.and_then(parse_bool) {
            Some(b) => Command::SetGutter(b),
            None => Command::Unknown(raw.to_string()),
        },
        "theme" => match val {
            Some(n) => Command::SetTheme(n.to_string()),
            None => Command::Unknown(raw.to_string()),
        },
        "backup" | "backup_enabled" => match val.and_then(parse_bool) {
            Some(b) => Command::SetBackup(b),
            None => Command::Unknown(raw.to_string()),
        },
        "backup_interval" | "backupinterval" => match val.and_then(parse_usize) {
            Some(n) if n >= 1 => Command::SetBackupInterval(n),
            _ => Command::Unknown(raw.to_string()),
        },
        "syntax" | "syntax_highlight" => match val.and_then(parse_bool) {
            Some(b) => Command::SetSyntax(b),
            None => Command::Unknown(raw.to_string()),
        },
        "mouse" | "mouse_enabled" => match val.and_then(parse_bool) {
            Some(b) => Command::SetMouse(b),
            None => Command::Unknown(raw.to_string()),
        },
        "plugins" | "plugins_enabled" => match val.and_then(parse_bool) {
            Some(b) => Command::SetPlugins(b),
            None => Command::Unknown(raw.to_string()),
        },
        "auto_pair" | "autopair" => match val.and_then(parse_bool) {
            Some(b) => Command::SetAutoPair(b),
            None => Command::Unknown(raw.to_string()),
        },
        "bracket_match" | "bracketmatch" => match val.and_then(parse_bool) {
            Some(b) => Command::SetBracketMatch(b),
            None => Command::Unknown(raw.to_string()),
        },
        "confirm_quit" | "confirmquit" => match val.and_then(parse_bool) {
            Some(b) => Command::SetConfirmQuit(b),
            None => Command::Unknown(raw.to_string()),
        },
        "trim_trailing" | "trimtrailing" | "trim_trailing_on_save" => {
            match val.and_then(parse_bool) {
                Some(b) => Command::SetTrimTrailing(b),
                None => Command::Unknown(raw.to_string()),
            }
        }
        "eol" | "line_ending" | "lineending" => match val.map(|s| s.to_lowercase()) {
            Some(s) if s == "auto" => Command::SetLineEnding("auto".into()),
            Some(s) if s == "lf" => Command::SetLineEnding("lf".into()),
            Some(s) if s == "crlf" => Command::SetLineEnding("crlf".into()),
            _ => Command::Unknown(raw.to_string()),
        },
        "case" | "case_sensitive" => match val.and_then(parse_bool) {
            Some(b) => Command::SetCaseSensitive(b),
            None => Command::Unknown(raw.to_string()),
        },
        "smartcase" | "smart_case" => match val.and_then(parse_bool) {
            Some(b) => Command::SetSmartCase(b),
            None => Command::Unknown(raw.to_string()),
        },
        "wrap" | "word_wrap" => match val.and_then(parse_bool) {
            Some(b) => Command::SetWordWrap(b),
            None => Command::Unknown(raw.to_string()),
        },
        "whitespace" | "show_whitespace" | "list" => match val.and_then(parse_bool) {
            Some(b) => Command::SetWhitespace(b),
            None => Command::Unknown(raw.to_string()),
        },
        "highlight_line" | "cursorline" | "cul" => match val.and_then(parse_bool) {
            Some(b) => Command::SetHighlightLine(b),
            None => Command::Unknown(raw.to_string()),
        },
        "tabbar" | "tab_bar" | "show_tab_bar" => match val.and_then(parse_bool) {
            Some(b) => Command::SetTabBar(b),
            None => Command::Unknown(raw.to_string()),
        },
        "session_restore" | "session" => match val.and_then(parse_bool) {
            Some(b) => Command::SetSessionRestore(b),
            None => Command::Unknown(raw.to_string()),
        },
        _ => Command::Unknown(raw.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Commands: w [file] saveas <file> q wq x | open <f> new [f] close [!] reload | \
find [pat] replace <p> <r> | goto <n> gocol <n> | stats wc | undo redo | \
y [reg] d [reg] p [reg] | dl dup moveup movedown join dw db | \
tc upper lower trim sort reverse strip indent unindent comment | expandtabs retab | \
theme <name> themes themelist themedel <n> themesave <n> | \
next prev first last buffers close | mark <a-z> marks gm <A-Z> delmark <a-z> | \
registers clearregs | date time uuid | pwd cd shell | findfile recent | \
sessionsave sessionrestore | plugins pluginreload plugindir pluginerrors | \
version help about | \
set tab N use_tabs ai si gutter theme backup backup_interval syntax mouse plugins \
auto_pair bracket_match confirm_quit trim_trailing eol case smartcase wrap whitespace \
highlight_line tabbar session_restore | \
Paths starting with ~ resolve to home directory"
}

pub fn help_lines() -> Vec<String> {
    vec![
        "── FILE ──".to_string(),
        "  w [file]          save (prompts for name if unnamed)".to_string(),
        "  saveas <file>     save under a new name".to_string(),
        "  q, quit           quit (q! forces)".to_string(),
        "  wq, x             save and quit".to_string(),
        "  open <file>       open file in new tab".to_string(),
        "  new [file]        new buffer (with optional filename)".to_string(),
        "  close, close!     close tab (close! discards changes)".to_string(),
        "  reload            reload from disk (reload! forces)".to_string(),
        "  findfile, ff      open file picker".to_string(),
        "  recent            recent files picker".to_string(),
        "  sessionsave       save session".to_string(),
        "  sessionrestore    restore session".to_string(),
        "  ~ expands to home directory in all paths".to_string(),
        String::new(),
        "── EDIT ──".to_string(),
        "  undo, u           undo".to_string(),
        "  redo, r           redo".to_string(),
        "  y [reg]           yank line or selection".to_string(),
        "  d [reg]           delete line or selection".to_string(),
        "  p [reg]           paste".to_string(),
        "  dl                delete current line".to_string(),
        "  dup               duplicate line".to_string(),
        "  moveup            move line up".to_string(),
        "  movedown          move line down".to_string(),
        "  join, j           join with next line".to_string(),
        "  dw                delete word forward".to_string(),
        "  db                delete word backward".to_string(),
        "  tc                toggle case at cursor".to_string(),
        String::new(),
        "── BLOCK ──".to_string(),
        "  upper             uppercase selection/line".to_string(),
        "  lower             lowercase selection/line".to_string(),
        "  trim              trim trailing whitespace".to_string(),
        "  sort              sort lines".to_string(),
        "  reverse           reverse lines".to_string(),
        "  strip             strip comments".to_string(),
        "  indent            indent lines".to_string(),
        "  unindent          unindent lines".to_string(),
        "  comment           toggle comment".to_string(),
        "  expandtabs        convert tabs to spaces".to_string(),
        "  retab             spaces to tabs or back".to_string(),
        String::new(),
        "── SEARCH ──".to_string(),
        "  find [pat], search  start search (or search directly)".to_string(),
        "  replace <p> <r>   replace pattern".to_string(),
        "  goto <n>          go to line N".to_string(),
        "  gocol <n>         go to column N".to_string(),
        String::new(),
        "── THEME ──".to_string(),
        "  theme <name>      switch theme".to_string(),
        "  themes            theme picker".to_string(),
        "  themelist         list all themes".to_string(),
        "  themedel <name>   delete user theme".to_string(),
        "  themesave <name>  save current theme".to_string(),
        String::new(),
        "── BUFFER ──".to_string(),
        "  next, bn          next buffer".to_string(),
        "  prev, bp          previous buffer".to_string(),
        "  first, last       first / last buffer".to_string(),
        "  buffers, ls       buffer list".to_string(),
        String::new(),
        "── MARKS ──".to_string(),
        "  mark <c>, m <c>   set mark (a-z)".to_string(),
        "  marks             list marks".to_string(),
        "  gm <c>            jump to mark".to_string(),
        "  delmark <c>       delete mark".to_string(),
        String::new(),
        "── REGISTERS ──".to_string(),
        "  registers, regs   list registers".to_string(),
        "  clearregs         clear all registers".to_string(),
        String::new(),
        "── INSERT ──".to_string(),
        "  date              insert today's date".to_string(),
        "  time              insert current time".to_string(),
        "  uuid              insert uuid v4".to_string(),
        String::new(),
        "── FILESYSTEM ──".to_string(),
        "  pwd               show cwd".to_string(),
        "  cd <dir>          change directory".to_string(),
        "  shell <cmd>       run shell command".to_string(),
        "  ! <cmd>           run shell command".to_string(),
        String::new(),
        "── PLUGINS ──".to_string(),
        "  plugins           list plugins".to_string(),
        "  pluginreload      reload plugins".to_string(),
        "  plugindir         show plugin search paths".to_string(),
        "  pluginerrors      show plugin load errors".to_string(),
        String::new(),
        "── SETTINGS ──".to_string(),
        "  set tab N             tab size 1-16".to_string(),
        "  set use_tabs on/off   use tabs".to_string(),
        "  set ai on/off         auto-indent".to_string(),
        "  set si on/off         smart indent".to_string(),
        "  set gutter on/off     line numbers".to_string(),
        "  set theme <name>      set theme".to_string(),
        "  set backup on/off     backups".to_string(),
        "  set backup_interval N backup interval".to_string(),
        "  set syntax on/off     syntax highlight".to_string(),
        "  set mouse on/off      mouse support".to_string(),
        "  set plugins on/off    plugin system".to_string(),
        "  set auto_pair on/off  auto-pair".to_string(),
        "  set bracket_match on/off  bracket match".to_string(),
        "  set confirm_quit on/off  confirm quit".to_string(),
        "  set trim_trailing on/off  trim trailing".to_string(),
        "  set eol lf|crlf|auto  line endings".to_string(),
        "  set case on/off       case sensitive".to_string(),
        "  set smartcase on/off  smart case".to_string(),
        "  set wrap on/off       word wrap".to_string(),
        "  set whitespace on/off show whitespace".to_string(),
        "  set highlight_line on/off  highlight line".to_string(),
        "  set tabbar on/off     tab bar".to_string(),
        "  set session_restore on/off  session".to_string(),
        String::new(),
        "── MISC ──".to_string(),
        "  version, v        show version".to_string(),
        "  help, h, ?        show this help".to_string(),
        "  about             about craye".to_string(),
        "  stats             file statistics".to_string(),
        "  wc                word count".to_string(),
        String::new(),
        "── KEYBINDINGS ──".to_string(),
        "  i a I A           enter insert mode".to_string(),
        "  Esc               back to normal mode".to_string(),
        "  v / V             visual / visual-block".to_string(),
        "  h j k l           move cursor".to_string(),
        "  w b e             word motion".to_string(),
        "  0 ^ $             line start/end".to_string(),
        "  g / G             top / bottom".to_string(),
        "  d / y             delete / yank line".to_string(),
        "  p / P             paste after / before".to_string(),
        "  J                 join lines".to_string(),
        "  o / O             open line below/above".to_string(),
        "  u / Ctrl-R        undo / redo".to_string(),
        "  ~                 toggle case".to_string(),
        "  m / '             set / jump mark".to_string(),
        "  :                 enter command mode".to_string(),
        "  /                 enter search mode".to_string(),
        "  n / N             next / previous match".to_string(),
        "  Ctrl-N / Ctrl-B   next / previous tab".to_string(),
        "  Ctrl-Q            quit".to_string(),
        "  Ctrl-S            save".to_string(),
        "  Ctrl-Z / Ctrl-R   undo / redo".to_string(),
    ]
}

pub fn comment_prefix(filename: &str) -> &'static str {
    crate::buffer::comment_prefix_for(filename)
}
