use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use craye::plugin::{PluginAction, PluginManager, PluginState};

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

fn new_manager() -> PluginManager {
    setup_env();
    PluginManager::new().unwrap()
}

fn tmp_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let mut p = std::env::temp_dir();
    p.push(format!(
        "craye_plugtest_{}_{}_{}",
        name,
        std::process::id(),
        nanos
    ));
    fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn new_manager_is_empty() {
    let mgr = new_manager();
    assert_eq!(mgr.list_plugins(), Vec::<String>::new());
    assert_eq!(mgr.list_commands(), Vec::<String>::new());
    assert_eq!(mgr.list_errors(), Vec::<String>::new());
    assert!(mgr.available());
}

#[test]
fn load_from_empty_dir_list() {
    let mut mgr = new_manager();
    let errors = mgr.load_all(&[]);
    assert_eq!(errors, Vec::<String>::new());
    assert_eq!(mgr.list_plugins(), Vec::<String>::new());
}

#[test]
fn load_single_plugin() {
    let dir = tmp_dir("single");
    fs::write(dir.join("hello.lua"), "").unwrap();

    let mut mgr = new_manager();
    let errors = mgr.load_all(std::slice::from_ref(&dir));
    assert_eq!(errors, Vec::<String>::new());
    assert_eq!(mgr.list_plugins(), vec!["hello"]);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn load_multiple_plugins_sorted() {
    let dir = tmp_dir("multi");
    fs::write(dir.join("two.lua"), "").unwrap();
    fs::write(dir.join("one.lua"), "").unwrap();

    let mut mgr = new_manager();
    let errors = mgr.load_all(std::slice::from_ref(&dir));
    assert_eq!(errors, Vec::<String>::new());
    assert_eq!(mgr.list_plugins(), vec!["one", "two"]);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn load_broken_plugin_captures_error() {
    let dir = tmp_dir("broken");
    fs::write(dir.join("bad.lua"), "this is @#$% not valid lua").unwrap();

    let mut mgr = new_manager();
    let errors = mgr.load_all(std::slice::from_ref(&dir));
    assert_eq!(errors.len(), 1);
    assert_eq!(mgr.list_plugins().len(), 0);
    assert_eq!(mgr.list_errors().len(), 1);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn load_broken_plugin_continues_to_valid() {
    let dir = tmp_dir("mixed");
    fs::write(dir.join("aaa_bad.lua"), "syntax error @#$").unwrap();
    fs::write(dir.join("zzz_good.lua"), "").unwrap();

    let mut mgr = new_manager();
    let errors = mgr.load_all(std::slice::from_ref(&dir));
    assert_eq!(errors.len(), 1);
    assert_eq!(mgr.list_plugins(), vec!["zzz_good"]);
    assert_eq!(mgr.list_errors().len(), 1);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn load_plugin_with_bom() {
    let dir = tmp_dir("bom");
    fs::write(
        dir.join("withbom.lua"),
        "\u{feff}craye.register_command(\"noop\", function() end)",
    )
    .unwrap();

    let mut mgr = new_manager();
    let errors = mgr.load_all(std::slice::from_ref(&dir));
    assert_eq!(
        errors,
        Vec::<String>::new(),
        "unexpected errors: {:?}",
        errors
    );
    assert_eq!(mgr.list_plugins(), vec!["withbom"]);
    assert!(mgr.list_commands().iter().any(|c| c == "noop"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn register_command_appears_in_list() {
    let dir = tmp_dir("register");
    fs::write(
        dir.join("reg.lua"),
        "craye.register_command(\"alpha\", function() end)\n\
         craye.register_command(\"beta\", function() end)",
    )
    .unwrap();

    let mut mgr = new_manager();
    mgr.load_all(std::slice::from_ref(&dir));
    let cmds = mgr.list_commands();
    assert!(cmds.iter().any(|c| c == "alpha"));
    assert!(cmds.iter().any(|c| c == "beta"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn call_known_command_returns_true() {
    let dir = tmp_dir("callok");
    fs::write(
        dir.join("p.lua"),
        "craye.register_command(\"hi\", function() craye.set_status(\"hello\") end)",
    )
    .unwrap();

    let mut mgr = new_manager();
    mgr.load_all(std::slice::from_ref(&dir));
    assert!(mgr.call_command("hi", ""));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn call_unknown_command_returns_false() {
    let mgr = new_manager();
    assert!(!mgr.call_command("nope", ""));
}

#[test]
fn call_command_with_lua_error_reports_status() {
    let dir = tmp_dir("command_err");
    fs::write(
        dir.join("p.lua"),
        "craye.register_command(\"boom\", function() error(\"bad thing\") end)",
    )
    .unwrap();

    let mut mgr = new_manager();
    mgr.load_all(std::slice::from_ref(&dir));
    assert!(mgr.call_command("boom", ""));

    let actions = mgr.drain_actions();
    assert!(actions
        .iter()
        .any(|a| matches!(a, PluginAction::SetStatus(s) if s.contains("boom"))));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn call_command_queues_action() {
    let dir = tmp_dir("queue");
    fs::write(
        dir.join("p.lua"),
        "craye.register_command(\"greet\", function() craye.set_status(\"hi there\") end)",
    )
    .unwrap();

    let mut mgr = new_manager();
    mgr.load_all(std::slice::from_ref(&dir));
    mgr.call_command("greet", "");

    let actions = mgr.drain_actions();
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0], PluginAction::SetStatus("hi there".into()));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn drain_actions_clears_queue() {
    let dir = tmp_dir("drain");
    fs::write(
        dir.join("p.lua"),
        "craye.register_command(\"one\", function() craye.set_status(\"1\") end)",
    )
    .unwrap();

    let mut mgr = new_manager();
    mgr.load_all(std::slice::from_ref(&dir));
    mgr.call_command("one", "");
    let first = mgr.drain_actions();
    assert_eq!(first.len(), 1);

    let second = mgr.drain_actions();
    assert_eq!(second, Vec::<PluginAction>::new());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn fire_event_runs_registered_handler() {
    let dir = tmp_dir("event");
    fs::write(
        dir.join("p.lua"),
        "craye.on(\"open\", function(filename) craye.set_status(\"opened \" .. filename) end)",
    )
    .unwrap();

    let mut mgr = new_manager();
    mgr.load_all(std::slice::from_ref(&dir));
    mgr.fire_event("open", "foo.rs");

    let actions = mgr.drain_actions();
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0], PluginAction::SetStatus("opened foo.rs".into()));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn fire_unknown_event_is_noop() {
    let dir = tmp_dir("nohandler");
    fs::write(dir.join("p.lua"), "").unwrap();

    let mut mgr = new_manager();
    mgr.load_all(std::slice::from_ref(&dir));
    mgr.fire_event("nonexistent", "arg");

    assert_eq!(mgr.drain_actions(), Vec::<PluginAction>::new());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn multiple_event_handlers_fire_in_order() {
    let dir = tmp_dir("multihandler");
    fs::write(
        dir.join("p.lua"),
        "craye.on(\"open\", function(f) craye.set_status(\"first \" .. f) end)\n\
         craye.on(\"open\", function(f) craye.set_status(\"second \" .. f) end)",
    )
    .unwrap();

    let mut mgr = new_manager();
    mgr.load_all(std::slice::from_ref(&dir));
    mgr.fire_event("open", "x");

    let actions = mgr.drain_actions();
    assert_eq!(actions.len(), 2);
    assert_eq!(actions[0], PluginAction::SetStatus("first x".into()));
    assert_eq!(actions[1], PluginAction::SetStatus("second x".into()));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn reload_clears_previous_plugins() {
    let dir1 = tmp_dir("reload1");
    fs::write(dir1.join("old.lua"), "").unwrap();
    let dir2 = tmp_dir("reload2");
    fs::write(dir2.join("new.lua"), "").unwrap();

    let mut mgr = new_manager();
    mgr.load_all(std::slice::from_ref(&dir1));
    assert_eq!(mgr.list_plugins(), vec!["old"]);

    mgr.load_all(std::slice::from_ref(&dir2));
    assert_eq!(mgr.list_plugins(), vec!["new"]);

    let _ = fs::remove_dir_all(&dir1);
    let _ = fs::remove_dir_all(&dir2);
}

#[test]
fn set_state_is_readable_from_lua() {
    let dir = tmp_dir("state");
    fs::write(
        dir.join("reader.lua"),
        "craye.register_command(\"peek\", function()\n\
            local l = craye.get_line(0)\n\
            craye.set_status(\"line=\" .. l)\n\
         end)",
    )
    .unwrap();

    let mut mgr = new_manager();
    mgr.load_all(std::slice::from_ref(&dir));

    let st = PluginState {
        lines: vec!["hello".into(), "world".into()],
        ..PluginState::default()
    };
    mgr.set_state(st);

    mgr.call_command("peek", "");
    let actions = mgr.drain_actions();
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0], PluginAction::SetStatus("line=hello".into()));

    let _ = fs::remove_dir_all(&dir);
}
