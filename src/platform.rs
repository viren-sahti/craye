use std::env;
use std::fs;
use std::path::PathBuf;

pub fn home_dir() -> PathBuf {
    if cfg!(windows) {
        env::var("USERPROFILE")
            .map(PathBuf::from)
            .ok()
            .or_else(|| {
                let drive = env::var("HOMEDRIVE").ok()?;
                let path = env::var("HOMEPATH").ok()?;
                Some(PathBuf::from(format!("{}{}", drive, path)))
            })
            .unwrap_or_else(|| PathBuf::from("."))
    } else {
        env::var("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("."))
    }
}

pub fn expand_path(path: &str) -> String {
    if path.is_empty() {
        return String::new();
    }
    if path == "~" {
        return home_dir().to_string_lossy().to_string();
    }
    if let Some(rest) = path.strip_prefix("~/") {
        return home_dir().join(rest).to_string_lossy().to_string();
    }
    if let Some(rest) = path.strip_prefix("~\\") {
        return home_dir().join(rest).to_string_lossy().to_string();
    }
    path.to_string()
}

pub fn data_dir() -> PathBuf {
    if cfg!(windows) {
        env::var("APPDATA")
            .map(PathBuf::from)
            .map(|p| p.join("craye"))
            .unwrap_or_else(|_| home_dir().join(".craye"))
    } else if cfg!(target_os = "macos") {
        home_dir()
            .join("Library")
            .join("Application Support")
            .join("craye")
    } else {
        env::var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .map(|p| p.join("craye"))
            .unwrap_or_else(|_| home_dir().join(".local").join("share").join("craye"))
    }
}

pub fn config_dir() -> PathBuf {
    if cfg!(windows) {
        data_dir()
    } else if cfg!(target_os = "macos") {
        home_dir()
            .join("Library")
            .join("Application Support")
            .join("craye")
    } else {
        env::var("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .map(|p| p.join("craye"))
            .unwrap_or_else(|_| home_dir().join(".config").join("craye"))
    }
}

pub fn state_dir() -> PathBuf {
    if cfg!(windows) {
        data_dir()
    } else if cfg!(target_os = "macos") {
        home_dir()
            .join("Library")
            .join("Application Support")
            .join("craye")
    } else {
        env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .map(|p| p.join("craye"))
            .unwrap_or_else(|_| home_dir().join(".local").join("state").join("craye"))
    }
}

pub fn cache_dir() -> PathBuf {
    if cfg!(windows) {
        data_dir()
    } else if cfg!(target_os = "macos") {
        home_dir().join("Library").join("Caches").join("craye")
    } else {
        env::var("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .map(|p| p.join("craye"))
            .unwrap_or_else(|_| home_dir().join(".cache").join("craye"))
    }
}

pub fn theme_dirs() -> Vec<PathBuf> {
    vec![config_dir().join("themes"), data_dir().join("themes")]
}

pub fn plugin_dirs() -> Vec<PathBuf> {
    vec![config_dir().join("plugins"), data_dir().join("plugins")]
}

pub fn ensure_dirs() {
    let dirs = [
        config_dir(),
        config_dir().join("themes"),
        config_dir().join("plugins"),
        data_dir(),
        data_dir().join("themes"),
        data_dir().join("plugins"),
        state_dir(),
        cache_dir(),
    ];
    for d in &dirs {
        let _ = fs::create_dir_all(d);
    }
}
