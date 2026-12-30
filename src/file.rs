use std::fs::{File, OpenOptions, Permissions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::buffer::Buffer;
use crate::config::LineEnding;
use crate::error::{Error, Result};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Eol {
    Lf,
    Crlf,
    Mixed,
}

impl Eol {
    pub fn as_str(self) -> &'static str {
        match self {
            Eol::Crlf => "\r\n",
            Eol::Lf | Eol::Mixed => "\n",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Eol::Lf => "LF",
            Eol::Crlf => "CRLF",
            Eol::Mixed => "MIXED",
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Bom {
    None,
    Utf8,
    Utf16Le,
    Utf16Be,
}

impl Bom {
    pub fn label(self) -> &'static str {
        match self {
            Bom::None => "",
            Bom::Utf8 => "UTF-8-BOM",
            Bom::Utf16Le => "UTF-16LE",
            Bom::Utf16Be => "UTF-16BE",
        }
    }
}

pub fn detect_bom(bytes: &[u8]) -> Bom {
    if bytes.len() >= 3 && bytes[..3] == [0xEF, 0xBB, 0xBF] {
        Bom::Utf8
    } else if bytes.len() >= 2 && bytes[..2] == [0xFF, 0xFE] {
        Bom::Utf16Le
    } else if bytes.len() >= 2 && bytes[..2] == [0xFE, 0xFF] {
        Bom::Utf16Be
    } else {
        Bom::None
    }
}

pub fn detect_eol(contents: &str) -> Eol {
    let mut crlf = 0usize;
    let mut lf = 0usize;
    let bytes = contents.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            if i > 0 && bytes[i - 1] == b'\r' {
                crlf += 1;
            } else {
                lf += 1;
            }
        }
        i += 1;
    }
    match (crlf > 0, lf > 0) {
        (true, true) => Eol::Mixed,
        (true, false) => Eol::Crlf,
        _ => Eol::Lf,
    }
}

fn split_contents(contents: &str) -> (Vec<String>, bool) {
    if contents.is_empty() {
        return (vec![String::new()], false);
    }
    let trailing = contents.ends_with('\n');
    let mut lines: Vec<String> = contents
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
        .collect();
    if trailing && lines.last().map(|s| s.is_empty()).unwrap_or(false) {
        lines.pop();
    }
    (lines, trailing)
}

fn join_contents(buffer: &Buffer, trim_trailing: bool, eol: Eol) -> String {
    let eol_str = eol.as_str();
    let mut out = String::new();
    for (i, line) in buffer.lines.iter().enumerate() {
        let l = if trim_trailing {
            line.trim_end()
        } else {
            line.as_str()
        };
        out.push_str(l);
        if i + 1 < buffer.lines.len() || buffer.trailing_newline {
            out.push_str(eol_str);
        }
    }
    out
}

fn encode_contents(contents: &str, bom: Bom) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(contents.len() + 3);
    if bom == Bom::Utf8 {
        bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    }
    bytes.extend_from_slice(contents.as_bytes());
    bytes
}

fn decode_contents(raw: &[u8]) -> Result<(Bom, String)> {
    let bom = detect_bom(raw);
    let body_start = match bom {
        Bom::Utf8 => 3,
        Bom::Utf16Le | Bom::Utf16Be => {
            return Err(Error::Message(
                "UTF-16 files are not supported; convert to UTF-8 first".into(),
            ));
        }
        Bom::None => 0,
    };
    let contents = std::str::from_utf8(&raw[body_start..])
        .map_err(|e| Error::Message(format!("invalid UTF-8: {}", e)))?
        .to_string();
    Ok((bom, contents))
}

fn resolve_symlink_target(path: &Path) -> PathBuf {
    let mut current = path.to_path_buf();
    for _ in 0..40 {
        let is_link = std::fs::symlink_metadata(&current)
            .is_ok_and(|m| m.file_type().is_symlink());
        if !is_link {
            break;
        }
        let Ok(link) = std::fs::read_link(&current) else {
            break;
        };
        let next = if link.is_absolute() {
            link
        } else {
            match current.parent() {
                Some(parent) => parent.join(&link),
                None => link,
            }
        };
        current = next;
    }
    current
}

fn create_temp_file(path: &Path, restrictive: bool) -> std::io::Result<File> {
    #[cfg(unix)]
    use std::os::unix::fs::OpenOptionsExt;
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    if restrictive {
        opts.mode(0o600);
    }
    #[cfg(not(unix))]
    let _ = restrictive;
    opts.open(path)
}

fn atomic_write(path: &str, data: &[u8], perms_override: Option<Permissions>) -> Result<()> {
    let target = resolve_symlink_target(Path::new(path));

    if let Some(parent) = target.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            std::fs::create_dir_all(parent).map_err(|e| {
                Error::Message(format!(
                    "cannot create directory '{}': {}",
                    parent.display(),
                    e
                ))
            })?;
        }
    }

    let desired_perms = perms_override
        .or_else(|| std::fs::metadata(&target).ok().map(|m| m.permissions()));

    let mut tmp_os = target.as_os_str().to_os_string();
    tmp_os.push(format!(".craye_tmp_{}", std::process::id()));
    let tmp_path = PathBuf::from(tmp_os);
    let _ = std::fs::remove_file(&tmp_path);

    let restrictive = desired_perms.is_some();
    let mut file = create_temp_file(&tmp_path, restrictive)?;

    if let Err(e) = file.write_all(data) {
        drop(file);
        let _ = std::fs::remove_file(&tmp_path);
        return Err(e.into());
    }
    if let Err(e) = file.sync_all() {
        drop(file);
        let _ = std::fs::remove_file(&tmp_path);
        return Err(e.into());
    }
    if let Some(perms) = desired_perms.clone() {
        if let Err(e) = file.set_permissions(perms) {
            drop(file);
            let _ = std::fs::remove_file(&tmp_path);
            return Err(e.into());
        }
    }
    drop(file);

    if std::fs::rename(&tmp_path, &target).is_ok() {
        return Ok(());
    }

    let _ = std::fs::remove_file(&tmp_path);
    let mut fallback = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&target)?;
    if let Some(perms) = desired_perms {
        let _ = fallback.set_permissions(perms);
    }
    fallback.write_all(data)?;
    fallback.sync_all()?;
    Ok(())
}

pub fn open_file(buffer: &mut Buffer, filename: &str) -> Result<bool> {
    let raw = match std::fs::read(filename) {
        Ok(b) => b,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e.into()),
    };

    let (bom, contents) = decode_contents(&raw)?;
    let eol = detect_eol(&contents);
    let (lines, trailing) = split_contents(&contents);

    buffer.lines = lines;
    buffer.trailing_newline = trailing;
    buffer.eol = eol;
    buffer.bom = bom;
    buffer.dirty = false;
    buffer.reset_history();
    Ok(true)
}

pub fn save_file(
    buffer: &mut Buffer,
    filename: &str,
    trim_trailing: bool,
    forced_eol: LineEnding,
) -> Result<()> {
    let effective_eol = match forced_eol {
        LineEnding::Lf => Eol::Lf,
        LineEnding::Crlf => Eol::Crlf,
        LineEnding::Auto => {
            if buffer.eol == Eol::Mixed {
                Eol::Lf
            } else {
                buffer.eol
            }
        }
    };

    let contents = join_contents(buffer, trim_trailing, effective_eol);
    let bytes = encode_contents(&contents, buffer.bom);
    atomic_write(filename, &bytes, None)?;
    buffer.dirty = false;
    Ok(())
}

pub fn auto_save(buffer: &Buffer, filename: &str) -> Result<()> {
    if !buffer.dirty || filename.is_empty() {
        return Ok(());
    }
    let backup = format!("{}.craye_bak", filename);
    let eol = if buffer.eol == Eol::Mixed {
        Eol::Lf
    } else {
        buffer.eol
    };
    let contents = join_contents(buffer, false, eol);
    let bytes = encode_contents(&contents, buffer.bom);
    let source_perms = std::fs::metadata(filename).ok().map(|m| m.permissions());
    atomic_write(&backup, &bytes, source_perms)
}

pub fn has_backup(filename: &str) -> bool {
    Path::new(&format!("{}.craye_bak", filename)).exists()
}

pub fn remove_backup(filename: &str) -> Result<()> {
    let backup = format!("{}.craye_bak", filename);
    match std::fs::remove_file(&backup) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

pub fn restore_backup(buffer: &mut Buffer, filename: &str) -> Result<bool> {
    let backup = format!("{}.craye_bak", filename);
    let raw = match std::fs::read(&backup) {
        Ok(b) => b,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e.into()),
    };
    let (bom, contents) = decode_contents(&raw)?;
    let (lines, trailing) = split_contents(&contents);
    let eol = detect_eol(&contents);
    buffer.lines = lines;
    buffer.trailing_newline = trailing;
    buffer.eol = eol;
    buffer.bom = bom;
    buffer.dirty = true;
    buffer.reset_history();
    let _ = std::fs::remove_file(&backup);
    Ok(true)
}

pub fn backup_path(filename: &str) -> String {
    format!("{}.craye_bak", filename)
}