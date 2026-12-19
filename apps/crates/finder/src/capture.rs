use crate::app::Finder;
use rust_glass::headless::Headless;
use rust_glass::prelude::*;

pub fn capture(app: Finder, path: &str, width: u32, height: u32) -> Result<(), String> {
    let mut app = app;
    let mut h = Headless::new(width, height, 1.0)?;
    app.setup(&mut h.ctx);
    h.settle(&mut app, 2.0);
    let pixels = h.pixels();
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(&pixels).map_err(|e| e.to_string())
}
