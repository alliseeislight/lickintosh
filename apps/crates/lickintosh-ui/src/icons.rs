use crate::thumbs::Tex;
use rust_glass::prelude::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct IconTheme {
    pub name: String,
    colored: HashMap<String, PathBuf>,
    symbolic: HashMap<String, PathBuf>,
    cache: HashMap<(PathBuf, u32, bool), Option<Tex>>,
}

fn roots() -> Vec<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let mut out = vec![home.join(".icons"), home.join(".local/share/icons")];
    if let Some(d) = std::env::var_os("XDG_DATA_HOME") {
        out.push(PathBuf::from(d).join("icons"));
    }
    if let Some(dirs) = std::env::var_os("XDG_DATA_DIRS") {
        for d in std::env::split_paths(&dirs) {
            out.push(d.join("icons"));
        }
    }
    out.push(PathBuf::from("/usr/local/share/icons"));
    out.push(PathBuf::from("/usr/share/icons"));
    out
}

fn gsettings_theme() -> Option<String> {
    let out = Command::new("gsettings").args(["get", "org.gnome.desktop.interface", "icon-theme"]).output().ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().trim_matches('\'').to_string();
    if s.is_empty() { None } else { Some(s) }
}

fn candidates(dark: bool) -> Vec<String> {
    let mut v = Vec::new();
    if let Ok(t) = std::env::var("LICKINTOSH_ICON_THEME") {
        v.push(t);
    }
    v.push(if dark { "MacTahoe-dark".into() } else { "MacTahoe-light".into() });
    v.push("MacTahoe".into());
    if let Some(t) = gsettings_theme() {
        v.push(t);
    }
    v
}

fn scan(dir: &Path, strip_symbolic: bool, out: &mut HashMap<String, PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for item in rd.flatten() {
        let p = item.path();
        if p.extension().and_then(|e| e.to_str()) != Some("svg") {
            continue;
        }
        let Some(stem) = p.file_stem().map(|s| s.to_string_lossy().to_string()) else { continue };
        let key = if strip_symbolic { stem.trim_end_matches("-symbolic").to_string() } else { stem };
        out.entry(key).or_insert(p);
    }
}

impl IconTheme {
    pub fn load(dark: bool) -> Option<Self> {
        for name in candidates(dark) {
            for root in roots() {
                let base = root.join(&name);
                if !base.join("index.theme").exists() {
                    continue;
                }
                let mut colored = HashMap::new();
                let mut symbolic = HashMap::new();
                for ctx in ["places", "mimes", "devices", "apps"] {
                    scan(&base.join(ctx).join("scalable"), false, &mut colored);
                }
                for ctx in ["places", "devices", "mimes", "actions", "status"] {
                    scan(&base.join(ctx).join("symbolic"), true, &mut symbolic);
                }
                if colored.is_empty() && symbolic.is_empty() {
                    continue;
                }
                return Some(Self { name, colored, symbolic, cache: HashMap::new() });
            }
        }
        None
    }

    pub fn get(&mut self, ctx: &mut Context, names: &[&str], size: f32) -> Option<Tex> {
        let path = names.iter().find_map(|n| self.colored.get(*n))?.clone();
        self.texture(ctx, path, size, false)
    }

    pub fn symbolic(&mut self, ctx: &mut Context, names: &[&str], size: f32) -> Option<Tex> {
        let path = names.iter().find_map(|n| self.symbolic.get(*n))?.clone();
        self.texture(ctx, path, size, true)
    }

    pub fn has(&self, names: &[&str]) -> bool {
        names.iter().any(|n| self.colored.contains_key(*n))
    }

    fn texture(&mut self, ctx: &mut Context, path: PathBuf, size: f32, white: bool) -> Option<Tex> {
        let bucket = [32u32, 64, 128, 256].into_iter().find(|b| *b as f32 >= size * 2.0).unwrap_or(256);
        let key = (path.clone(), bucket, white);
        if let Some(t) = self.cache.get(&key) {
            return *t;
        }
        let tex = rasterize(&path, bucket, white).map(|(w, h, rgba)| Tex { id: ctx.add_image(w, h, rgba), width: w, height: h });
        self.cache.insert(key, tex);
        tex
    }

    pub fn clear(&mut self, ctx: &mut Context) {
        for (_, t) in self.cache.drain() {
            if let Some(t) = t {
                ctx.remove_image(t.id);
            }
        }
    }
}

fn rasterize(path: &Path, px: u32, white: bool) -> Option<(u32, u32, Vec<u8>)> {
    let mut data = std::fs::read_to_string(path).ok()?;
    if white {
        for c in ["#dedede", "#363636", "#2e3436", "#222222", "#232629", "#eff0f1", "#000000"] {
            data = data.replace(c, "#ffffff");
        }
    }
    let tree = resvg::usvg::Tree::from_data(data.as_bytes(), &resvg::usvg::Options::default()).ok()?;
    let size = tree.size();
    let scale = px as f32 / size.width().max(size.height());
    let w = (size.width() * scale).ceil().max(1.0) as u32;
    let h = (size.height() * scale).ceil().max(1.0) as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h)?;
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    let mut rgba = pixmap.take();
    for px in rgba.chunks_exact_mut(4) {
        let a = px[3] as u32;
        if a > 0 && a < 255 {
            px[0] = ((px[0] as u32 * 255) / a).min(255) as u8;
            px[1] = ((px[1] as u32 * 255) / a).min(255) as u8;
            px[2] = ((px[2] as u32 * 255) / a).min(255) as u8;
        }
    }
    Some((w, h, rgba))
}

pub fn mime_icon_names(name: &str, is_dir: bool) -> Vec<&'static str> {
    if is_dir {
        return vec!["folder"];
    }
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default();
    let mut v: Vec<&'static str> = match ext.as_str() {
        "png" => vec!["image-png", "image-x-generic"],
        "jpg" | "jpeg" => vec!["image-jpeg", "image-x-generic"],
        "gif" | "webp" | "bmp" | "avif" | "tiff" | "svg" => vec!["image-x-generic"],
        "mp3" | "flac" | "ogg" | "opus" | "wav" | "m4a" | "aac" => vec!["audio-x-generic"],
        "mp4" | "mkv" | "webm" | "mov" | "avi" => vec!["video-x-generic"],
        "pdf" => vec!["application-pdf"],
        "md" => vec!["text-markdown", "text-x-markdown", "text-x-generic"],
        "rs" => vec!["text-rust", "text-x-rust", "text-x-generic"],
        "py" => vec!["text-x-python", "text-x-generic"],
        "sh" | "fish" | "bash" => vec!["application-x-shellscript", "text-x-script", "text-x-generic"],
        "json" => vec!["application-json", "text-x-generic"],
        "csv" => vec!["text-csv", "text-x-generic"],
        "html" | "htm" => vec!["text-html", "text-x-generic"],
        "zip" => vec!["application-zip", "package-x-generic"],
        "tar" | "gz" | "xz" | "zst" | "bz2" | "tgz" => vec!["application-x-compressed-tar", "application-x-archive", "package-x-generic"],
        "7z" | "rar" => vec!["application-x-archive", "package-x-generic"],
        "iso" => vec!["application-x-cd-image"],
        "txt" | "log" | "conf" | "toml" | "yaml" | "yml" => vec!["text-x-generic"],
        _ => vec!["text-x-generic"],
    };
    v.push("unknown");
    v
}
