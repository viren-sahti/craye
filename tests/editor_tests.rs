use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use craye::config::Config;
use craye::editor::Editor;
use craye::mode::{MenuKind, Mode};
use craye::screen::Selection;

static ENV: OnceLock<()> = OnceLock::new();

fn setup_env() {
    ENV.get_or_init(|| {
        let base = std::env::temp_dir().join(format!("craye_test_{}", std::process::id()));
        let home = base.join("home");
        let _ = fs::create_dir_all(&home);
        let _ = fs::create_dir_all(base.join("config"));
        let _ = fs::create_dir_all(base.join("data"));
        let _ = fs::create_dir_all(base.join("state"));
        let _ = fs::create_dir_all(base.join("cache"));
        std::env::set_var("HOME", &home);
        std::env::set_var("USERPROFILE", &home);
        std::env::set_var("XDG_CONFIG_HOME", base.join("config"));
        std::env::set_var("XDG_DATA_HOME", base.join("data"));
        std::env::set_var("XDG_STATE_HOME", base.join("state"));
        std::env::set_var("XDG_CACHE_HOME", base.join("cache"));
        std::env::set_var("APPDATA", base.join("appdata"));
    });
}

fn key(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)
}

fn special(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn ctrl(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
}

fn esc() -> KeyEvent {
    special(KeyCode::Esc)
}

fn enter() -> KeyEvent {
    special(KeyCode::Enter)
}

fn tmp_path(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let mut p = std::env::temp_dir();
    p.push(format!(
        "craye_edtest_{}_{}_{}",
        name,
        std::process::id(),
        nanos
    ));
    p
}

fn test_config() -> Config {
    setup_env();
    Config {
        plugins_enabled: false,
        session_restore: false,
        backup_enabled: false,
        ..Default::default()
    }
}

fn new_editor() -> Editor {
    Editor::new(test_config(), &[]).unwrap()
}

fn type_in_insert(ed: &mut Editor, text: &str) {
    ed.handle_key(key('i')).unwrap();
    for c in text.chars() {
        ed.handle_key(key(c)).unwrap();
    }
    ed.handle_key(esc()).unwrap();
}

fn send_command(ed: &mut Editor, cmd: &str) {
    ed.handle_key(key(':')).unwrap();
    for c in cmd.chars() {
        ed.handle_key(key(c)).unwrap();
    }
    ed.handle_key(enter()).unwrap();
}

fn type_input(ed: &mut Editor, text: &str) {
    for c in text.chars() {
        ed.handle_key(key(c)).unwrap();
    }
    ed.handle_key(enter()).unwrap();
}

#[test]
fn new_editor_has_empty_tab() {
    let ed = new_editor();
    assert_eq!(ed.tabs.len(), 1);
    assert_eq!(ed.tabs[0].buffer.num_lines(), 1);
    assert!(!ed.quit);
    assert_eq!(ed.mode, Mode::Normal);
}

#[test]
fn new_editor_opens_file() {
    let path = tmp_path("open");
    fs::write(&path, "hello\nworld\n").unwrap();
    let ed = Editor::new(test_config(), &[path.to_string_lossy().to_string()]).unwrap();
    assert_eq!(ed.tabs.len(), 1);
    assert_eq!(ed.tabs[0].buffer.lines, vec!["hello", "world"]);
    let _ = fs::remove_file(&path);
}

#[test]
fn insert_mode_typing() {
    let mut ed = new_editor();
    type_in_insert(&mut ed, "hello");
    assert_eq!(ed.tabs[0].buffer.line(0), Some("hello"));
    assert_eq!(ed.tabs[0].cursor.cx, 5);
    assert_eq!(ed.mode, Mode::Normal);
}

#[test]
fn insert_mode_multiple_lines() {
    let mut ed = new_editor();
    ed.handle_key(key('i')).unwrap();
    for c in "hello".chars() {
        ed.handle_key(key(c)).unwrap();
    }
    ed.handle_key(enter()).unwrap();
    for c in "world".chars() {
        ed.handle_key(key(c)).unwrap();
    }
    ed.handle_key(esc()).unwrap();
    assert_eq!(ed.tabs[0].buffer.lines, vec!["hello", "world"]);
}

#[test]
fn auto_pair_parens() {
    let mut ed = new_editor();
    ed.handle_key(key('i')).unwrap();
    ed.handle_key(key('(')).unwrap();
    ed.handle_key(esc()).unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("()"));
    assert_eq!(ed.tabs[0].cursor.cx, 1);
}

#[test]
fn auto_pair_skip_close() {
    let mut ed = new_editor();
    ed.handle_key(key('i')).unwrap();
    ed.handle_key(key('(')).unwrap();
    ed.handle_key(key(')')).unwrap();
    ed.handle_key(esc()).unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("()"));
    assert_eq!(ed.tabs[0].cursor.cx, 2);
}

#[test]
fn auto_pair_braces() {
    let mut ed = new_editor();
    ed.handle_key(key('i')).unwrap();
    ed.handle_key(key('{')).unwrap();
    ed.handle_key(esc()).unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("{}"));
}

#[test]
fn backspace_deletes_char() {
    let mut ed = new_editor();
    type_in_insert(&mut ed, "abc");
    ed.handle_key(key('i')).unwrap();
    ed.handle_key(special(KeyCode::Backspace)).unwrap();
    ed.handle_key(esc()).unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("ab"));
}

#[test]
fn backspace_at_start_joins_lines() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello".into(), "world".into()];
    ed.tabs[0].buffer.reset_history();
    ed.tabs[0].cursor.cy = 1;
    ed.tabs[0].cursor.cx = 0;
    ed.handle_key(key('i')).unwrap();
    ed.handle_key(special(KeyCode::Backspace)).unwrap();
    ed.handle_key(esc()).unwrap();
    assert_eq!(ed.tabs[0].buffer.lines, vec!["helloworld"]);
    assert_eq!(ed.tabs[0].cursor.cy, 0);
}

#[test]
fn delete_char_forward() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello".into()];
    ed.tabs[0].buffer.reset_history();
    ed.tabs[0].cursor.cx = 1;
    ed.handle_key(key('x')).unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("hllo"));
}

#[test]
fn normal_mode_x_deletes_char() {
    let mut ed = new_editor();
    type_in_insert(&mut ed, "hello");
    ed.tabs[0].cursor.cx = 0;
    ed.handle_key(key('x')).unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("ello"));
}

#[test]
fn ctrl_z_undo() {
    let mut ed = new_editor();
    type_in_insert(&mut ed, "abc");
    ed.handle_key(ctrl('z')).unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("ab"));
    ed.handle_key(ctrl('z')).unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("a"));
}

#[test]
fn ctrl_r_redo() {
    let mut ed = new_editor();
    type_in_insert(&mut ed, "abc");
    ed.handle_key(ctrl('z')).unwrap();
    ed.handle_key(ctrl('r')).unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("abc"));
}

#[test]
fn arrow_keys_move_cursor() {
    let mut ed = new_editor();
    type_in_insert(&mut ed, "abc");
    ed.handle_key(special(KeyCode::Left)).unwrap();
    assert_eq!(ed.tabs[0].cursor.cx, 2);
    ed.handle_key(special(KeyCode::Right)).unwrap();
    assert_eq!(ed.tabs[0].cursor.cx, 3);
}

#[test]
fn h_j_k_l_move_cursor() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello".into(), "world".into()];
    ed.tabs[0].buffer.reset_history();
    ed.tabs[0].cursor.cy = 0;
    ed.tabs[0].cursor.cx = 3;
    ed.handle_key(key('l')).unwrap();
    assert_eq!(ed.tabs[0].cursor.cx, 4);
    ed.handle_key(key('h')).unwrap();
    assert_eq!(ed.tabs[0].cursor.cx, 3);
    ed.handle_key(key('j')).unwrap();
    assert_eq!(ed.tabs[0].cursor.cy, 1);
    ed.handle_key(key('k')).unwrap();
    assert_eq!(ed.tabs[0].cursor.cy, 0);
}

#[test]
fn up_down_preserves_column() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello".into(), "hi".into(), "world".into()];
    ed.tabs[0].buffer.reset_history();
    ed.tabs[0].cursor.cy = 0;
    ed.tabs[0].cursor.cx = 3;
    ed.handle_key(key('j')).unwrap();
    assert_eq!(ed.tabs[0].cursor.cx, 2);
    assert_eq!(ed.tabs[0].cursor.cy, 1);
    ed.handle_key(key('j')).unwrap();
    assert_eq!(ed.tabs[0].cursor.cx, 3);
    assert_eq!(ed.tabs[0].cursor.cy, 2);
}

#[test]
fn word_motion_w() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello world foo".into()];
    ed.tabs[0].buffer.reset_history();
    ed.handle_key(key('w')).unwrap();
    assert_eq!(ed.tabs[0].cursor.cx, 6);
    ed.handle_key(key('w')).unwrap();
    assert_eq!(ed.tabs[0].cursor.cx, 12);
}

#[test]
fn word_motion_b() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello world foo".into()];
    ed.tabs[0].buffer.reset_history();
    ed.tabs[0].cursor.cx = 12;
    ed.handle_key(key('b')).unwrap();
    assert_eq!(ed.tabs[0].cursor.cx, 6);
}

#[test]
fn goto_line_bottom() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["a".into(), "b".into(), "c".into()];
    ed.tabs[0].buffer.reset_history();
    ed.handle_key(key('G')).unwrap();
    assert_eq!(ed.tabs[0].cursor.cy, 2);
}

#[test]
fn goto_line_top() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["a".into(), "b".into(), "c".into()];
    ed.tabs[0].buffer.reset_history();
    ed.tabs[0].cursor.cy = 2;
    ed.handle_key(key('g')).unwrap();
    ed.handle_key(key('g')).unwrap();
    assert_eq!(ed.tabs[0].cursor.cy, 0);
}

#[test]
fn home_and_end_keys() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello".into()];
    ed.tabs[0].buffer.reset_history();
    ed.tabs[0].cursor.cx = 3;
    ed.handle_key(key('0')).unwrap();
    assert_eq!(ed.tabs[0].cursor.cx, 0);
    ed.handle_key(key('$')).unwrap();
    assert_eq!(ed.tabs[0].cursor.cx, 5);
}

#[test]
fn visual_mode_toggle() {
    let mut ed = new_editor();
    assert_eq!(ed.mode, Mode::Normal);
    ed.handle_key(key('v')).unwrap();
    assert_eq!(ed.mode, Mode::Visual);
    assert!(ed.selection.is_some());
    ed.handle_key(esc()).unwrap();
    assert_eq!(ed.mode, Mode::Normal);
    assert!(ed.selection.is_none());
}

#[test]
fn visual_mode_block_toggle() {
    let mut ed = new_editor();
    ed.handle_key(key('V')).unwrap();
    assert_eq!(ed.mode, Mode::VisualBlock);
}

#[test]
fn visual_mode_yank_and_paste() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello world".into()];
    ed.tabs[0].buffer.reset_history();
    ed.handle_key(key('v')).unwrap();
    for _ in 0..3 {
        ed.handle_key(special(KeyCode::Right)).unwrap();
    }
    ed.handle_key(key('y')).unwrap();
    assert_eq!(ed.mode, Mode::Normal);
    ed.tabs[0].cursor.cx = 0;
    ed.handle_key(key('p')).unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("helhello world"));
}

#[test]
fn visual_mode_cut() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello world".into()];
    ed.tabs[0].buffer.reset_history();
    ed.handle_key(key('v')).unwrap();
    for _ in 0..4 {
        ed.handle_key(special(KeyCode::Right)).unwrap();
    }
    ed.handle_key(key('d')).unwrap();
    assert_eq!(ed.mode, Mode::Normal);
    assert_eq!(ed.tabs[0].buffer.line(0), Some("o world"));
}

#[test]
fn insert_char_visual_replaces_selection() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello world".into()];
    ed.tabs[0].buffer.reset_history();
    ed.mode = Mode::Visual;
    ed.selection = Some(Selection {
        start_x: 0,
        start_y: 0,
        end_x: 5,
        end_y: 0,
    });
    ed.insert_char('X').unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("X world"));
    assert!(ed.selection.is_none());
}

#[test]
fn command_d_with_selection_yanks_selection() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello world".into()];
    ed.tabs[0].buffer.reset_history();
    ed.mode = Mode::Visual;
    ed.selection = Some(Selection {
        start_x: 0,
        start_y: 0,
        end_x: 5,
        end_y: 0,
    });
    send_command(&mut ed, "d");
    assert_eq!(ed.tabs[0].buffer.line(0), Some(" world"));
    assert_eq!(
        ed.registers.get(None).map(|r| r.as_string()),
        Some("hello".to_string())
    );
    assert!(ed.selection.is_none());
}

#[test]
fn command_db_cross_line_joins() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["first".into(), "second".into()];
    ed.tabs[0].buffer.reset_history();
    ed.tabs[0].cursor.cy = 1;
    ed.tabs[0].cursor.cx = 0;
    send_command(&mut ed, "db");
    assert_eq!(ed.tabs[0].buffer.lines, vec!["second"]);
}

#[test]
fn yy_yank_line() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello".into(), "world".into()];
    ed.tabs[0].buffer.reset_history();
    ed.handle_key(key('y')).unwrap();
    ed.handle_key(key('y')).unwrap();
    ed.handle_key(key('p')).unwrap();
    assert_eq!(ed.tabs[0].buffer.lines, vec!["hello", "hello", "world"]);
}

#[test]
fn dd_delete_line() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["a".into(), "b".into(), "c".into()];
    ed.tabs[0].buffer.reset_history();
    ed.tabs[0].cursor.cy = 1;
    ed.handle_key(key('d')).unwrap();
    ed.handle_key(key('d')).unwrap();
    assert_eq!(ed.tabs[0].buffer.lines, vec!["a", "c"]);
}

#[test]
fn p_paste_below() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["a".into(), "b".into()];
    ed.tabs[0].buffer.reset_history();
    ed.handle_key(key('y')).unwrap();
    ed.handle_key(key('y')).unwrap();
    ed.handle_key(key('p')).unwrap();
    assert_eq!(ed.tabs[0].buffer.lines, vec!["a", "a", "b"]);
}

#[test]
fn shift_p_paste_above() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["a".into(), "b".into()];
    ed.tabs[0].buffer.reset_history();
    ed.tabs[0].cursor.cy = 1;
    ed.handle_key(key('y')).unwrap();
    ed.handle_key(key('y')).unwrap();
    ed.handle_key(key('P')).unwrap();
    assert_eq!(ed.tabs[0].buffer.lines, vec!["a", "b", "b"]);
}

#[test]
fn shift_j_joins_lines() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello".into(), "world".into()];
    ed.tabs[0].buffer.reset_history();
    ed.handle_key(key('J')).unwrap();
    assert_eq!(ed.tabs[0].buffer.lines, vec!["helloworld"]);
}

#[test]
fn o_opens_line_below() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello".into()];
    ed.tabs[0].buffer.reset_history();
    ed.handle_key(key('o')).unwrap();
    assert_eq!(ed.mode, Mode::Insert);
    ed.handle_key(key('w')).unwrap();
    ed.handle_key(esc()).unwrap();
    assert_eq!(ed.tabs[0].buffer.lines, vec!["hello", "w"]);
}

#[test]
fn shift_o_opens_line_above() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello".into()];
    ed.tabs[0].buffer.reset_history();
    ed.handle_key(key('O')).unwrap();
    ed.handle_key(key('w')).unwrap();
    ed.handle_key(esc()).unwrap();
    assert_eq!(ed.tabs[0].buffer.lines, vec!["w", "hello"]);
}

#[test]
fn command_quit_clean() {
    let mut ed = new_editor();
    assert!(!ed.quit);
    send_command(&mut ed, "q");
    assert!(ed.quit);
}

#[test]
fn command_quit_dirty_refuses() {
    let mut ed = new_editor();
    type_in_insert(&mut ed, "x");
    assert!(ed.tabs[0].buffer.dirty);
    send_command(&mut ed, "q");
    assert!(!ed.quit);
}

#[test]
fn command_quit_force() {
    let mut ed = new_editor();
    type_in_insert(&mut ed, "x");
    send_command(&mut ed, "q!");
    assert!(ed.quit);
}

#[test]
fn command_save_and_quit() {
    let path = tmp_path("wq");
    let path_str = path.to_string_lossy().to_string();

    let mut ed = Editor::new(test_config(), std::slice::from_ref(&path_str)).unwrap();
    type_in_insert(&mut ed, "hi");
    send_command(&mut ed, "wq");
    assert!(ed.quit);
    assert_eq!(fs::read_to_string(&path).unwrap(), "hi");
    let _ = fs::remove_file(&path);
}

#[test]
fn command_save_no_filename() {
    let mut ed = new_editor();
    type_in_insert(&mut ed, "x");
    send_command(&mut ed, "w");
    assert_eq!(ed.mode, Mode::Input);
    assert!(ed.status.contains("Filename"));
}

#[test]
fn command_save_no_filename_enter_creates_file() {
    let path = tmp_path("prompt_save");
    let path_str = path.to_string_lossy().to_string();
    let mut ed = new_editor();
    type_in_insert(&mut ed, "hello prompt");
    send_command(&mut ed, "w");
    assert_eq!(ed.mode, Mode::Input);
    type_input(&mut ed, &path_str);
    assert_eq!(ed.mode, Mode::Normal);
    assert_eq!(fs::read_to_string(&path).unwrap(), "hello prompt");
    let _ = fs::remove_file(&path);
}

#[test]
fn command_save_prompt_escape_cancels() {
    let mut ed = new_editor();
    type_in_insert(&mut ed, "x");
    send_command(&mut ed, "w");
    assert_eq!(ed.mode, Mode::Input);
    ed.handle_key(esc()).unwrap();
    assert_eq!(ed.mode, Mode::Normal);
    assert_eq!(ed.tabs[0].filename, "");
}

#[test]
fn command_save_with_filename() {
    let path = tmp_path("w_filename");
    let path_str = path.to_string_lossy().to_string();
    let mut ed = new_editor();
    type_in_insert(&mut ed, "content");
    send_command(&mut ed, &format!("w {}", path_str));
    assert_eq!(ed.mode, Mode::Normal);
    assert_eq!(fs::read_to_string(&path).unwrap(), "content");
    assert_eq!(ed.tabs[0].filename, path_str);
    let _ = fs::remove_file(&path);
}

#[test]
fn command_saveas() {
    let path = tmp_path("saveas");
    let path_str = path.to_string_lossy().to_string();
    let mut ed = new_editor();
    type_in_insert(&mut ed, "save as content");
    send_command(&mut ed, &format!("saveas {}", path_str));
    assert_eq!(fs::read_to_string(&path).unwrap(), "save as content");
    assert_eq!(ed.tabs[0].filename, path_str);
    let _ = fs::remove_file(&path);
}

#[test]
fn command_new_with_filename() {
    let path = tmp_path("new_named");
    let path_str = path.to_string_lossy().to_string();
    let mut ed = new_editor();
    send_command(&mut ed, &format!("new {}", path_str));
    assert_eq!(ed.tabs.len(), 2);
    assert_eq!(ed.tabs[1].filename, path_str);
    assert_eq!(ed.active_tab, 1);
}

#[test]
fn command_new_without_filename() {
    let mut ed = new_editor();
    send_command(&mut ed, "new");
    assert_eq!(ed.tabs.len(), 2);
    assert_eq!(ed.tabs[1].filename, "");
}

#[test]
fn command_save_creates_missing_directories() {
    let base = tmp_path("nested");
    let nested = base.join("deep").join("dir").join("file.txt");
    let nested_str = nested.to_string_lossy().to_string();
    let mut ed = new_editor();
    type_in_insert(&mut ed, "nested save");
    send_command(&mut ed, &format!("w {}", nested_str));
    assert_eq!(fs::read_to_string(&nested).unwrap(), "nested save");
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn command_goto() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["a".into(), "b".into(), "c".into()];
    ed.tabs[0].buffer.reset_history();
    send_command(&mut ed, "goto 2");
    assert_eq!(ed.tabs[0].cursor.cy, 1);
    send_command(&mut ed, "goto 1");
    assert_eq!(ed.tabs[0].cursor.cy, 0);
}

#[test]
fn command_goto_out_of_range() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["a".into()];
    ed.tabs[0].buffer.reset_history();
    send_command(&mut ed, "goto 99");
    assert!(ed.status.contains("out of range"));
}

#[test]
fn command_sort() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["c".into(), "a".into(), "b".into()];
    ed.tabs[0].buffer.reset_history();
    send_command(&mut ed, "sort");
    assert_eq!(ed.tabs[0].buffer.lines, vec!["a", "b", "c"]);
}

#[test]
fn command_upper() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello".into()];
    ed.tabs[0].buffer.reset_history();
    send_command(&mut ed, "upper");
    assert_eq!(ed.tabs[0].buffer.line(0), Some("HELLO"));
}

#[test]
fn command_comment() {
    let mut ed = new_editor();
    ed.tabs[0].filename = "test.rs".into();
    ed.tabs[0].buffer.lines = vec!["let x = 1;".into()];
    ed.tabs[0].buffer.reset_history();
    send_command(&mut ed, "comment");
    assert_eq!(ed.tabs[0].buffer.line(0), Some("// let x = 1;"));
    send_command(&mut ed, "comment");
    assert_eq!(ed.tabs[0].buffer.line(0), Some("let x = 1;"));
}

#[test]
fn command_undo_after_sort() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["c".into(), "a".into(), "b".into()];
    ed.tabs[0].buffer.reset_history();
    send_command(&mut ed, "sort");
    assert_eq!(ed.tabs[0].buffer.lines, vec!["a", "b", "c"]);
    send_command(&mut ed, "undo");
    assert_eq!(ed.tabs[0].buffer.lines, vec!["c", "a", "b"]);
}

#[test]
fn command_stats() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello world".into(), "foo".into()];
    ed.tabs[0].buffer.reset_history();
    send_command(&mut ed, "stats");
    assert!(ed.status.contains("Lines: 2"));
    assert!(ed.status.contains("Words: 3"));
}

#[test]
fn command_open_creates_tab() {
    let path = tmp_path("open_new");
    fs::write(&path, "content").unwrap();
    let path_str = path.to_string_lossy().to_string();

    let mut ed = new_editor();
    assert_eq!(ed.tabs.len(), 1);
    send_command(&mut ed, &format!("open {}", path_str));
    assert_eq!(ed.tabs.len(), 2);
    assert_eq!(ed.tabs[1].buffer.lines, vec!["content"]);
    let _ = fs::remove_file(&path);
}

#[test]
fn command_open_dedupes_by_path() {
    let path = tmp_path("open_dedupe");
    fs::write(&path, "content").unwrap();
    let path_str = path.to_string_lossy().to_string();

    let mut ed = new_editor();
    send_command(&mut ed, &format!("open {}", path_str));
    assert_eq!(ed.tabs.len(), 2);
    assert_eq!(ed.active_tab, 1);

    send_command(&mut ed, &format!("open {}", path_str));
    assert_eq!(ed.tabs.len(), 2);
    assert_eq!(ed.active_tab, 1);

    let _ = fs::remove_file(&path);
}

#[test]
fn command_open_directory_does_not_create_tab() {
    let dir = tmp_path("open_dir");
    fs::create_dir_all(&dir).unwrap();
    let dir_str = dir.to_string_lossy().to_string();

    let mut ed = new_editor();
    let before = ed.tabs.len();
    send_command(&mut ed, &format!("open {}", dir_str));
    assert_eq!(ed.tabs.len(), before);
    assert!(ed.status.contains("failed"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn command_reload_refuses_dirty() {
    let path = tmp_path("reload_dirty");
    fs::write(&path, "original").unwrap();
    let path_str = path.to_string_lossy().to_string();

    let mut ed = Editor::new(test_config(), std::slice::from_ref(&path_str)).unwrap();
    type_in_insert(&mut ed, "modified ");
    assert!(ed.tabs[0].buffer.dirty);

    send_command(&mut ed, "reload");
    assert!(ed.tabs[0].buffer.dirty);
    assert_eq!(ed.tabs[0].buffer.line(0), Some("modified original"));
    assert!(ed.status.contains("Unsaved"));

    let _ = fs::remove_file(&path);
}

#[test]
fn command_reload_force_discards_changes() {
    let path = tmp_path("reload_force");
    fs::write(&path, "original").unwrap();
    let path_str = path.to_string_lossy().to_string();

    let mut ed = Editor::new(test_config(), std::slice::from_ref(&path_str)).unwrap();
    type_in_insert(&mut ed, "modified ");
    assert!(ed.tabs[0].buffer.dirty);

    send_command(&mut ed, "reload!");
    assert!(!ed.tabs[0].buffer.dirty);
    assert_eq!(ed.tabs[0].buffer.line(0), Some("original"));

    let _ = fs::remove_file(&path);
}

#[test]
fn command_next_prev_tabs() {
    let path1 = tmp_path("tab1");
    let path2 = tmp_path("tab2");
    fs::write(&path1, "one").unwrap();
    fs::write(&path2, "two").unwrap();
    let p1 = path1.to_string_lossy().to_string();
    let p2 = path2.to_string_lossy().to_string();

    let mut ed = new_editor();
    send_command(&mut ed, &format!("open {}", p1));
    send_command(&mut ed, &format!("open {}", p2));
    assert_eq!(ed.tabs.len(), 3);
    assert_eq!(ed.active_tab, 2);

    ed.handle_key(ctrl('b')).unwrap();
    assert_eq!(ed.active_tab, 1);
    ed.handle_key(ctrl('n')).unwrap();
    assert_eq!(ed.active_tab, 2);

    let _ = fs::remove_file(&path1);
    let _ = fs::remove_file(&path2);
}

#[test]
fn command_close_clean() {
    let path = tmp_path("close");
    fs::write(&path, "x").unwrap();
    let p = path.to_string_lossy().to_string();

    let mut ed = new_editor();
    send_command(&mut ed, &format!("open {}", p));
    assert_eq!(ed.tabs.len(), 2);
    send_command(&mut ed, "close");
    assert_eq!(ed.tabs.len(), 1);

    let _ = fs::remove_file(&path);
}

#[test]
fn command_close_dirty_refuses() {
    let path = tmp_path("close_dirty");
    fs::write(&path, "x").unwrap();
    let p = path.to_string_lossy().to_string();

    let mut ed = new_editor();
    send_command(&mut ed, &format!("open {}", p));
    type_in_insert(&mut ed, "changed");
    assert!(ed.tabs[ed.active_tab].buffer.dirty);
    send_command(&mut ed, "close");
    assert_eq!(ed.tabs.len(), 2);

    let _ = fs::remove_file(&path);
}

#[test]
fn command_unknown_sets_status() {
    let mut ed = new_editor();
    send_command(&mut ed, "zzzzz");
    assert!(ed.status.contains("Unknown"));
}

#[test]
fn command_version() {
    let mut ed = new_editor();
    send_command(&mut ed, "version");
    assert!(ed.status.contains("Craye"));
    assert!(ed.status.contains("0.1.0"));
}

#[test]
fn command_help() {
    let mut ed = new_editor();
    send_command(&mut ed, "help");
    assert_eq!(ed.menu_kind, MenuKind::Help);
    assert_ne!(ed.menu_items, Vec::<String>::new());
}

#[test]
fn command_date_and_time() {
    let mut ed = new_editor();
    send_command(&mut ed, "date");
    let d = ed.tabs[0].buffer.line(0).unwrap_or("").to_string();
    assert!(d.len() >= 8);
    assert!(d.chars().any(|c| c == '-'));

    let mut ed2 = new_editor();
    send_command(&mut ed2, "time");
    let t = ed2.tabs[0].buffer.line(0).unwrap_or("").to_string();
    assert!(t.chars().any(|c| c == ':'));
}

#[test]
fn command_uuid_generates() {
    let mut ed = new_editor();
    send_command(&mut ed, "uuid");
    let u = ed.tabs[0].buffer.line(0).unwrap_or("").to_string();
    assert_eq!(u.len(), 36);
    assert_eq!(u.chars().filter(|&c| c == '-').count(), 4);
}

#[test]
fn command_cut_line() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello".into()];
    ed.tabs[0].buffer.reset_history();
    send_command(&mut ed, "cut");
    assert_eq!(ed.tabs[0].buffer.line(0), Some(""));
    assert_eq!(
        ed.registers.get(None).map(|r| r.as_string()),
        Some("hello".to_string())
    );
}

#[test]
fn command_copy_paste() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello".into()];
    ed.tabs[0].buffer.reset_history();
    send_command(&mut ed, "copy");
    send_command(&mut ed, "paste");
    assert_eq!(ed.tabs[0].buffer.lines, vec!["hello", "hello"]);
}

#[test]
fn command_replace() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["foo bar foo".into()];
    ed.tabs[0].buffer.reset_history();
    send_command(&mut ed, "replace foo baz");
    assert_eq!(ed.tabs[0].buffer.line(0), Some("baz bar baz"));
}

#[test]
fn command_replace_no_match() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello".into()];
    ed.tabs[0].buffer.reset_history();
    send_command(&mut ed, "replace xyz abc");
    assert!(ed.status.contains("No"));
}

#[test]
fn insert_tab_spaces() {
    let mut ed = new_editor();
    ed.handle_key(key('i')).unwrap();
    ed.handle_key(special(KeyCode::Tab)).unwrap();
    ed.handle_key(esc()).unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("    "));
    assert_eq!(ed.tabs[0].cursor.cx, 4);
}

#[test]
fn search_find_next() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["foo".into(), "bar".into(), "foo baz".into()];
    ed.tabs[0].buffer.reset_history();
    ed.handle_key(key('/')).unwrap();
    for c in "foo".chars() {
        ed.handle_key(key(c)).unwrap();
    }
    ed.handle_key(enter()).unwrap();
    assert_eq!(ed.tabs[0].cursor.cy, 0);
    assert_eq!(ed.tabs[0].cursor.cx, 0);
    ed.handle_key(key('n')).unwrap();
    assert_eq!(ed.tabs[0].cursor.cy, 2);
}

#[test]
fn command_set_tab_updates_screen() {
    let mut ed = new_editor();
    send_command(&mut ed, "set tab 2");
    assert_eq!(ed.screen.tab_size, 2);
    assert_eq!(ed.config.tab_size, 2);
}

#[test]
fn command_set_gutter() {
    let mut ed = new_editor();
    send_command(&mut ed, "set gutter off");
    assert!(!ed.screen.show_gutter);
    assert!(!ed.config.show_gutter);
}

#[test]
fn command_set_auto_pair() {
    let mut ed = new_editor();
    send_command(&mut ed, "set auto_pair off");
    assert!(!ed.config.auto_pair);
    type_in_insert(&mut ed, "(");
    assert_eq!(ed.tabs[0].buffer.line(0), Some("("));
}

#[test]
fn command_set_confirm_quit() {
    let mut ed = new_editor();
    send_command(&mut ed, "set confirm_quit off");
    assert!(!ed.config.confirm_quit);
    type_in_insert(&mut ed, "a");
    send_command(&mut ed, "q");
    assert!(ed.quit);
}

#[test]
fn escape_cancels_visual() {
    let mut ed = new_editor();
    ed.handle_key(key('v')).unwrap();
    assert_eq!(ed.mode, Mode::Visual);
    ed.handle_key(esc()).unwrap();
    assert_eq!(ed.mode, Mode::Normal);
    assert!(ed.selection.is_none());
}

#[test]
fn escape_cancels_command_mode() {
    let mut ed = new_editor();
    ed.handle_key(key(':')).unwrap();
    assert_eq!(ed.mode, Mode::Command);
    ed.handle_key(key('s')).unwrap();
    ed.handle_key(esc()).unwrap();
    assert_eq!(ed.mode, Mode::Normal);
    assert_eq!(ed.command_buffer, "");
}

#[test]
fn mark_set_and_goto() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["a".into(), "b".into(), "c".into()];
    ed.tabs[0].buffer.reset_history();
    ed.tabs[0].cursor.cy = 1;
    ed.handle_key(key('m')).unwrap();
    ed.handle_key(key('a')).unwrap();
    ed.tabs[0].cursor.cy = 0;
    ed.handle_key(key('\'')).unwrap();
    ed.handle_key(key('a')).unwrap();
    assert_eq!(ed.tabs[0].cursor.cy, 1);
}

#[test]
fn mark_not_set_shows_status() {
    let mut ed = new_editor();
    ed.handle_key(key('\'')).unwrap();
    ed.handle_key(key('z')).unwrap();
    assert!(ed.status.contains("not set"));
}

#[test]
fn registers_cleared_via_command() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello".into()];
    ed.tabs[0].buffer.reset_history();
    ed.handle_key(key('y')).unwrap();
    ed.handle_key(key('y')).unwrap();
    assert!(ed.registers.get(None).is_some());
    send_command(&mut ed, "clearregs");
    assert!(ed.registers.get(None).is_none());
}

#[test]
fn named_register_yank_and_paste() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["hello".into(), "world".into()];
    ed.tabs[0].buffer.reset_history();
    ed.tabs[0].cursor.cy = 0;
    send_command(&mut ed, "y a");
    ed.tabs[0].cursor.cy = 1;
    send_command(&mut ed, "p a");
    assert_eq!(ed.tabs[0].buffer.lines, vec!["hello", "world", "hello"]);
}

#[test]
fn double_line_op_yank() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["a".into(), "b".into()];
    ed.tabs[0].buffer.reset_history();
    ed.handle_key(key('y')).unwrap();
    ed.handle_key(key('y')).unwrap();
    assert_eq!(
        ed.registers.get(None).map(|r| r.as_string()),
        Some("a".to_string())
    );
}

#[test]
fn fuzz_delete_selection_never_panics() {
    struct Lcg(u32);
    impl Lcg {
        fn next(&mut self) -> u32 {
            self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            self.0
        }
    }
    for seed in [1u32, 7, 42, 100, 255, 1000, 7777, 12345] {
        let mut r = Lcg(seed);
        let mut ed = new_editor();
        let num = (r.next() % 5 + 1) as usize;
        ed.tabs[0].buffer.lines = (0..num)
            .map(|i| {
                let len = (r.next() % 15) as usize;
                let mut s = format!("l{}", i);
                for _ in 0..len {
                    s.push((b'a' + (r.next() % 26) as u8) as char);
                }
                s
            })
            .collect();
        ed.tabs[0].buffer.reset_history();
        for _ in 0..10 {
            let n = ed.tabs[0].buffer.num_lines();
            let sy = (r.next() as usize) % n;
            let ey = (r.next() as usize) % n;
            let start_len = ed.tabs[0].buffer.line_len(sy);
            let end_len = ed.tabs[0].buffer.line_len(ey);
            let sx = if start_len > 0 {
                (r.next() as usize) % start_len
            } else {
                0
            };
            let ex = if end_len > 0 {
                (r.next() as usize) % end_len
            } else {
                0
            };
            let mut sx = sx;
            while sx > 0 && !ed.tabs[0].buffer.line(sy).unwrap().is_char_boundary(sx) {
                sx -= 1;
            }
            let mut ex = ex;
            while ex > 0 && !ed.tabs[0].buffer.line(ey).unwrap().is_char_boundary(ex) {
                ex -= 1;
            }
            ed.mode = Mode::Visual;
            ed.selection = Some(Selection {
                start_x: sx,
                start_y: sy,
                end_x: ex,
                end_y: ey,
            });
            let _ = ed.delete_selection();
        }
    }
}
