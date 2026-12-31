use std::sync::OnceLock;

use craye::config::Config;
use craye::editor::Editor;
use craye::mode::Mode;
use craye::screen::Selection;

static ENV: OnceLock<()> = OnceLock::new();

fn setup_env() {
    ENV.get_or_init(|| {
        let base = std::env::temp_dir().join(format!("craye_test_{}", std::process::id()));
        let home = base.join("home");
        let _ = std::fs::create_dir_all(&home);
        let _ = std::fs::create_dir_all(base.join("config"));
        let _ = std::fs::create_dir_all(base.join("data"));
        let _ = std::fs::create_dir_all(base.join("state"));
        let _ = std::fs::create_dir_all(base.join("cache"));
        std::env::set_var("HOME", &home);
        std::env::set_var("USERPROFILE", &home);
        std::env::set_var("XDG_CONFIG_HOME", base.join("config"));
        std::env::set_var("XDG_DATA_HOME", base.join("data"));
        std::env::set_var("XDG_STATE_HOME", base.join("state"));
        std::env::set_var("XDG_CACHE_HOME", base.join("cache"));
        std::env::set_var("APPDATA", base.join("appdata"));
    });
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

#[test]
fn paste_in_normal_mode_inserts_text() {
    let mut ed = new_editor();
    ed.handle_paste("hello").unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("hello"));
}

#[test]
fn paste_in_insert_mode_inserts_text() {
    let mut ed = new_editor();
    ed.mode = Mode::Insert;
    ed.handle_paste("hello").unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("hello"));
}

#[test]
fn paste_multiline_preserves_lines() {
    let mut ed = new_editor();
    ed.handle_paste("a\nb\nc").unwrap();
    assert_eq!(ed.tabs[0].buffer.lines, vec!["a", "b", "c"]);
}

#[test]
fn paste_crlf_normalized_to_lf() {
    let mut ed = new_editor();
    ed.handle_paste("a\r\nb").unwrap();
    assert_eq!(ed.tabs[0].buffer.lines, vec!["a", "b"]);
}

#[test]
fn paste_cr_normalized_to_lf() {
    let mut ed = new_editor();
    ed.handle_paste("a\rb").unwrap();
    assert_eq!(ed.tabs[0].buffer.lines, vec!["a", "b"]);
}

#[test]
fn paste_strips_esc_and_bel() {
    let mut ed = new_editor();
    ed.handle_paste("a\x1bb\x07c").unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("abc"));
}

#[test]
fn paste_in_command_mode_appends_to_buffer() {
    let mut ed = new_editor();
    ed.mode = Mode::Command;
    ed.handle_paste("open foo").unwrap();
    assert_eq!(ed.command_buffer, "open foo");
    assert!(ed.status.starts_with(':'));
}

#[test]
fn paste_in_command_mode_strips_newlines() {
    let mut ed = new_editor();
    ed.mode = Mode::Command;
    ed.handle_paste("open\nfoo").unwrap();
    assert_eq!(ed.command_buffer, "openfoo");
}

#[test]
fn paste_in_search_mode_appends_to_buffer() {
    let mut ed = new_editor();
    ed.mode = Mode::Search;
    ed.handle_paste("pattern").unwrap();
    assert_eq!(ed.command_buffer, "pattern");
    assert!(ed.status.starts_with('/'));
}

#[test]
fn paste_in_input_mode_appends_to_buffer() {
    let mut ed = new_editor();
    ed.mode = Mode::Input;
    ed.handle_paste("filename.txt").unwrap();
    assert_eq!(ed.command_buffer, "filename.txt");
    assert!(ed.status.starts_with("Filename: "));
}

#[test]
fn paste_in_visual_mode_replaces_selection() {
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
    ed.handle_paste("bye").unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("bye world"));
}

#[test]
fn paste_in_menu_mode_is_ignored() {
    let mut ed = new_editor();
    ed.mode = Mode::Menu;
    ed.handle_paste("text").unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some(""));
}

#[test]
fn burst_single_char_in_insert_mode_pastes() {
    let mut ed = new_editor();
    ed.mode = Mode::Insert;
    ed.paste_buffer.push('x');
    ed.flush_paste_burst().unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("x"));
}

#[test]
fn burst_multiline_in_insert_mode_pastes() {
    let mut ed = new_editor();
    ed.mode = Mode::Insert;
    ed.paste_buffer.push_str("a\nb\nc");
    ed.flush_paste_burst().unwrap();
    assert_eq!(ed.tabs[0].buffer.lines, vec!["a", "b", "c"]);
}

#[test]
fn burst_short_in_normal_mode_replays_as_keys() {
    let mut ed = new_editor();
    ed.tabs[0].buffer.lines = vec!["a".into(), "b".into(), "c".into()];
    ed.tabs[0].buffer.reset_history();
    ed.mode = Mode::Normal;
    ed.paste_buffer.push_str("dd");
    ed.flush_paste_burst().unwrap();
    assert_eq!(ed.tabs[0].buffer.lines, vec!["b", "c"]);
}

#[test]
fn burst_long_in_normal_mode_pastes() {
    let mut ed = new_editor();
    ed.mode = Mode::Normal;
    ed.paste_buffer.push_str("test");
    ed.flush_paste_burst().unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some("test"));
}

#[test]
fn burst_empty_is_noop() {
    let mut ed = new_editor();
    ed.mode = Mode::Insert;
    ed.flush_paste_burst().unwrap();
    assert_eq!(ed.tabs[0].buffer.line(0), Some(""));
}

#[test]
fn burst_in_command_mode_pastes_into_buffer() {
    let mut ed = new_editor();
    ed.mode = Mode::Command;
    ed.paste_buffer.push('w');
    ed.flush_paste_burst().unwrap();
    assert_eq!(ed.command_buffer, "w");
}
