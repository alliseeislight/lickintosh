use crate::theme::Palette;
use crate::thumbs::Tex;
use rust_glass::Painter;
use rust_glass::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FileKind {
    Folder,
    Image,
    Audio,
    Video,
    Archive,
    Text,
    Other,
}

pub fn kind_of(name: &str, is_dir: bool) -> FileKind {
    if is_dir {
        return FileKind::Folder;
    }
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "avif" | "tiff" => FileKind::Image,
        "mp3" | "flac" | "ogg" | "opus" | "wav" | "m4a" | "aac" => FileKind::Audio,
        "mp4" | "mkv" | "webm" | "mov" | "avi" => FileKind::Video,
        "zip" | "tar" | "gz" | "xz" | "zst" | "7z" | "rar" | "bz2" => FileKind::Archive,
        "txt" | "md" | "rs" | "toml" | "json" | "yaml" | "yml" | "qml" | "sh" | "fish" | "conf" | "log" | "csv" => FileKind::Text,
        _ => FileKind::Other,
    }
}

pub fn kind_label(kind: FileKind) -> &'static str {
    match kind {
        FileKind::Folder => "Dossier",
        FileKind::Image => "Image",
        FileKind::Audio => "Audio",
        FileKind::Video => "Vidéo",
        FileKind::Archive => "Archive",
        FileKind::Text => "Texte",
        FileKind::Other => "Document",
    }
}

pub fn draw_glyph(p: &mut Painter, center: Vec2, size: f32, kind: FileKind, pal: &Palette) {
    match kind {
        FileKind::Folder => {
            let back = pal.folder.lerp(Color::black(1.0), 0.14);
            let tab = Rect::from_center_size(vec2(center.x - size * 0.2, center.y - size * 0.3), vec2(size * 0.46, size * 0.26));
            let body = Rect::from_center_size(vec2(center.x, center.y + size * 0.08), vec2(size, size * 0.72));
            p.fill(tab, Corner::Radius(size * 0.08), back);
            p.fill(body, Corner::Radius(size * 0.1), pal.folder);
            p.gradient(body, Corner::Radius(size * 0.1), Color::white(0.28), Color::white(0.0), vec2(0.5, 0.5));
        }
        FileKind::Image => p.icon(center, size, Icon::Photo, Color::hex(0x34C759)),
        FileKind::Audio => p.icon(center, size, Icon::Music, Color::hex(0xFF2D55)),
        FileKind::Video => p.icon(center, size, Icon::Play, Color::hex(0xAF52DE)),
        _ => {
            let w = size * 0.72;
            let r = Rect::from_center_size(center, vec2(w, size * 0.9));
            p.fill(r, Corner::Radius(size * 0.08), Color::white(0.96));
            p.stroke(r, Corner::Radius(size * 0.08), 1.0, Color::black(0.22));
            let tint = if kind == FileKind::Archive { Color::hex(0xFF9500) } else { Color::black(0.18) };
            for i in 0..3 {
                let y = r.min.y + size * (0.26 + 0.17 * i as f32);
                p.line(vec2(r.min.x + w * 0.2, y), vec2(r.max.x - w * 0.2, y), 1.4, tint);
            }
        }
    }
}

pub fn draw_thumb(p: &mut Painter, center: Vec2, boxed: f32, tex: Tex, alpha: f32) {
    let scale = boxed / tex.width.max(tex.height) as f32;
    let size = vec2(tex.width as f32 * scale, tex.height as f32 * scale);
    let r = Rect::from_center_size(center, size);
    p.image(r, Corner::Radius(5.0), tex.id, rect(0.0, 0.0, 1.0, 1.0), Color::WHITE.alpha(alpha));
    p.stroke(r, Corner::Radius(5.0), 0.5, Color::black(0.15 * alpha));
}

pub fn draw_texture(p: &mut Painter, center: Vec2, size: f32, tex: Tex) {
    let scale = size / tex.width.max(tex.height) as f32;
    let r = Rect::from_center_size(center, vec2(tex.width as f32 * scale, tex.height as f32 * scale));
    p.image(r, 0.0, tex.id, rect(0.0, 0.0, 1.0, 1.0), Color::WHITE);
}
