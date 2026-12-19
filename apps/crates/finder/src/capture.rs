use crate::app::Finder;
use rust_glass::headless::Headless;
use rust_glass::input::{Event, Key, Modifiers};
use rust_glass::prelude::*;

fn write_png(path: &str, pixels: &[u8], width: u32, height: u32) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(pixels).map_err(|e| e.to_string())
}

fn key_from(name: &str) -> Option<Key> {
    Some(match name {
        "Enter" => Key::Enter,
        "Escape" => Key::Escape,
        "Up" => Key::Up,
        "Down" => Key::Down,
        "Left" => Key::Left,
        "Right" => Key::Right,
        "Delete" => Key::Delete,
        "Backspace" => Key::Backspace,
        "Tab" => Key::Tab,
        "Space" => Key::Space,
        s if s.chars().count() == 1 => Key::Char(s.chars().next()?),
        _ => return None,
    })
}

pub fn capture(app: Finder, path: &str, script: &str, width: u32, height: u32) -> Result<(), String> {
    let mut app = app;
    let mut h = Headless::new(width, height, 1.0)?;
    app.setup(&mut h.ctx);
    h.settle(&mut app, 2.0);
    let dt = 1.0 / 60.0;
    for token in script.split(';').map(str::trim).filter(|t| !t.is_empty()) {
        let (cmd, arg) = token.split_once(':').unwrap_or((token, ""));
        match cmd {
            "m" => {
                let (x, y) = arg.split_once(',').ok_or("m:x,y")?;
                let p = vec2(x.parse::<f32>().map_err(|e| e.to_string())?, y.parse::<f32>().map_err(|e| e.to_string())?);
                h.step(&mut app, dt, &[Event::PointerMoved(p)]);
            }
            "c" => {
                h.step(&mut app, dt, &[Event::PointerDown]);
                h.step(&mut app, dt, &[Event::PointerUp]);
                h.step(&mut app, dt, &[]);
            }
            "d" => {
                h.step(&mut app, dt, &[Event::PointerDown]);
            }
            "u" => {
                h.step(&mut app, dt, &[Event::PointerUp]);
                h.step(&mut app, dt, &[]);
            }
            "r" => {
                h.step(&mut app, dt, &[Event::SecondaryDown]);
                h.step(&mut app, dt, &[]);
            }
            "k" => {
                let key = key_from(arg).ok_or_else(|| format!("unknown key {arg}"))?;
                h.step(&mut app, dt, &[Event::Key(key)]);
            }
            "t" => {
                h.step(&mut app, dt, &[Event::Text(arg.to_string())]);
            }
            "mod" => {
                let m = match arg {
                    "shift" => Modifiers { shift: true, ..Default::default() },
                    "ctrl" => Modifiers { ctrl: true, command: true, ..Default::default() },
                    _ => Modifiers::default(),
                };
                h.step(&mut app, dt, &[Event::Modifiers(m)]);
            }
            "w" => h.settle(&mut app, 1.0),
            "shot" => {
                h.settle(&mut app, 1.0);
                write_png(arg, &h.pixels(), width, height)?;
            }
            other => return Err(format!("unknown step {other}")),
        }
    }
    h.settle(&mut app, 1.0);
    write_png(path, &h.pixels(), width, height)
}
