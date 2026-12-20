use rust_glass::prelude::*;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub fn system_prefers_dark() -> bool {
    if let Ok(v) = std::env::var("LICKINTOSH_THEME") {
        match v.as_str() {
            "dark" => return true,
            "light" => return false,
            _ => {}
        }
    }
    let out = Command::new("gsettings").args(["get", "org.gnome.desktop.interface", "color-scheme"]).output();
    if let Ok(o) = out {
        let s = String::from_utf8_lossy(&o.stdout).to_lowercase();
        if s.contains("dark") {
            return true;
        }
        if s.contains("light") || s.contains("default") {
            return false;
        }
    }
    std::env::var("GTK_THEME").map(|t| t.to_lowercase().contains("dark")).unwrap_or(false)
}

pub struct ThemeWatcher {
    dark: Arc<AtomicBool>,
}

impl ThemeWatcher {
    pub fn start(waker: Option<rust_glass::Waker>) -> Self {
        let dark = Arc::new(AtomicBool::new(system_prefers_dark()));
        let shared = dark.clone();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_secs(3));
                let now = system_prefers_dark();
                if shared.swap(now, Ordering::Relaxed) != now {
                    if let Some(w) = &waker {
                        w.wake();
                    }
                }
            }
        });
        Self { dark }
    }

    pub fn dark(&self) -> bool {
        self.dark.load(Ordering::Relaxed)
    }
}

pub struct Palette {
    pub window: Color,
    pub accent: Color,
    pub folder: Color,
    pub selection: Color,
    pub text_secondary: Color,
}

impl Palette {
    pub fn text(&self) -> Color {
        if self.window.luma() < 0.5 { Color::white(0.92) } else { Color::black(0.88) }
    }
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            window: Color::hex(0x1E1E20),
            accent: Color::hex(0x0A84FF),
            folder: Color::hex(0x4BA3F5),
            selection: Color::hex(0x0A84FF).alpha(0.35),
            text_secondary: Color::white(0.55),
        }
    } else {
        Palette {
            window: Color::hex(0xF4F4F6),
            accent: Color::hex(0x007AFF),
            folder: Color::hex(0x5AB0F7),
            selection: Color::hex(0x007AFF).alpha(0.22),
            text_secondary: Color::black(0.5),
        }
    }
}

pub fn apply(ctx: &mut Context, dark: bool) {
    let p = palette(dark);
    ctx.theme.dark = dark;
    ctx.theme.accent = p.accent;
    ctx.theme.glass_tint = 0.35;
    ctx.theme.body_size = 13.0;
    tune_glass(ctx);
}

fn tune_glass(ctx: &mut Context) {
    let Ok(spec) = std::env::var("LICKINTOSH_GLASS") else { return };
    for pair in spec.split(',') {
        let Some((key, value)) = pair.split_once('=') else { continue };
        let Ok(v) = value.trim().parse::<f32>() else { continue };
        for m in [&mut ctx.theme.regular, &mut ctx.theme.thick, &mut ctx.theme.clear] {
            match key.trim() {
                "refraction" => m.refraction = v,
                "depth" => m.depth = v,
                "dispersion" => m.dispersion = v,
                "blur" => m.blur = v,
                "saturation" => m.saturation = v,
                "rim" => m.rim = v,
                "rim_width" => m.rim_width = v,
                "dark_edge" => m.dark_edge = v,
                "inner_glow" => m.inner_glow = v,
                "shadow" => m.shadow = v,
                "shadow_radius" => m.shadow_radius = v,
                "liquidity" => m.liquidity = v,
                _ => {}
            }
        }
        if key.trim() == "tint" {
            ctx.theme.glass_tint = v;
        }
    }
}
