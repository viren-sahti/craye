use std::sync::OnceLock;

use crossterm::style::Color;

use craye::theme;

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

#[test]
fn builtin_names_list() {
    let names = theme::builtin_names();
    assert!(names.contains(&"default"));
    assert!(names.contains(&"monokai"));
    assert!(names.contains(&"dracula"));
    assert!(names.contains(&"nord"));
    assert!(names.contains(&"gruvbox"));
    assert!(names.contains(&"tokyo-night"));
    assert!(names.contains(&"one-dark"));
    assert!(names.contains(&"solarized-dark"));
    assert!(names.contains(&"solarized-light"));
    assert!(names.contains(&"catppuccin-mocha"));
    assert!(names.contains(&"rose-pine"));
}

#[test]
fn parse_color_hex() {
    assert_eq!(
        theme::parse_color("#000000").unwrap(),
        Color::Rgb { r: 0, g: 0, b: 0 }
    );
    assert_eq!(
        theme::parse_color("#ffffff").unwrap(),
        Color::Rgb {
            r: 255,
            g: 255,
            b: 255
        }
    );
}

#[test]
fn parse_color_hex_uppercase() {
    assert_eq!(
        theme::parse_color("#ABCDEF").unwrap(),
        Color::Rgb {
            r: 0xab,
            g: 0xcd,
            b: 0xef
        }
    );
}

#[test]
fn parse_color_hex_invalid() {
    assert!(theme::parse_color("#GGGGGG").is_err());
    assert!(theme::parse_color("#abc").is_err());
    assert!(theme::parse_color("#abcdefg").is_err());
}

#[test]
fn parse_color_named() {
    assert_eq!(theme::parse_color("red").unwrap(), Color::Red);
    assert_eq!(theme::parse_color("dark-red").unwrap(), Color::DarkRed);
    assert_eq!(theme::parse_color("dark_red").unwrap(), Color::DarkRed);
    assert_eq!(theme::parse_color("CYAN").unwrap(), Color::Cyan);
    assert_eq!(theme::parse_color("white").unwrap(), Color::White);
}

#[test]
fn parse_color_numeric() {
    assert_eq!(theme::parse_color("0").unwrap(), Color::AnsiValue(0));
    assert_eq!(theme::parse_color("42").unwrap(), Color::AnsiValue(42));
    assert_eq!(theme::parse_color("255").unwrap(), Color::AnsiValue(255));
}

#[test]
fn parse_color_reset() {
    assert_eq!(theme::parse_color("reset").unwrap(), Color::Reset);
    assert_eq!(theme::parse_color("default").unwrap(), Color::Reset);
    assert_eq!(theme::parse_color("none").unwrap(), Color::Reset);
    assert_eq!(theme::parse_color("").unwrap(), Color::Reset);
}

#[test]
fn parse_color_unknown() {
    assert!(theme::parse_color("blurple").is_err());
}

#[test]
fn default_theme_name() {
    let t = theme::default_theme();
    assert_eq!(t.name, "default");
}

#[test]
fn load_builtin_monokai() {
    setup_env();
    let t = theme::load("monokai");
    assert_eq!(t.name, "monokai");
}

#[test]
fn load_builtin_dracula() {
    setup_env();
    let t = theme::load("dracula");
    assert_eq!(t.name, "dracula");
}

#[test]
fn load_unknown_falls_back_to_default() {
    setup_env();
    let t = theme::load("this-does-not-exist-xyz-12345");
    assert_eq!(t.name, "default");
}

#[test]
fn load_empty_returns_default() {
    setup_env();
    let t = theme::load("");
    assert_eq!(t.name, "default");
}

#[test]
fn theme_json_roundtrip() {
    setup_env();
    let t = theme::load("monokai");
    let json = t.to_json().unwrap();
    let parsed = theme::Theme::from_json(&json, None).unwrap();
    assert_eq!(parsed.name, t.name);
    assert_eq!(parsed.bg, t.bg);
    assert_eq!(parsed.fg, t.fg);
    assert_eq!(parsed.keyword, t.keyword);
    assert_eq!(parsed.status_normal_bg, t.status_normal_bg);
    assert_eq!(parsed.tab_bar_bg, t.tab_bar_bg);
}

#[test]
fn theme_from_json_partial() {
    let partial = r##"{"bg": "#101010"}"##;
    let parsed = theme::Theme::from_json(partial, Some("custom")).unwrap();
    assert_eq!(parsed.name, "custom");
    assert_eq!(
        parsed.bg,
        Color::Rgb {
            r: 0x10,
            g: 0x10,
            b: 0x10
        }
    );
    assert_eq!(parsed.fg, theme::default_theme().fg);
}

#[test]
fn theme_from_json_invalid() {
    assert!(theme::Theme::from_json("not json", None).is_err());
}

#[test]
fn theme_from_json_bad_color_ignored() {
    let partial = r#"{"bg": "notacolor", "fg": "red"}"#;
    let parsed = theme::Theme::from_json(partial, None).unwrap();
    assert_eq!(parsed.fg, Color::Red);
    assert_eq!(parsed.bg, theme::default_theme().bg);
}

#[test]
fn list_all_includes_builtins() {
    setup_env();
    let names = theme::list_all();
    for builtin in theme::builtin_names() {
        assert!(
            names.contains(&(*builtin).to_string()),
            "missing builtin {}",
            builtin
        );
    }
}

#[test]
fn list_all_is_sorted() {
    setup_env();
    let names = theme::list_all();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted);
}

#[test]
fn remove_builtin_theme_refused() {
    setup_env();
    let r = theme::remove_user_theme("monokai");
    assert!(r.is_err());
}

#[test]
fn remove_unknown_theme_returns_false() {
    setup_env();
    let r = theme::remove_user_theme("nonexistent_theme_xyz_12345");
    assert!(r.is_ok());
    assert!(!r.unwrap());
}

#[test]
fn is_builtin_works() {
    assert!(theme::is_builtin("monokai"));
    assert!(theme::is_builtin("default"));
    assert!(!theme::is_builtin("my-custom-theme"));
}
