pub use lickintosh_ui::files::{FileKind as Kind, kind_label, kind_of};
pub use lickintosh_ui::format::{format_date, format_size};
use rust_glass::prelude::Icon;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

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
    pub label: String,
    pub translate: bool,
    pub ejectable: bool,
    pub symbolic: &'static [&'static str],
    pub path: PathBuf,
    pub icon: Icon,
}

pub fn read_dir(path: &Path, show_hidden: bool) -> Result<Vec<Entry>, String> {
    if path == Path::new(RECENT) {
        return Ok(recents());
    }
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
        Place { label: "Dossier personnel".to_string(), translate: true, ejectable: false, symbolic: &["user-home"], path: home(), icon: Icon::Home },
        Place { label: "Bureau".to_string(), translate: true, ejectable: false, symbolic: &["user-desktop", "folder-desktop"], path: user_dir("XDG_DESKTOP_DIR", "Desktop"), icon: Icon::Window },
        Place { label: "Documents".to_string(), translate: true, ejectable: false, symbolic: &["folder-documents"], path: user_dir("XDG_DOCUMENTS_DIR", "Documents"), icon: Icon::Folder },
        Place { label: "Téléchargements".to_string(), translate: true, ejectable: false, symbolic: &["folder-download", "folder-downloads"], path: user_dir("XDG_DOWNLOAD_DIR", "Downloads"), icon: Icon::Download },
        Place { label: "Images".to_string(), translate: true, ejectable: false, symbolic: &["folder-pictures", "folder-images"], path: user_dir("XDG_PICTURES_DIR", "Pictures"), icon: Icon::Photo },
        Place { label: "Musique".to_string(), translate: true, ejectable: false, symbolic: &["folder-music"], path: user_dir("XDG_MUSIC_DIR", "Music"), icon: Icon::Music },
        Place { label: "Vidéos".to_string(), translate: true, ejectable: false, symbolic: &["folder-videos"], path: user_dir("XDG_VIDEOS_DIR", "Videos"), icon: Icon::Play },
        Place { label: "Récents".to_string(), translate: true, ejectable: false, symbolic: &["document-open-recent", "folder-open-recent"], path: PathBuf::from(RECENT), icon: Icon::Calendar },
        Place { label: "Corbeille".to_string(), translate: true, ejectable: false, symbolic: &["user-trash"], path: trash_files_dir(), icon: Icon::Trash },
    ]
}

pub fn volumes() -> Vec<Place> {
    let Ok(text) = std::fs::read_to_string("/proc/self/mountinfo") else { return Vec::new() };
    let mut out: Vec<Place> = Vec::new();
    for line in text.lines() {
        let Some(raw) = line.split_whitespace().nth(4) else { continue };
        let mount = raw.replace("\\040", " ");
        if ["/run/media/", "/media/", "/mnt/"].iter().any(|p| mount.starts_with(p)) {
            let path = PathBuf::from(&mount);
            let label = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| mount.clone());
            if !out.iter().any(|p| p.path == path) {
                out.push(Place { label, translate: false, ejectable: true, symbolic: &["drive-removable-media", "drive-harddisk"], path, icon: Icon::Layers });
            }
        }
    }
    out
}

pub fn all_places() -> Vec<Place> {
    let mut places = places();
    places.extend(volumes());
    places
}

pub const RECENT: &str = "recent:";

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() + 0 && let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
            out.push(v);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

pub fn recents() -> Vec<Entry> {
    let base = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local/share"));
    let Ok(text) = std::fs::read_to_string(base.join("recently-used.xbel")) else { return Vec::new() };
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for part in text.split("href=\"file://").skip(1) {
        let Some(end) = part.find('"') else { continue };
        let path = PathBuf::from(percent_decode(&part[..end]));
        if !seen.insert(path.clone()) {
            continue;
        }
        let Ok(meta) = std::fs::metadata(&path) else { continue };
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let is_dir = meta.is_dir();
        out.push(Entry { kind: kind_of(&name, is_dir), name, path, is_dir, size: if is_dir { 0 } else { meta.len() }, modified: meta.modified().ok() });
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified));
    out.truncate(80);
    out
}

pub fn eject(path: &Path) {
    let _ = Command::new("gio").arg("mount").arg("-u").arg(path).spawn();
}

pub fn compress(paths: &[PathBuf], dir: &Path, suffix: &str) -> Option<PathBuf> {
    let first = paths.first()?;
    let base = if paths.len() == 1 { first.file_name()?.to_string_lossy().to_string() } else { suffix.to_string() };
    let dst = unique_path(dir, &format!("{base}.tar.gz"), "2");
    let mut cmd = Command::new("tar");
    cmd.arg("-czf").arg(&dst).arg("-C").arg(first.parent()?);
    for p in paths {
        cmd.arg(p.file_name()?);
    }
    cmd.status().ok().filter(|s| s.success()).map(|_| dst)
}

pub fn extract(archive: &Path, dir: &Path) -> bool {
    let name = archive.to_string_lossy().to_lowercase();
    let status = if name.ends_with(".zip") {
        Command::new("unzip").arg("-qo").arg(archive).arg("-d").arg(dir).status()
    } else {
        Command::new("tar").arg("-xf").arg(archive).arg("-C").arg(dir).status()
    };
    status.map(|s| s.success()).unwrap_or(false)
}

pub fn open_with_apps(path: &Path) -> Vec<(String, String)> {
    let mime = Command::new("xdg-mime").args(["query", "filetype"]).arg(path).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    if mime.is_empty() {
        return Vec::new();
    }
    let out = Command::new("gio").args(["mime", &mime]).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    let mut apps = Vec::new();
    for line in out.lines() {
        let id = line.trim();
        if !id.ends_with(".desktop") || apps.iter().any(|(_, i): &(String, String)| i == id) {
            continue;
        }
        let name = desktop_name(id).unwrap_or_else(|| id.trim_end_matches(".desktop").to_string());
        apps.push((name, id.to_string()));
        if apps.len() >= 5 {
            break;
        }
    }
    apps
}

fn desktop_name(id: &str) -> Option<String> {
    let dirs = [home().join(".local/share/applications"), PathBuf::from("/usr/share/applications"), PathBuf::from("/usr/local/share/applications")];
    for d in dirs {
        if let Ok(text) = std::fs::read_to_string(d.join(id)) {
            for line in text.lines() {
                if let Some(n) = line.strip_prefix("Name=") {
                    return Some(n.to_string());
                }
            }
        }
    }
    None
}

pub fn launch_with(desktop_id: &str, path: &Path) {
    let _ = Command::new("gtk-launch").arg(desktop_id).arg(path).spawn();
}

pub fn open(path: &Path) {
    let _ = Command::new("xdg-open").arg(path).spawn();
}


pub fn unique_path(dir: &Path, name: &str, suffix: &str) -> PathBuf {
    let direct = dir.join(name);
    if !direct.exists() {
        return direct;
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s.to_string(), format!(".{e}")),
        _ => (name.to_string(), String::new()),
    };
    let mut n = 1;
    loop {
        let label = if n == 1 { format!("{stem} {suffix}{ext}") } else { format!("{stem} {suffix} {n}{ext}") };
        let p = dir.join(label);
        if !p.exists() {
            return p;
        }
        n += 1;
    }
}

fn copy_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    if src.is_dir() {
        std::fs::create_dir_all(dst)?;
        for item in std::fs::read_dir(src)? {
            let item = item?;
            copy_recursive(&item.path(), &dst.join(item.file_name()))?;
        }
        Ok(())
    } else {
        std::fs::copy(src, dst).map(|_| ())
    }
}

pub fn copy_into(src: &Path, dir: &Path, suffix: &str) -> std::io::Result<PathBuf> {
    let name = src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    if src.parent() == Some(dir) {
        let dst = unique_path(dir, &name, suffix);
        copy_recursive(src, &dst)?;
        return Ok(dst);
    }
    let dst = unique_path(dir, &name, suffix);
    copy_recursive(src, &dst)?;
    Ok(dst)
}

pub fn move_into(src: &Path, dir: &Path, suffix: &str) -> std::io::Result<PathBuf> {
    let name = src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    if src.parent() == Some(dir) {
        return Ok(src.to_path_buf());
    }
    let dst = unique_path(dir, &name, suffix);
    if std::fs::rename(src, &dst).is_ok() {
        return Ok(dst);
    }
    copy_recursive(src, &dst)?;
    if src.is_dir() { std::fs::remove_dir_all(src)? } else { std::fs::remove_file(src)? }
    Ok(dst)
}

pub fn create_folder(dir: &Path, name: &str) -> std::io::Result<PathBuf> {
    let p = unique_path(dir, name, "");
    std::fs::create_dir(&p)?;
    Ok(p)
}

pub fn rename(path: &Path, new_name: &str) -> std::io::Result<PathBuf> {
    let dst = path.with_file_name(new_name);
    if dst.exists() && dst != path {
        return Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "exists"));
    }
    std::fs::rename(path, &dst)?;
    Ok(dst)
}

pub fn sort_entries(entries: &mut [Entry], column: usize, ascending: bool) {
    entries.sort_by(|a, b| {
        let primary = match column {
            1 => a.modified.cmp(&b.modified),
            2 => a.size.cmp(&b.size),
            3 => (a.kind as u8).cmp(&(b.kind as u8)),
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        };
        let primary = if ascending { primary } else { primary.reverse() };
        b.is_dir.cmp(&a.is_dir).then(primary).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}

pub fn dir_size(path: &Path, limit: usize) -> (u64, usize) {
    let mut total = 0u64;
    let mut count = 0usize;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for item in rd.flatten() {
            count += 1;
            if count > limit {
                return (total, count);
            }
            let Ok(meta) = item.metadata() else { continue };
            if meta.is_dir() {
                stack.push(item.path());
            } else {
                total += meta.len();
            }
        }
    }
    (total, count)
}

pub fn free_space(path: &Path) -> Option<u64> {
    let out = Command::new("df").args(["--output=avail", "-B1"]).arg(path).output().ok()?;
    String::from_utf8_lossy(&out.stdout).lines().nth(1)?.trim().parse().ok()
}

pub fn make_alias(src: &Path, dir: &Path, suffix: &str) -> std::io::Result<PathBuf> {
    let name = src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let dst = unique_path(dir, &name, suffix);
    std::os::unix::fs::symlink(src, &dst)?;
    Ok(dst)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("lickintosh-finder-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn unique_path_appends_suffix_before_extension() {
        let dir = scratch("unique");
        std::fs::write(dir.join("a.txt"), "x").unwrap();
        assert_eq!(unique_path(&dir, "a.txt", "copie"), dir.join("a copie.txt"));
        std::fs::write(dir.join("a copie.txt"), "x").unwrap();
        assert_eq!(unique_path(&dir, "a.txt", "copie"), dir.join("a copie 2.txt"));
        assert_eq!(unique_path(&dir, "b.txt", "copie"), dir.join("b.txt"));
    }

    #[test]
    fn read_dir_hides_dotfiles_and_puts_folders_first() {
        let dir = scratch("readdir");
        std::fs::write(dir.join("z.txt"), "x").unwrap();
        std::fs::write(dir.join(".hidden"), "x").unwrap();
        std::fs::create_dir(dir.join("dossier")).unwrap();
        let visible = read_dir(&dir, false).unwrap();
        assert_eq!(visible.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), vec!["dossier", "z.txt"]);
        assert_eq!(read_dir(&dir, true).unwrap().len(), 3);
    }

    #[test]
    fn copy_and_move_keep_content_and_never_overwrite() {
        let dir = scratch("copymove");
        let sub = dir.join("sub");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(dir.join("f.txt"), "hello").unwrap();
        let copy = copy_into(&dir.join("f.txt"), &dir, "copie").unwrap();
        assert_eq!(copy, dir.join("f copie.txt"));
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "hello");
        let moved = move_into(&dir.join("f.txt"), &sub, "copie").unwrap();
        assert_eq!(moved, sub.join("f.txt"));
        assert!(!dir.join("f.txt").exists());
        std::fs::write(dir.join("f.txt"), "other").unwrap();
        let again = move_into(&dir.join("f.txt"), &sub, "copie").unwrap();
        assert_eq!(again, sub.join("f copie.txt"));
        assert_eq!(std::fs::read_to_string(sub.join("f.txt")).unwrap(), "hello");
    }

    #[test]
    fn rename_refuses_existing_target() {
        let dir = scratch("rename");
        std::fs::write(dir.join("a"), "1").unwrap();
        std::fs::write(dir.join("b"), "2").unwrap();
        assert!(rename(&dir.join("a"), "b").is_err());
        assert_eq!(rename(&dir.join("a"), "c").unwrap(), dir.join("c"));
    }

    #[test]
    fn sort_by_size_descending_keeps_folders_first() {
        let dir = scratch("sort");
        std::fs::write(dir.join("small"), "x").unwrap();
        std::fs::write(dir.join("big"), "xxxxxxxx").unwrap();
        std::fs::create_dir(dir.join("d")).unwrap();
        let mut e = read_dir(&dir, false).unwrap();
        sort_entries(&mut e, 2, false);
        assert_eq!(e.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), vec!["d", "big", "small"]);
    }

    #[test]
    fn alias_points_to_source() {
        let dir = scratch("alias");
        std::fs::write(dir.join("t"), "x").unwrap();
        let a = make_alias(&dir.join("t"), &dir, "alias").unwrap();
        assert_eq!(std::fs::read_link(a).unwrap(), dir.join("t"));
    }

    #[test]
    fn dir_size_counts_nested_files() {
        let dir = scratch("size");
        std::fs::create_dir(dir.join("n")).unwrap();
        std::fs::write(dir.join("n/a"), "12345").unwrap();
        std::fs::write(dir.join("b"), "123").unwrap();
        assert_eq!(dir_size(&dir, 100).0, 8);
    }
}

pub fn folder_icon_names(path: &Path, places: &[Place]) -> Vec<&'static str> {
    if let Some(p) = places.iter().find(|p| !p.ejectable && p.path == path) {
        return match p.label.as_str() {
            "Dossier personnel" => vec!["user-home", "folder"],
            "Bureau" => vec!["folder-desktop", "folder"],
            "Documents" => vec!["folder-documents", "folder"],
            "Téléchargements" => vec!["folder-download", "folder-downloads", "folder"],
            "Images" => vec!["folder-pictures", "folder"],
            "Musique" => vec!["folder-music", "folder"],
            "Vidéos" => vec!["folder-videos", "folder"],
            _ => vec!["folder"],
        };
    }
    vec!["folder"]
}
