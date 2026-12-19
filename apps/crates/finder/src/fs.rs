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
    pub path: PathBuf,
    pub icon: Icon,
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
        Place { label: "Dossier personnel".to_string(), translate: true, path: home(), icon: Icon::Home },
        Place { label: "Bureau".to_string(), translate: true, path: user_dir("XDG_DESKTOP_DIR", "Desktop"), icon: Icon::Window },
        Place { label: "Documents".to_string(), translate: true, path: user_dir("XDG_DOCUMENTS_DIR", "Documents"), icon: Icon::Folder },
        Place { label: "Téléchargements".to_string(), translate: true, path: user_dir("XDG_DOWNLOAD_DIR", "Downloads"), icon: Icon::Download },
        Place { label: "Images".to_string(), translate: true, path: user_dir("XDG_PICTURES_DIR", "Pictures"), icon: Icon::Photo },
        Place { label: "Musique".to_string(), translate: true, path: user_dir("XDG_MUSIC_DIR", "Music"), icon: Icon::Music },
        Place { label: "Vidéos".to_string(), translate: true, path: user_dir("XDG_VIDEOS_DIR", "Videos"), icon: Icon::Play },
        Place { label: "Corbeille".to_string(), translate: true, path: trash_files_dir(), icon: Icon::Trash },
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
                out.push(Place { label, translate: false, path, icon: Icon::Layers });
            }
        }
    }
    out
}

pub fn all_places() -> Vec<Place> {
    let mut places = places();
    let trash = places.pop();
    places.extend(volumes());
    places.extend(trash);
    places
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
