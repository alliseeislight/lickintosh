use rust_glass::prelude::*;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

const THUMB_SIZE: u32 = 128;
const PREVIEW_SIZE: u32 = 1100;
const MAX_FILE: u64 = 96 * 1024 * 1024;
const KEEP: usize = 600;

pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

enum Request {
    Thumb(PathBuf),
    Preview(PathBuf),
}

enum Done {
    Thumb(PathBuf, Option<Pixels>),
    Preview(PathBuf, Option<Pixels>),
}

#[derive(Clone, Copy)]
pub struct Tex {
    pub id: ImageId,
    pub width: u32,
    pub height: u32,
}

pub struct Thumbs {
    requests: Sender<Request>,
    done: Receiver<Done>,
    textures: HashMap<PathBuf, Option<Tex>>,
    pending: HashSet<PathBuf>,
    order: VecDeque<PathBuf>,
    preview: Option<(PathBuf, Option<Tex>)>,
}

fn cache_dir() -> PathBuf {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".cache"));
    base.join("thumbnails/normal")
}

fn encode_uri(path: &Path) -> String {
    let mut out = String::from("file://");
    for b in path.to_string_lossy().bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~' | b'/') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn cache_path(path: &Path) -> PathBuf {
    let digest = md5::compute(encode_uri(path).as_bytes());
    cache_dir().join(format!("{digest:x}.png"))
}

fn to_pixels(img: image::DynamicImage) -> Pixels {
    let rgba = img.to_rgba8();
    Pixels { width: rgba.width(), height: rgba.height(), rgba: rgba.into_raw() }
}

fn modified_secs(path: &Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn save_cache(path: &Path, thumb: &image::RgbaImage) {
    let target = cache_path(path);
    let Some(dir) = target.parent() else { return };
    if std::fs::create_dir_all(dir).is_err() {
        return;
    }
    let tmp = target.with_extension("tmp");
    let Ok(file) = std::fs::File::create(&tmp) else { return };
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), thumb.width(), thumb.height());
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let _ = enc.add_text_chunk("Thumb::URI".to_string(), encode_uri(path));
    let _ = enc.add_text_chunk("Thumb::MTime".to_string(), modified_secs(path).to_string());
    let ok = enc.write_header().and_then(|mut w| w.write_image_data(thumb.as_raw())).is_ok();
    if ok {
        let _ = std::fs::rename(&tmp, &target);
    } else {
        let _ = std::fs::remove_file(&tmp);
    }
}

fn cached_valid(path: &Path) -> Option<Pixels> {
    let target = cache_path(path);
    let file = std::fs::File::open(&target).ok()?;
    let decoder = png::Decoder::new(std::io::BufReader::new(file));
    let reader = decoder.read_info().ok()?;
    let mtime = reader
        .info()
        .uncompressed_latin1_text
        .iter()
        .find(|t| t.keyword == "Thumb::MTime")
        .and_then(|t| t.text.parse::<u64>().ok())?;
    if mtime != modified_secs(path) {
        return None;
    }
    let img = image::open(&target).ok()?;
    Some(to_pixels(img))
}

fn make_thumb(path: &Path) -> Option<Pixels> {
    if let Some(p) = cached_valid(path) {
        return Some(p);
    }
    if std::fs::metadata(path).ok()?.len() > MAX_FILE {
        return None;
    }
    let img = image::open(path).ok()?;
    let thumb = img.thumbnail(THUMB_SIZE, THUMB_SIZE).to_rgba8();
    save_cache(path, &thumb);
    Some(to_pixels(image::DynamicImage::ImageRgba8(thumb)))
}

fn make_preview(path: &Path) -> Option<Pixels> {
    if std::fs::metadata(path).ok()?.len() > MAX_FILE {
        return None;
    }
    let img = image::open(path).ok()?;
    Some(to_pixels(img.thumbnail(PREVIEW_SIZE, PREVIEW_SIZE)))
}

impl Thumbs {
    pub fn new(waker: Option<rust_glass::Waker>) -> Self {
        let (requests, rx) = channel::<Request>();
        let (tx, done) = channel::<Done>();
        let rx = Arc::new(Mutex::new(rx));
        for _ in 0..2 {
            let rx = rx.clone();
            let tx = tx.clone();
            let waker = waker.clone();
            std::thread::spawn(move || {
                loop {
                    let req = { rx.lock().ok().and_then(|r| r.recv().ok()) };
                    let Some(req) = req else { break };
                    let out = match req {
                        Request::Thumb(p) => {
                            let px = make_thumb(&p);
                            Done::Thumb(p, px)
                        }
                        Request::Preview(p) => {
                            let px = make_preview(&p);
                            Done::Preview(p, px)
                        }
                    };
                    if tx.send(out).is_err() {
                        break;
                    }
                    if let Some(w) = &waker {
                        w.wake();
                    }
                }
            });
        }
        Self { requests, done, textures: HashMap::new(), pending: HashSet::new(), order: VecDeque::new(), preview: None }
    }

    pub fn pump(&mut self, ctx: &mut Context) {
        while let Ok(d) = self.done.try_recv() {
            match d {
                Done::Thumb(path, px) => {
                    self.pending.remove(&path);
                    let tex = px.map(|p| Tex { id: ctx.add_image(p.width, p.height, p.rgba), width: p.width, height: p.height });
                    self.textures.insert(path.clone(), tex);
                    self.order.push_back(path);
                    while self.order.len() > KEEP {
                        if let Some(old) = self.order.pop_front()
                            && let Some(Some(t)) = self.textures.remove(&old)
                        {
                            ctx.remove_image(t.id);
                        }
                    }
                    ctx.request_repaint();
                }
                Done::Preview(path, px) => {
                    if self.preview.as_ref().map(|(p, _)| p == &path).unwrap_or(false) {
                        let tex = px.map(|p| Tex { id: ctx.add_image(p.width, p.height, p.rgba), width: p.width, height: p.height });
                        if let Some((_, slot)) = self.preview.as_mut() {
                            *slot = tex;
                        }
                        ctx.request_repaint();
                    }
                }
            }
        }
    }

    pub fn get(&mut self, path: &Path) -> Option<Tex> {
        if let Some(t) = self.textures.get(path) {
            return *t;
        }
        if self.pending.insert(path.to_path_buf()) {
            let _ = self.requests.send(Request::Thumb(path.to_path_buf()));
        }
        None
    }

    pub fn open_preview(&mut self, ctx: &mut Context, path: &Path) {
        if self.preview.as_ref().map(|(p, _)| p == path).unwrap_or(false) {
            return;
        }
        self.close_preview(ctx);
        self.preview = Some((path.to_path_buf(), None));
        let _ = self.requests.send(Request::Preview(path.to_path_buf()));
    }

    pub fn close_preview(&mut self, ctx: &mut Context) {
        if let Some((_, Some(t))) = self.preview.take() {
            ctx.remove_image(t.id);
        }
    }

    pub fn preview(&self) -> Option<Tex> {
        self.preview.as_ref().and_then(|(_, t)| *t)
    }
}
