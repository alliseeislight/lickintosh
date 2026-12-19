use crate::fs::{self, Entry, Kind, Place};
use lickintosh_ui::chrome::{self, INSET, TOOLBAR_HEIGHT};
use lickintosh_ui::theme::{self, Palette};
use lickintosh_ui::{I18n, ThemeWatcher, palette};
use rust_glass::input::Key;
use rust_glass::Painter;
use rust_glass::prelude::*;
use rust_glass::winit;
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;

const CELL: Vec2 = Vec2 { x: 104.0, y: 112.0 };
const ROW_HEIGHT: f32 = 30.0;

pub struct Finder {
    i18n: Rc<I18n>,
    watcher: Option<ThemeWatcher>,
    dark: bool,
    places: Vec<Place>,
    place: usize,
    cwd: PathBuf,
    history: Vec<PathBuf>,
    position: usize,
    entries: Vec<Entry>,
    selected: HashSet<PathBuf>,
    view: usize,
    search: String,
    show_hidden: bool,
    error: Option<String>,
}

fn truncate(name: &str, max: usize) -> String {
    if name.chars().count() <= max {
        return name.to_string();
    }
    let head: String = name.chars().take(max.saturating_sub(1)).collect();
    format!("{head}…")
}

fn draw_glyph(p: &mut Painter, center: Vec2, size: f32, kind: Kind, pal: &Palette) {
    match kind {
        Kind::Folder => {
            let back = pal.folder.lerp(Color::black(1.0), 0.14);
            let tab = Rect::from_center_size(vec2(center.x - size * 0.2, center.y - size * 0.3), vec2(size * 0.46, size * 0.26));
            let body = Rect::from_center_size(vec2(center.x, center.y + size * 0.08), vec2(size, size * 0.72));
            p.fill(tab, Corner::Radius(size * 0.08), back);
            p.fill(body, Corner::Radius(size * 0.1), pal.folder);
            p.gradient(body, Corner::Radius(size * 0.1), Color::white(0.28), Color::white(0.0), vec2(0.5, 0.5));
        }
        Kind::Image => p.icon(center, size, Icon::Photo, Color::hex(0x34C759)),
        Kind::Audio => p.icon(center, size, Icon::Music, Color::hex(0xFF2D55)),
        Kind::Video => p.icon(center, size, Icon::Play, Color::hex(0xAF52DE)),
        _ => {
            let w = size * 0.72;
            let r = Rect::from_center_size(center, vec2(w, size * 0.9));
            p.fill(r, Corner::Radius(size * 0.08), Color::white(0.96));
            p.stroke(r, Corner::Radius(size * 0.08), 1.0, Color::black(0.22));
            let tint = if kind == Kind::Archive { Color::hex(0xFF9500) } else { Color::black(0.18) };
            for i in 0..3 {
                let y = r.min.y + size * (0.26 + 0.17 * i as f32);
                p.line(vec2(r.min.x + w * 0.2, y), vec2(r.max.x - w * 0.2, y), 1.4, tint);
            }
        }
    }
}

impl Finder {
    pub fn with_options(start: Option<PathBuf>, view: usize) -> Self {
        let mut f = Self::new();
        f.view = view;
        if let Some(p) = start {
            f.navigate(p);
        }
        f
    }

    pub fn new() -> Self {
        let i18n = I18n::new().with(include_str!("../assets/i18n/fr.json"), include_str!("../assets/i18n/en.json"));
        let places = fs::places();
        let cwd = places[0].path.clone();
        let mut f = Self {
            i18n: Rc::new(i18n),
            watcher: None,
            dark: false,
            places,
            place: 0,
            cwd: cwd.clone(),
            history: vec![cwd],
            position: 0,
            entries: Vec::new(),
            selected: HashSet::new(),
            view: 0,
            search: String::new(),
            show_hidden: false,
            error: None,
        };
        f.reload();
        f
    }

    fn reload(&mut self) {
        match fs::read_dir(&self.cwd, self.show_hidden) {
            Ok(e) => {
                self.entries = e;
                self.error = None;
            }
            Err(e) => {
                self.entries.clear();
                self.error = Some(e);
            }
        }
        self.selected.clear();
    }

    fn navigate(&mut self, path: PathBuf) {
        if fs::read_dir(&path, self.show_hidden).is_err() {
            self.error = Some(self.i18n.tr("Impossible d'ouvrir ce dossier").to_string());
            return;
        }
        self.history.truncate(self.position + 1);
        self.history.push(path.clone());
        self.position = self.history.len() - 1;
        self.cwd = path;
        self.search.clear();
        self.reload();
    }

    fn step(&mut self, back: bool) {
        if back && self.position > 0 {
            self.position -= 1;
        } else if !back && self.position + 1 < self.history.len() {
            self.position += 1;
        } else {
            return;
        }
        self.cwd = self.history[self.position].clone();
        self.reload();
    }

    fn parent(&mut self) {
        if let Some(p) = self.cwd.parent() {
            self.navigate(p.to_path_buf());
        }
    }

    fn trash_selected(&mut self) {
        if self.cwd == fs::trash_files_dir() || self.selected.is_empty() {
            return;
        }
        for p in self.selected.iter() {
            let _ = trash::delete(p);
        }
        self.reload();
    }

    fn open_entry(&mut self, index: usize) {
        let Some(e) = self.entries.get(index).cloned() else { return };
        if e.is_dir {
            self.navigate(e.path);
        } else {
            fs::open(&e.path);
        }
    }

    fn visible(&self) -> Vec<usize> {
        let q = self.search.to_lowercase();
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, e)| q.is_empty() || e.name.to_lowercase().contains(&q))
            .map(|(i, _)| i)
            .collect()
    }

    fn shortcuts(&mut self, ctx: &mut Context) {
        if ctx.input.modifiers.command {
            if ctx.input.take_key(Key::Char('[')) {
                self.step(true);
            }
            if ctx.input.take_key(Key::Char(']')) {
                self.step(false);
            }
            if ctx.input.take_key(Key::Up) {
                self.parent();
            }
            if ctx.input.take_key(Key::Backspace) {
                self.trash_selected();
            }
            if ctx.input.modifiers.shift && ctx.input.take_key(Key::Char('.')) {
                self.show_hidden = !self.show_hidden;
                self.reload();
            }
        }
    }

    fn page(&mut self, ctx: &mut Context, f: chrome::Frame, pal: &Palette) {
        let tr = self.i18n.clone();
        let visible = self.visible();
        let mut opened = None;
        let mut clicked: Option<(usize, bool)> = None;
        let view = self.view;
        let entries = &self.entries;
        let selected = &self.selected;
        let message = if let Some(e) = &self.error {
            Some(e.clone())
        } else if entries.is_empty() {
            Some(tr.tr("Dossier vide").to_string())
        } else if visible.is_empty() {
            Some(tr.tr("Aucun résultat").to_string())
        } else {
            None
        };
        region(ctx, "page", f.content.shrink2(vec2(INSET, 0.0)), |ui| {
            if let Some(m) = &message {
                ui.in_rect(Id::new("empty"), rect(f.content.min.x, f.screen.center().y - 20.0, f.content.width(), 40.0), |ui| {
                    ui.align = Align::Center;
                    ui.secondary(m);
                });
                return;
            }
            let top = TOOLBAR_HEIGHT + 2.0 * INSET;
            if view == 0 {
                let gap = 4.0;
                let width = ui.available_width() - 16.0;
                let cols = (((width + gap) / (CELL.x + gap)) as usize).max(1);
                let rows = visible.len().div_ceil(cols);
                ScrollArea::new().id("files").insets(top, 12.0).show_rows(ui, CELL.y, rows, |ui, range| {
                    ui.spacing = 0.0;
                    for r in range {
                        ui.horizontal(|ui| {
                            for c in 0..cols {
                                let Some(&idx) = visible.get(r * cols + c) else { break };
                                let e = &entries[idx];
                                let name = truncate(&e.name, 24);
                                let layout = ui.layout_text(&name, &TextStyle::new(12.0).wrap(CELL.x - 12.0));
                                let res = ui.allocate_response(CELL, Sense::Click);
                                let is_sel = selected.contains(&e.path);
                                let mut p = ui.painter();
                                let body = res.rect.shrink(2.0);
                                if is_sel {
                                    p.fill(body, Corner::Radius(12.0), pal.selection);
                                } else if res.hovered {
                                    p.fill(body, Corner::Radius(12.0), Color::black(0.05));
                                }
                                let icon_center = vec2(res.rect.center().x, res.rect.min.y + 46.0);
                                draw_glyph(&mut p, icon_center, 56.0, e.kind, pal);
                                let label = Rect { min: vec2(res.rect.min.x + 6.0, res.rect.min.y + 78.0), max: vec2(res.rect.max.x - 6.0, res.rect.max.y - 2.0) };
                                p.text_centered(label, &layout, ui_text(pal, is_sel), 1.0);
                                if res.double_clicked {
                                    opened = Some(idx);
                                } else if res.clicked() {
                                    clicked = Some((idx, ui.ctx.input.modifiers.command));
                                }
                            }
                        });
                    }
                });
            } else {
                ScrollArea::new().id("list").insets(top, 12.0).show_rows(ui, ROW_HEIGHT, visible.len(), |ui, range| {
                    ui.spacing = 0.0;
                    for i in range {
                        let idx = visible[i];
                        let e = &entries[idx];
                        let w = ui.available_width() - 12.0;
                        let name = truncate(&e.name, 60);
                        let style = TextStyle::new(13.0);
                        let name_l = ui.layout_text(&name, &style);
                        let date_l = ui.layout_text(&fs::format_date(e.modified), &TextStyle::new(12.0));
                        let size_text = if e.is_dir { String::new() } else { fs::format_size(e.size, tr.tr("o")) };
                        let size_l = ui.layout_text(&size_text, &TextStyle::new(12.0));
                        let kind_l = ui.layout_text(tr.tr(fs::kind_label(e.kind)), &TextStyle::new(12.0));
                        let res = ui.allocate_response(vec2(w, ROW_HEIGHT), Sense::Click);
                        let is_sel = selected.contains(&e.path);
                        let mut p = ui.painter();
                        let body = res.rect.shrink2(vec2(0.0, 1.0));
                        if is_sel {
                            p.fill(body, Corner::Radius(8.0), pal.selection);
                        } else if res.hovered {
                            p.fill(body, Corner::Radius(8.0), Color::black(0.05));
                        } else if i % 2 == 1 {
                            p.fill(body, Corner::Radius(8.0), Color::black(0.025));
                        }
                        draw_glyph(&mut p, vec2(res.rect.min.x + 20.0, res.rect.center().y), 18.0, e.kind, pal);
                        let text_color = ui_text(pal, is_sel);
                        p.text(vec2(res.rect.min.x + 38.0, res.rect.center().y - name_l.size.y * 0.5), &name_l, text_color);
                        let sec = pal.text_secondary;
                        p.text(vec2(res.rect.max.x - 400.0, res.rect.center().y - date_l.size.y * 0.5), &date_l, sec);
                        p.text(vec2(res.rect.max.x - 230.0, res.rect.center().y - size_l.size.y * 0.5), &size_l, sec);
                        p.text(vec2(res.rect.max.x - 130.0, res.rect.center().y - kind_l.size.y * 0.5), &kind_l, sec);
                        if res.double_clicked {
                            opened = Some(idx);
                        } else if res.clicked() {
                            clicked = Some((idx, ui.ctx.input.modifiers.command));
                        }
                    }
                });
            }
        });
        if let Some((idx, additive)) = clicked {
            let path = self.entries[idx].path.clone();
            if !additive {
                self.selected.clear();
            }
            if !self.selected.remove(&path) || !additive {
                self.selected.insert(path);
            }
        }
        if let Some(idx) = opened {
            self.open_entry(idx);
        }
    }

    fn sidebar(&mut self, ctx: &mut Context, f: chrome::Frame) {
        let tr = self.i18n.clone();
        let items: Vec<(Icon, &str)> = self.places.iter().map(|p| (p.icon, tr.tr(p.label))).collect();
        let mut selected = self.place;
        let mut changed = false;
        let labels = [tr.tr("Fermer"), tr.tr("Réduire"), tr.tr("Agrandir")];
        let mut light = None;
        let origin = vec2(f.sidebar.min.x + 20.0, f.sidebar.min.y + 20.0);
        chrome::sidebar(ctx, "sidebar", f.sidebar, |ui| {
            light = chrome::traffic_lights(ui, origin, labels);
            ui.space(30.0);
            ui.secondary(tr.tr("Favoris"));
            ui.space(4.0);
            changed = nav_list(ui, &mut selected, &items);
        });
        if let Some(i) = light {
            chrome::window_action(ctx, i);
        }
        if changed {
            self.place = selected;
            let path = self.places[selected].path.clone();
            self.navigate(path);
        }
    }

    fn toolbar(&mut self, ctx: &mut Context, f: chrome::Frame) {
        let tr = self.i18n.clone();
        let y = f.toolbar_y;
        let left = f.content.min.x + 12.0;
        let can_back = self.position > 0;
        let can_forward = self.position + 1 < self.history.len();
        let (mut back, mut forward) = (false, false);
        chrome::toolbar_group(ctx, "nav", rect(left, y, 92.0, 40.0), |ui| {
            ui.horizontal(|ui| {
                ui.add_enabled(can_back, |ui| back = ui.icon_button(Icon::ChevronLeft).clicked());
                ui.add_enabled(can_forward, |ui| forward = ui.icon_button(Icon::ChevronRight).clicked());
            });
        });
        if back {
            self.step(true);
        }
        if forward {
            self.step(false);
        }
        let title = self.cwd.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "/".into());
        let title = if self.place == self.places.len() - 1 && self.cwd == fs::trash_files_dir() { tr.tr("Corbeille").to_string() } else { title };
        region(ctx, "title", rect(left + 108.0, y + 9.0, 260.0, 26.0), |ui| {
            ui.strong(&title);
        });
        let right = f.screen.max.x - 12.0;
        let search_w = 190.0;
        chrome::toolbar_group(ctx, "search", rect(right - search_w, y, search_w, 40.0), |ui| {
            ui.search_field(&mut self.search, tr.tr("Rechercher"));
        });
        let labels = [tr.tr("Icônes"), tr.tr("Liste")];
        let seg_w = 150.0;
        chrome::toolbar_group(ctx, "view", rect(right - search_w - 12.0 - seg_w, y, seg_w, 40.0), |ui| {
            ui.add(Segmented::new(&mut self.view, &labels).width(seg_w - 12.0));
        });
        let mut hidden = self.show_hidden;
        let mut toggle = false;
        chrome::toolbar_group(ctx, "options", rect(right - search_w - seg_w - 68.0, y, 44.0, 40.0), |ui| {
            let menu = MenuButton::new("").icon(Icon::Ellipsis).show(ui, |ui| {
                if ui.add(MenuItem::new(tr.tr("Afficher les fichiers cachés")).checked(hidden)).clicked() {
                    hidden = !hidden;
                    toggle = true;
                }
            });
            if toggle {
                ui.ctx.set_popup(menu.id, false);
            }
        });
        if toggle {
            self.show_hidden = hidden;
            self.reload();
        }
    }
}

fn ui_text(pal: &Palette, selected: bool) -> Color {
    let _ = selected;
    if pal.window.luma() < 0.5 { Color::white(0.92) } else { Color::black(0.88) }
}

impl App for Finder {
    fn setup(&mut self, ctx: &mut Context) {
        let watcher = ThemeWatcher::start(ctx.waker());
        self.dark = watcher.dark();
        theme::apply(ctx, self.dark);
        self.watcher = Some(watcher);
    }

    fn window_created(&mut self, window: &winit::window::Window) {
        window.set_decorations(false);
    }

    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        if let Some(w) = &self.watcher {
            let d = w.dark();
            if d != self.dark {
                self.dark = d;
                theme::apply(ctx, d);
            }
        }
        let pal = palette(self.dark);
        chrome::background(ctx, &pal);
        let f = chrome::frame(ctx.screen);
        self.shortcuts(ctx);
        self.page(ctx, f, &pal);
        self.sidebar(ctx, f);
        self.toolbar(ctx, f);
    }
}
