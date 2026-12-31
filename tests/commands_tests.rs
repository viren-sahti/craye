use craye::commands::{self, Command};

#[test]
fn parse_empty() {
    assert_eq!(commands::parse(""), Command::None);
    assert_eq!(commands::parse("   "), Command::None);
}

#[test]
fn parse_save() {
    assert_eq!(commands::parse("w"), Command::Save);
    assert_eq!(commands::parse("save"), Command::Save);
}

#[test]
fn parse_quit() {
    assert_eq!(commands::parse("q"), Command::Quit);
    assert_eq!(commands::parse("quit"), Command::Quit);
}

#[test]
fn parse_wq() {
    assert_eq!(commands::parse("wq"), Command::SaveQuit);
    assert_eq!(commands::parse("x"), Command::SaveQuit);
}

#[test]
fn parse_open_with_arg() {
    assert_eq!(
        commands::parse("open foo.txt"),
        Command::Open("foo.txt".into())
    );
    assert_eq!(
        commands::parse("o path/to/file.rs"),
        Command::Open("path/to/file.rs".into())
    );
}

#[test]
fn parse_open_without_arg_is_unknown() {
    assert!(matches!(commands::parse("open"), Command::Unknown(_)));
}

#[test]
fn parse_goto_valid() {
    assert_eq!(commands::parse("goto 42"), Command::Goto(42));
    assert_eq!(commands::parse("line 1"), Command::Goto(1));
    assert_eq!(commands::parse("g 100"), Command::Goto(100));
}

#[test]
fn parse_goto_invalid() {
    assert!(matches!(commands::parse("goto 0"), Command::Unknown(_)));
    assert!(matches!(commands::parse("goto abc"), Command::Unknown(_)));
    assert!(matches!(commands::parse("goto"), Command::Unknown(_)));
}

#[test]
fn parse_replace_two_args() {
    assert_eq!(
        commands::parse("replace foo bar"),
        Command::Replace("foo".into(), "bar".into())
    );
}

#[test]
fn parse_replace_multiword_replacement() {
    assert_eq!(
        commands::parse("replace foo bar baz"),
        Command::Replace("foo".into(), "bar baz".into())
    );
}

#[test]
fn parse_replace_missing_arg_is_unknown() {
    assert!(matches!(
        commands::parse("replace foo"),
        Command::Unknown(_)
    ));
    assert!(matches!(commands::parse("replace"), Command::Unknown(_)));
}

#[test]
fn parse_edit_operations() {
    assert_eq!(commands::parse("undo"), Command::Undo);
    assert_eq!(commands::parse("u"), Command::Undo);
    assert_eq!(commands::parse("redo"), Command::Redo);
    assert_eq!(commands::parse("r"), Command::Redo);
}

#[test]
fn parse_copy_cut_paste_no_reg() {
    assert_eq!(commands::parse("y"), Command::Copy(None));
    assert_eq!(commands::parse("yank"), Command::Copy(None));
    assert_eq!(commands::parse("d"), Command::Cut(None));
    assert_eq!(commands::parse("delete"), Command::Cut(None));
    assert_eq!(commands::parse("p"), Command::Paste(None));
    assert_eq!(commands::parse("put"), Command::Paste(None));
}

#[test]
fn parse_copy_cut_paste_with_reg() {
    assert_eq!(commands::parse("y a"), Command::Copy(Some('a')));
    assert_eq!(commands::parse("d b"), Command::Cut(Some('b')));
    assert_eq!(commands::parse("p c"), Command::Paste(Some('c')));
    assert_eq!(commands::parse("y +"), Command::Copy(Some('+')));
}

#[test]
fn parse_line_operations() {
    assert_eq!(commands::parse("dl"), Command::DeleteLines);
    assert_eq!(commands::parse("dup"), Command::DuplicateLine);
    assert_eq!(commands::parse("moveup"), Command::MoveLineUp);
    assert_eq!(commands::parse("movedown"), Command::MoveLineDown);
    assert_eq!(commands::parse("join"), Command::JoinLines);
}

#[test]
fn parse_word_operations() {
    assert_eq!(commands::parse("dw"), Command::DeleteWordForward);
    assert_eq!(commands::parse("db"), Command::DeleteWordBackward);
}

#[test]
fn parse_block_commands() {
    assert_eq!(commands::parse("upper"), Command::UpperCase);
    assert_eq!(commands::parse("lower"), Command::LowerCase);
    assert_eq!(commands::parse("trim"), Command::TrimSpaces);
    assert_eq!(commands::parse("sort"), Command::SortLines);
    assert_eq!(commands::parse("reverse"), Command::ReverseLines);
    assert_eq!(commands::parse("strip"), Command::StripComments);
    assert_eq!(commands::parse("indent"), Command::IndentLines);
    assert_eq!(commands::parse("unindent"), Command::UnindentLines);
    assert_eq!(commands::parse("comment"), Command::ToggleComment);
    assert_eq!(commands::parse("togglecase"), Command::ToggleCase);
    assert_eq!(commands::parse("tc"), Command::ToggleCase);
}

#[test]
fn parse_tab_commands() {
    assert_eq!(commands::parse("expandtabs"), Command::ExpandTabs);
    assert_eq!(commands::parse("retab"), Command::Retab);
}

#[test]
fn parse_set_tab() {
    assert_eq!(commands::parse("set tab 2"), Command::SetTab(2));
    assert_eq!(commands::parse("set tab_size 8"), Command::SetTab(8));
    assert_eq!(commands::parse("set tabsize 1"), Command::SetTab(1));
}

#[test]
fn parse_set_tab_invalid() {
    assert!(matches!(commands::parse("set tab 0"), Command::Unknown(_)));
    assert!(matches!(commands::parse("set tab 17"), Command::Unknown(_)));
    assert!(matches!(
        commands::parse("set tab abc"),
        Command::Unknown(_)
    ));
    assert!(matches!(commands::parse("set tab"), Command::Unknown(_)));
}

#[test]
fn parse_set_booleans() {
    assert_eq!(commands::parse("set ai on"), Command::SetAutoIndent(true));
    assert_eq!(
        commands::parse("set autoindent off"),
        Command::SetAutoIndent(false)
    );
    assert_eq!(commands::parse("set ai 1"), Command::SetAutoIndent(true));
    assert_eq!(commands::parse("set ai 0"), Command::SetAutoIndent(false));
    assert_eq!(commands::parse("set ai true"), Command::SetAutoIndent(true));
    assert_eq!(
        commands::parse("set ai false"),
        Command::SetAutoIndent(false)
    );
}

#[test]
fn parse_set_use_tabs() {
    assert_eq!(
        commands::parse("set use_tabs on"),
        Command::SetUseTabs(true)
    );
    assert_eq!(
        commands::parse("set expandtab off"),
        Command::SetUseTabs(false)
    );
}

#[test]
fn parse_set_smart_indent() {
    assert_eq!(commands::parse("set si on"), Command::SetSmartIndent(true));
    assert_eq!(
        commands::parse("set smartindent off"),
        Command::SetSmartIndent(false)
    );
}

#[test]
fn parse_set_gutter() {
    assert_eq!(commands::parse("set gutter on"), Command::SetGutter(true));
    assert_eq!(commands::parse("set gutter off"), Command::SetGutter(false));
    assert_eq!(commands::parse("set number on"), Command::SetGutter(true));
}

#[test]
fn parse_set_eol() {
    assert_eq!(
        commands::parse("set eol lf"),
        Command::SetLineEnding("lf".into())
    );
    assert_eq!(
        commands::parse("set eol crlf"),
        Command::SetLineEnding("crlf".into())
    );
    assert_eq!(
        commands::parse("set eol auto"),
        Command::SetLineEnding("auto".into())
    );
    assert!(matches!(
        commands::parse("set eol weird"),
        Command::Unknown(_)
    ));
}

#[test]
fn parse_set_backup_interval() {
    assert_eq!(
        commands::parse("set backup_interval 10"),
        Command::SetBackupInterval(10)
    );
    assert!(matches!(
        commands::parse("set backup_interval 0"),
        Command::Unknown(_)
    ));
}

#[test]
fn parse_set_theme() {
    assert_eq!(
        commands::parse("set theme monokai"),
        Command::SetTheme("monokai".into())
    );
}

#[test]
fn parse_set_unknown_option() {
    assert!(matches!(commands::parse("set zzz on"), Command::Unknown(_)));
}

#[test]
fn parse_theme_commands() {
    assert_eq!(
        commands::parse("theme dracula"),
        Command::SetTheme("dracula".into())
    );
    assert_eq!(commands::parse("themes"), Command::ThemeMenu);
    assert_eq!(commands::parse("themelist"), Command::ThemeList);
    assert_eq!(
        commands::parse("themedelete foo"),
        Command::ThemeDelete("foo".into())
    );
    assert_eq!(
        commands::parse("theme save mytheme"),
        Command::ThemeSave("mytheme".into())
    );
}

#[test]
fn parse_themedel_alias() {
    assert_eq!(
        commands::parse("themedel foo"),
        Command::ThemeDelete("foo".into())
    );
}

#[test]
fn parse_themesave_alias() {
    assert_eq!(
        commands::parse("themesave mytheme"),
        Command::ThemeSave("mytheme".into())
    );
}

#[test]
fn parse_find_alone() {
    assert_eq!(commands::parse("find"), Command::Find(String::new()));
    assert_eq!(commands::parse("search"), Command::Find(String::new()));
}

#[test]
fn parse_find_with_pattern() {
    assert_eq!(commands::parse("find foo"), Command::Find("foo".into()));
    assert_eq!(
        commands::parse("find foo bar"),
        Command::Find("foo bar".into())
    );
    assert_eq!(
        commands::parse("search pattern"),
        Command::Find("pattern".into())
    );
}

#[test]
fn parse_buffer_commands() {
    assert_eq!(commands::parse("next"), Command::BufferNext);
    assert_eq!(commands::parse("bn"), Command::BufferNext);
    assert_eq!(commands::parse("prev"), Command::BufferPrev);
    assert_eq!(commands::parse("bp"), Command::BufferPrev);
    assert_eq!(commands::parse("first"), Command::BufferFirst);
    assert_eq!(commands::parse("last"), Command::BufferLast);
    assert_eq!(commands::parse("buffers"), Command::BufferList);
    assert_eq!(commands::parse("close"), Command::Close);
}

#[test]
fn parse_mark_commands() {
    assert_eq!(commands::parse("mark a"), Command::MarkSet('a'));
    assert_eq!(commands::parse("m z"), Command::MarkSet('z'));
    assert_eq!(commands::parse("marks"), Command::MarkList);
    assert_eq!(commands::parse("goto_mark A"), Command::MarkGoto('A'));
    assert_eq!(commands::parse("gm a"), Command::MarkGoto('a'));
    assert_eq!(commands::parse("delmark b"), Command::MarkDelete('b'));
}

#[test]
fn parse_register_commands() {
    assert_eq!(commands::parse("registers"), Command::RegisterList);
    assert_eq!(commands::parse("regs"), Command::RegisterList);
    assert_eq!(commands::parse("clearregs"), Command::RegisterClear);
}

#[test]
fn parse_insert_commands() {
    assert_eq!(commands::parse("date"), Command::InsertDate);
    assert_eq!(commands::parse("time"), Command::InsertTime);
    assert_eq!(commands::parse("uuid"), Command::InsertUuid);
}

#[test]
fn parse_shell_command() {
    assert_eq!(
        commands::parse("shell ls -la"),
        Command::RunShell("ls -la".into())
    );
    assert_eq!(
        commands::parse("! echo hi"),
        Command::RunShell("echo hi".into())
    );
}

#[test]
fn parse_shell_without_args_is_unknown() {
    assert!(matches!(commands::parse("shell"), Command::Unknown(_)));
}

#[test]
fn parse_cd() {
    assert_eq!(
        commands::parse("cd /tmp"),
        Command::ChangeDir("/tmp".into())
    );
    assert!(matches!(commands::parse("cd"), Command::Unknown(_)));
}

#[test]
fn parse_file_commands() {
    assert_eq!(commands::parse("findfile"), Command::FindFile);
    assert_eq!(commands::parse("ff"), Command::FindFile);
    assert_eq!(commands::parse("recent"), Command::RecentFiles);
}

#[test]
fn parse_session_commands() {
    assert_eq!(commands::parse("sessionsave"), Command::SessionSave);
    assert_eq!(commands::parse("sessionrestore"), Command::SessionRestore);
}

#[test]
fn parse_misc() {
    assert_eq!(commands::parse("version"), Command::Version);
    assert_eq!(commands::parse("help"), Command::Help);
    assert_eq!(commands::parse("about"), Command::About);
    assert_eq!(commands::parse("pwd"), Command::ShowPwd);
    assert_eq!(commands::parse("stats"), Command::Stats);
    assert_eq!(commands::parse("wc"), Command::WordCount);
}

#[test]
fn parse_unknown_command() {
    match commands::parse("zzzz foo bar") {
        Command::Unknown(s) => assert_eq!(s, "zzzz foo bar"),
        other => panic!("expected Unknown, got {:?}", other),
    }
}

#[test]
fn help_text_is_nonempty() {
    assert_ne!(commands::help_text(), "");
    assert!(commands::help_text().contains("theme"));
    assert!(commands::help_text().contains("open"));
}

#[test]
fn help_lines_is_nonempty() {
    let lines = commands::help_lines();
    assert_ne!(lines, Vec::<String>::new());
    assert!(lines.len() > 20);
}

#[test]
fn help_lines_has_sections() {
    let lines = commands::help_lines();
    let joined = lines.join("\n");
    assert!(joined.contains("FILE"));
    assert!(joined.contains("EDIT"));
    assert!(joined.contains("SETTINGS"));
    assert!(joined.contains("KEYBINDINGS"));
}

#[test]
fn help_lines_mentions_common_commands() {
    let lines = commands::help_lines();
    let joined = lines.join("\n");
    assert!(joined.contains("open <file>"));
    assert!(joined.contains("theme"));
    assert!(joined.contains("mark"));
    assert!(joined.contains("help"));
}

#[test]
fn parse_w_with_filename() {
    assert_eq!(
        commands::parse("w foo.txt"),
        Command::SaveAs("foo.txt".into())
    );
}

#[test]
fn parse_saveas() {
    assert_eq!(
        commands::parse("saveas bar.txt"),
        Command::SaveAs("bar.txt".into())
    );
    assert_eq!(
        commands::parse("writeas baz.txt"),
        Command::SaveAs("baz.txt".into())
    );
}

#[test]
fn parse_saveas_no_args_is_unknown() {
    assert!(matches!(commands::parse("saveas"), Command::Unknown(_)));
}

#[test]
fn parse_new_with_filename() {
    assert_eq!(
        commands::parse("new foo.txt"),
        Command::Open("foo.txt".into())
    );
}

#[test]
fn parse_new_no_args() {
    assert_eq!(commands::parse("new"), Command::NewFile);
    assert_eq!(commands::parse("enew"), Command::NewFile);
}
