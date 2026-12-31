use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use craye::buffer::Buffer;
use craye::config::LineEnding;
use craye::file::{self, Bom, Eol};

fn tmp_path(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let mut p = std::env::temp_dir();
    p.push(format!(
        "craye_test_{}_{}_{}",
        name,
        std::process::id(),
        nanos
    ));
    p
}

fn cleanup(p: &PathBuf) {
    let _ = fs::remove_file(p);
    let _ = fs::remove_file(format!("{}.craye_bak", p.display()));
}

#[test]
fn open_missing_returns_false() {
    let path = tmp_path("missing");
    let mut buf = Buffer::new();
    let result = file::open_file(&mut buf, path.to_str().unwrap()).unwrap();
    assert!(!result);
    cleanup(&path);
}

#[test]
fn save_and_open_roundtrip() {
    let path = tmp_path("roundtrip");
    let path_str = path.to_str().unwrap();

    let mut buf = Buffer::new();
    buf.lines = vec!["line1".into(), "line2".into()];
    buf.trailing_newline = false;
    file::save_file(&mut buf, path_str, false, LineEnding::Auto).unwrap();

    let mut buf2 = Buffer::new();
    let opened = file::open_file(&mut buf2, path_str).unwrap();
    assert!(opened);
    assert_eq!(buf2.lines, vec!["line1", "line2"]);
    assert!(!buf2.trailing_newline);

    cleanup(&path);
}

#[test]
fn roundtrip_with_trailing_newline() {
    let path = tmp_path("trailing");
    let path_str = path.to_str().unwrap();

    let mut buf = Buffer::new();
    buf.lines = vec!["a".into(), "b".into()];
    buf.trailing_newline = true;
    file::save_file(&mut buf, path_str, false, LineEnding::Auto).unwrap();

    let mut buf2 = Buffer::new();
    file::open_file(&mut buf2, path_str).unwrap();
    assert_eq!(buf2.lines, vec!["a", "b"]);
    assert!(buf2.trailing_newline);

    cleanup(&path);
}

#[test]
fn roundtrip_empty_file() {
    let path = tmp_path("empty");
    let path_str = path.to_str().unwrap();

    let mut buf = Buffer::new();
    buf.lines = vec![String::new()];
    buf.trailing_newline = false;
    file::save_file(&mut buf, path_str, false, LineEnding::Auto).unwrap();

    let contents = fs::read_to_string(&path).unwrap();
    assert_eq!(contents, "");

    let mut buf2 = Buffer::new();
    file::open_file(&mut buf2, path_str).unwrap();
    assert_eq!(buf2.lines, vec![""]);
    assert!(!buf2.trailing_newline);

    cleanup(&path);
}

#[test]
fn open_crlf_file() {
    let path = tmp_path("crlf");
    fs::write(&path, "line1\r\nline2\r\n").unwrap();

    let mut buf = Buffer::new();
    file::open_file(&mut buf, path.to_str().unwrap()).unwrap();
    assert_eq!(buf.lines, vec!["line1", "line2"]);
    assert!(buf.trailing_newline);
    assert_eq!(buf.eol, Eol::Crlf);

    cleanup(&path);
}

#[test]
fn open_lf_file_detects_eol() {
    let path = tmp_path("lf");
    fs::write(&path, "a\nb\n").unwrap();

    let mut buf = Buffer::new();
    file::open_file(&mut buf, path.to_str().unwrap()).unwrap();
    assert_eq!(buf.eol, Eol::Lf);

    cleanup(&path);
}

#[test]
fn open_utf8_bom_preserved() {
    let path = tmp_path("bom");
    fs::write(&path, b"\xEF\xBB\xBFhello").unwrap();

    let mut buf = Buffer::new();
    file::open_file(&mut buf, path.to_str().unwrap()).unwrap();
    assert_eq!(buf.lines, vec!["hello"]);
    assert_eq!(buf.bom, Bom::Utf8);

    cleanup(&path);
}

#[test]
fn save_preserves_bom() {
    let path = tmp_path("bom_save");
    let path_str = path.to_str().unwrap();

    let mut buf = Buffer::new();
    buf.lines = vec!["hi".into()];
    buf.bom = Bom::Utf8;
    file::save_file(&mut buf, path_str, false, LineEnding::Auto).unwrap();

    let bytes = fs::read(&path).unwrap();
    assert_eq!(&bytes[..3], &[0xEF, 0xBB, 0xBF]);
    assert_eq!(&bytes[3..], b"hi");

    cleanup(&path);
}

#[test]
fn save_with_lf_forced() {
    let path = tmp_path("save_lf");
    let path_str = path.to_str().unwrap();

    let mut buf = Buffer::new();
    buf.lines = vec!["a".into(), "b".into()];
    file::save_file(&mut buf, path_str, false, LineEnding::Lf).unwrap();

    let contents = fs::read_to_string(&path).unwrap();
    assert_eq!(contents, "a\nb");

    cleanup(&path);
}

#[test]
fn save_with_crlf_forced() {
    let path = tmp_path("save_crlf");
    let path_str = path.to_str().unwrap();

    let mut buf = Buffer::new();
    buf.lines = vec!["a".into(), "b".into()];
    file::save_file(&mut buf, path_str, false, LineEnding::Crlf).unwrap();

    let contents = fs::read_to_string(&path).unwrap();
    assert_eq!(contents, "a\r\nb");

    cleanup(&path);
}

#[test]
fn save_clears_dirty() {
    let path = tmp_path("dirty");
    let path_str = path.to_str().unwrap();

    let mut buf = Buffer::new();
    buf.lines = vec!["hi".into()];
    buf.dirty = true;
    file::save_file(&mut buf, path_str, false, LineEnding::Auto).unwrap();
    assert!(!buf.dirty);

    cleanup(&path);
}

#[test]
fn auto_save_creates_backup_when_dirty() {
    let path = tmp_path("autosave");
    let path_str = path.to_str().unwrap();

    let mut buf = Buffer::new();
    buf.lines = vec!["hello".into()];
    buf.dirty = true;
    file::auto_save(&buf, path_str).unwrap();

    assert!(file::has_backup(path_str));
    let backup_contents = fs::read_to_string(format!("{}.craye_bak", path_str)).unwrap();
    assert_eq!(backup_contents, "hello");

    cleanup(&path);
}

#[test]
fn auto_save_preserves_utf8_bom() {
    let path = tmp_path("autosave_bom");
    let path_str = path.to_str().unwrap();

    let mut buf = Buffer::new();
    buf.lines = vec!["hello".into()];
    buf.bom = Bom::Utf8;
    buf.dirty = true;
    file::auto_save(&buf, path_str).unwrap();

    let bytes = fs::read(format!("{}.craye_bak", path_str)).unwrap();
    assert_eq!(&bytes[..3], &[0xEF, 0xBB, 0xBF]);
    assert_eq!(&bytes[3..], b"hello");

    cleanup(&path);
}

#[test]
fn auto_save_skips_when_not_dirty() {
    let path = tmp_path("autosave_clean");
    let path_str = path.to_str().unwrap();

    let buf = Buffer::new();
    file::auto_save(&buf, path_str).unwrap();
    assert!(!file::has_backup(path_str));

    cleanup(&path);
}

#[test]
fn auto_save_skips_when_no_filename() {
    let mut buf = Buffer::new();
    buf.dirty = true;
    file::auto_save(&buf, "").unwrap();
}

#[test]
fn restore_backup_sets_dirty() {
    let path = tmp_path("restore");
    let path_str = path.to_str().unwrap();

    let mut buf = Buffer::new();
    buf.lines = vec!["backup content".into()];
    buf.dirty = true;
    file::auto_save(&buf, path_str).unwrap();

    let mut buf2 = Buffer::new();
    buf2.lines = vec!["current content".into()];
    let restored = file::restore_backup(&mut buf2, path_str).unwrap();
    assert!(restored);
    assert_eq!(buf2.lines, vec!["backup content"]);
    assert!(buf2.dirty);

    cleanup(&path);
}

#[test]
fn restore_backup_detects_bom() {
    let path = tmp_path("restore_bom");
    let path_str = path.to_str().unwrap();

    let mut buf = Buffer::new();
    buf.lines = vec!["hello".into()];
    buf.bom = Bom::Utf8;
    buf.dirty = true;
    file::auto_save(&buf, path_str).unwrap();

    let mut buf2 = Buffer::new();
    let restored = file::restore_backup(&mut buf2, path_str).unwrap();
    assert!(restored);
    assert_eq!(buf2.bom, Bom::Utf8);
    assert_eq!(buf2.lines, vec!["hello"]);

    cleanup(&path);
}

#[test]
fn restore_backup_consumes_backup() {
    let path = tmp_path("restore_consumes");
    let path_str = path.to_str().unwrap();

    let mut buf = Buffer::new();
    buf.lines = vec!["data".into()];
    buf.dirty = true;
    file::auto_save(&buf, path_str).unwrap();
    assert!(file::has_backup(path_str));

    let mut buf2 = Buffer::new();
    assert!(file::restore_backup(&mut buf2, path_str).unwrap());
    assert!(!file::has_backup(path_str));

    let mut buf3 = Buffer::new();
    assert!(!file::restore_backup(&mut buf3, path_str).unwrap());

    cleanup(&path);
}

#[test]
fn restore_missing_backup_returns_false() {
    let path = tmp_path("no_backup");
    let path_str = path.to_str().unwrap();

    let mut buf = Buffer::new();
    let restored = file::restore_backup(&mut buf, path_str).unwrap();
    assert!(!restored);

    cleanup(&path);
}

#[test]
fn remove_backup_when_missing_ok() {
    let path = tmp_path("remove_missing");
    let path_str = path.to_str().unwrap();
    file::remove_backup(path_str).unwrap();
    cleanup(&path);
}

#[test]
fn save_trim_trailing() {
    let path = tmp_path("trim");
    let path_str = path.to_str().unwrap();

    let mut buf = Buffer::new();
    buf.lines = vec!["hello   ".into(), "world\t".into()];
    file::save_file(&mut buf, path_str, true, LineEnding::Auto).unwrap();

    let contents = fs::read_to_string(&path).unwrap();
    assert_eq!(contents, "hello\nworld");

    cleanup(&path);
}

#[test]
fn save_no_trim_keeps_spaces() {
    let path = tmp_path("no_trim");
    let path_str = path.to_str().unwrap();

    let mut buf = Buffer::new();
    buf.lines = vec!["hello   ".into()];
    file::save_file(&mut buf, path_str, false, LineEnding::Auto).unwrap();

    let contents = fs::read_to_string(&path).unwrap();
    assert_eq!(contents, "hello   ");

    cleanup(&path);
}

#[test]
fn open_sets_not_dirty() {
    let path = tmp_path("open_clean");
    fs::write(&path, "content").unwrap();

    let mut buf = Buffer::new();
    buf.dirty = true;
    file::open_file(&mut buf, path.to_str().unwrap()).unwrap();
    assert!(!buf.dirty);
    assert!(!buf.can_undo());

    cleanup(&path);
}

#[test]
fn backup_path_format() {
    assert_eq!(file::backup_path("foo.txt"), "foo.txt.craye_bak");
}

#[cfg(unix)]
mod unix {
    use super::*;
    use std::os::unix::fs::{symlink, PermissionsExt};
    use std::path::Path;

    fn mode_of(p: &Path) -> u32 {
        fs::metadata(p).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn save_preserves_group_readable_permissions() {
        let path = tmp_path("perms_640");
        let path_str = path.to_str().unwrap();
        fs::write(&path, "old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();

        let mut buf = Buffer::new();
        buf.lines = vec!["new".into()];
        file::save_file(&mut buf, path_str, false, LineEnding::Auto).unwrap();

        assert_eq!(mode_of(&path), 0o640);
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        cleanup(&path);
    }

    #[test]
    fn save_preserves_executable_permissions() {
        let path = tmp_path("perms_755");
        let path_str = path.to_str().unwrap();
        fs::write(&path, "old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();

        let mut buf = Buffer::new();
        buf.lines = vec!["#!/bin/sh".into()];
        file::save_file(&mut buf, path_str, false, LineEnding::Auto).unwrap();

        assert_eq!(mode_of(&path), 0o755);
        cleanup(&path);
    }

    #[test]
    fn save_follows_relative_symlink_target() {
        let dir = tmp_path("sym_rel");
        fs::create_dir_all(&dir).unwrap();
        let real = dir.join("real.txt");
        let link = dir.join("link.txt");
        fs::write(&real, "old").unwrap();
        symlink("real.txt", &link).unwrap();

        let mut buf = Buffer::new();
        buf.lines = vec!["new".into()];
        file::save_file(&mut buf, link.to_str().unwrap(), false, LineEnding::Auto).unwrap();

        assert!(fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink());
        assert_eq!(fs::read_to_string(&real).unwrap(), "new");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_follows_dangling_symlink() {
        let dir = tmp_path("sym_dangle");
        fs::create_dir_all(&dir).unwrap();
        let real = dir.join("created.txt");
        let link = dir.join("link.txt");
        symlink("created.txt", &link).unwrap();

        let mut buf = Buffer::new();
        buf.lines = vec!["content".into()];
        file::save_file(&mut buf, link.to_str().unwrap(), false, LineEnding::Auto).unwrap();

        assert!(fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink());
        assert_eq!(fs::read_to_string(&real).unwrap(), "content");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn auto_save_preserves_source_permissions() {
        let path = tmp_path("autosave_perms");
        let path_str = path.to_str().unwrap();
        fs::write(&path, "orig").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();

        let mut buf = Buffer::new();
        buf.lines = vec!["changed".into()];
        buf.dirty = true;
        file::auto_save(&buf, path_str).unwrap();

        let backup = PathBuf::from(format!("{}.craye_bak", path_str));
        assert!(file::has_backup(path_str));
        assert_eq!(mode_of(&backup), 0o640);
        cleanup(&path);
    }
}
