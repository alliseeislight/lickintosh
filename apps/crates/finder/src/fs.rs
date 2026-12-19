use rust_glass::prelude::Icon;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Folder,
    Image,
    Audio,
    Video,
    Archive,
    Text,
    Other,
}

#[derive(Clone)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub kind: Kind,
}

pub struct Place {
    pub label: &'static str,
    pub path: PathBuf,
    pub icon: Icon,
}

pub fn kind_of(name: &str, is_dir: bool) -> Kind {
    if is_dir {
        return Kind::Folder;
    }
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "avif" | "tiff" => Kind::Image,
        "mp3" | "flac" | "ogg" | "opus" | "wav" | "m4a" | "aac" => Kind::Audio,
        "mp4" | "mkv" | "webm" | "mov" | "avi" => Kind::Video,
        "zip" | "tar" | "gz" | "xz" | "zst" | "7z" | "rar" | "bz2" => Kind::Archive,
        "txt" | "md" | "rs" | "toml" | "json" | "yaml" | "yml" | "qml" | "sh" | "fish" | "conf" | "log" | "csv" => Kind::Text,
        _ => Kind::Other,
    }
}

pub fn kind_label(kind: Kind) -> &'static str {
    match kind {
        Kind::Folder => "Dossier",
        Kind::Image => "Image",
        Kind::Audio => "Audio",
        Kind::Video => "Vidéo",
        Kind::Archive => "Archive",
        Kind::Text => "Texte",
        Kind::Other => "Document",
    }
}

pub fn read_dir(path: &Path, show_hidden: bool) -> Result<Vec<Entry>, String> {
    let rd = std::fs::read_dir(path).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for item in rd.flatten() {
        let name = item.file_name().to_string_lossy().to_string();
        if !show_hidden && name.starts_with('.') {
            continue;
        }
        let meta = std::fs::metadata(item.path()).or_else(|_| item.metadata());
        let Ok(meta) = meta else { continue };
        let is_dir = meta.is_dir();
        out.push(Entry {
            kind: kind_of(&name, is_dir),
            name,
            path: item.path(),
            is_dir,
            size: if is_dir { 0 } else { meta.len() },
            modified: meta.modified().ok(),
        });
    }
    out.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Ok(out)
}

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

fn user_dir(key: &str, fallback: &str) -> PathBuf {
    let home = home();
    let cfg = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".config"));
    if let Ok(text) = std::fs::read_to_string(cfg.join("user-dirs.dirs")) {
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix(key).and_then(|r| r.strip_prefix('=')) {
                let v = rest.trim().trim_matches('"').replace("$HOME", &home.to_string_lossy());
                if !v.is_empty() {
                    return PathBuf::from(v);
                }
            }
        }
    }
    home.join(fallback)
}

pub fn trash_files_dir() -> PathBuf {
    let data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local/share"));
    data.join("Trash/files")
}

pub fn places() -> Vec<Place> {
    vec![
        Place { label: "Dossier personnel", path: home(), icon: Icon::Home },
        Place { label: "Bureau", path: user_dir("XDG_DESKTOP_DIR", "Desktop"), icon: Icon::Window },
        Place { label: "Documents", path: user_dir("XDG_DOCUMENTS_DIR", "Documents"), icon: Icon::Folder },
        Place { label: "Téléchargements", path: user_dir("XDG_DOWNLOAD_DIR", "Downloads"), icon: Icon::Download },
        Place { label: "Images", path: user_dir("XDG_PICTURES_DIR", "Pictures"), icon: Icon::Photo },
        Place { label: "Musique", path: user_dir("XDG_MUSIC_DIR", "Music"), icon: Icon::Music },
        Place { label: "Vidéos", path: user_dir("XDG_VIDEOS_DIR", "Videos"), icon: Icon::Play },
        Place { label: "Corbeille", path: trash_files_dir(), icon: Icon::Trash },
    ]
}

pub fn open(path: &Path) {
    let _ = Command::new("xdg-open").arg(path).spawn();
}

pub fn format_size(bytes: u64, unit: &str) -> String {
    const STEP: f64 = 1000.0;
    let prefixes = ["", "K", "M", "G", "T"];
    let mut v = bytes as f64;
    let mut i = 0;
    while v >= STEP && i < prefixes.len() - 1 {
        v /= STEP;
        i += 1;
    }
    if i == 0 { format!("{bytes} {unit}") } else { format!("{v:.1} {}{unit}", prefixes[i]) }
}

pub fn format_date(t: Option<SystemTime>) -> String {
    match t {
        Some(t) => chrono::DateTime::<chrono::Local>::from(t).format("%d/%m/%Y %H:%M").to_string(),
        None => String::new(),
    }
}
