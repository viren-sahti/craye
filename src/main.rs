use std::env;
use std::process;

use craye::config::Config;
use craye::editor::Editor;
use craye::platform;
use craye::theme;
use craye::version;

fn print_usage(prog: &str) {
    println!("{} v{}", version::NAME, version::VERSION);
    println!("{}", version::TAGLINE);
    println!();
    println!("Usage: {} [options] [file1 [file2 ...]]", prog);
    println!();
    println!("Options:");
    println!("  -h, --help           Show this help");
    println!("  -v, --version        Show version");
    println!("  --config             Show config directory");
    println!("  --data               Show data directory");
    println!("  --state              Show state directory");
    println!("  --themes             List available themes");
    println!("  --no-session         Don't restore session on startup");
    println!();
    println!("Key bindings (Normal mode):");
    println!("  i/a/I/A              Enter insert mode");
    println!("  h/j/k/l              Move cursor");
    println!("  w/b/e                Word motion");
    println!("  gg / G               Top / bottom");
    println!("  0/^/$                Line start/first-non-blank/end");
    println!("  v/V                  Visual (char/block) selection");
    println!("  yy / dd / p / P      Yank line / delete line / paste");
    println!("  d{{motion}}            Delete operator (dw, db, d$, dj, dk)");
    println!("  y{{motion}}            Yank operator (yw, y$)");
    println!("  J                    Join with next line");
    println!("  o/O                  Open line below/above");
    println!("  u/r                  Undo/redo");
    println!("  ~                    Toggle case at cursor");
    println!("  :                    Command mode");
    println!("  /                    Search");
    println!("  n/N                  Next/previous match");
    println!("  m<char>              Set mark");
    println!("  '<char>              Jump to mark");
    println!("  Ctrl-Q/S/Z/R/N/B/F   Quit/save/undo/redo/next-prev tab/search");
    println!();
    println!("Press : then Enter to cancel, or type :help in the editor.");
}

#[cfg(unix)]
fn disable_flow_control() {
    use std::process::Command;
    let _ = Command::new("stty").arg("-ixon").status();
}

#[cfg(not(unix))]
fn disable_flow_control() {}

fn main() {
    platform::ensure_dirs();

    let args: Vec<String> = env::args().collect();
    let prog = args.first().cloned().unwrap_or_else(|| "craye".to_string());
    let mut files: Vec<String> = Vec::new();
    let mut no_session = false;

    for arg in &args[1..] {
        match arg.as_str() {
            "--help" | "-h" => {
                print_usage(&prog);
                return;
            }
            "--version" | "-v" => {
                println!("{} v{}", version::NAME, version::VERSION);
                return;
            }
            "--config" => {
                println!("{}", platform::config_dir().display());
                return;
            }
            "--data" => {
                println!("{}", platform::data_dir().display());
                return;
            }
            "--state" => {
                println!("{}", platform::state_dir().display());
                return;
            }
            "--themes" => {
                for name in theme::list_all() {
                    println!("{}", name);
                }
                return;
            }
            "--no-session" => {
                no_session = true;
            }
            a if a.starts_with('-') => {
                eprintln!("error: unknown option '{}'", a);
                eprintln!("try '{} --help'", prog);
                process::exit(2);
            }
            _ => files.push(arg.clone()),
        }
    }

    let cfg = match Config::load() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("warning: config load failed ({}), using defaults", e);
            Config::default()
        }
    };

    let should_restore = files.is_empty() && cfg.session_restore && !no_session;

    let mut editor = match Editor::new(cfg, &files) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("error: {}", e);
            process::exit(1);
        }
    };

    if should_restore {
        editor.try_restore_session();
    }

    disable_flow_control();

    if let Err(e) = editor.run() {
        eprintln!("editor error: {}", e);
        process::exit(1);
    }
}
