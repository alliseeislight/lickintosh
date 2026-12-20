use crate::chrome;
use crate::format::truncate;
use crate::theme::Palette;
use rust_glass::prelude::*;

pub fn nav_buttons(ctx: &mut Context, id: &'static str, pos: Vec2, can_back: bool, can_forward: bool) -> (bool, bool) {
    let area = rect(pos.x, pos.y, 92.0, 40.0);
    let (mut back, mut forward) = (false, false);
    chrome::toolbar_group(ctx, id, area, |ui| {
        let text = ui.surface.text_color();
        for (i, (icon, enabled)) in [(Icon::ChevronLeft, can_back), (Icon::ChevronRight, can_forward)].into_iter().enumerate() {
            let half = rect(area.min.x + 46.0 * i as f32, area.min.y, 46.0, area.height());
            let res = ui.interact(Id::new((id, i)), half, Sense::Click);
            let mut p = ui.painter();
            if enabled && (res.hovered || res.held) {
                let alpha = if res.held { 0.14 } else { 0.07 };
                p.fill(half.shrink(3.0), Corner::Capsule, Color::black(alpha));
            }
            p.icon(half.center(), 16.0, icon, if enabled { text } else { text.alpha(0.3) });
            if enabled && res.clicked() {
                if i == 0 {
                    back = true;
                } else {
                    forward = true;
                }
            }
        }
    });
    (back, forward)
}

pub fn toolbar_title(ctx: &mut Context, id: &'static str, pos: Vec2, text: &str) {
    region(ctx, id, rect(pos.x, pos.y + 9.0, 260.0, 26.0), |ui| {
        ui.strong(text);
    });
}

pub fn search_capsule(ctx: &mut Context, id: &'static str, area: Rect, text: &mut String, hint: &str) -> bool {
    let mut focused = false;
    let old = ctx.theme.control_height;
    ctx.theme.control_height = area.height();
    region(ctx, id, area, |ui| {
        ui.in_rect(Id::new((id, "field")), area, |ui| {
            focused = ui.add(TextEdit::new(text).hint(hint).search().width(area.width())).focused;
        });
    });
    ctx.theme.control_height = old;
    focused
}

pub fn segmented_capsule(ctx: &mut Context, id: &'static str, area: Rect, selected: &mut usize, labels: &[&str]) {
    let n = labels.len().max(1);
    chrome::toolbar_group(ctx, id, area, |ui| {
        let dark = ui.ctx.theme.dark;
        let text = ui.surface.text_color();
        let w = area.width() / n as f32;
        for (i, label) in labels.iter().enumerate() {
            let seg = rect(area.min.x + w * i as f32, area.min.y, w, area.height());
            let res = ui.interact(Id::new((id, i)), seg, Sense::Click);
            let on = *selected == i;
            let layout = ui.layout_text(label, &TextStyle::new(ui.ctx.theme.body_size).weight(if on { Weight::Semibold } else { Weight::Medium }));
            let mut p = ui.painter();
            if on {
                p.fill(seg.shrink(3.0), Corner::Capsule, if dark { Color::white(0.2) } else { Color::white(0.95) });
            } else if res.hovered {
                p.fill(seg.shrink(3.0), Corner::Capsule, Color::black(0.05));
            }
            p.text_centered(seg, &layout, if on { text } else { text.alpha(0.55) }, 1.0);
            if res.clicked() {
                *selected = i;
            }
        }
    });
}

pub fn menu_capsule(ctx: &mut Context, id: &'static str, area: Rect, icon: Icon, items: impl FnOnce(&mut Ui) -> bool) {
    let popup_id = Id::new((id, "popup"));
    let mut clicked = false;
    chrome::toolbar_group(ctx, id, area, |ui| {
        let text = ui.surface.text_color();
        let res = ui.interact(Id::new((id, "button")), area, Sense::Click);
        let mut p = ui.painter();
        if res.hovered || res.held {
            p.fill(area.shrink(3.0), Corner::Capsule, Color::black(if res.held { 0.14 } else { 0.07 }));
        }
        p.icon(area.center(), 17.0, icon, text);
        clicked = res.clicked();
    });
    if clicked {
        let open = ctx.popup_open(popup_id);
        ctx.set_popup(popup_id, !open);
    }
    if ctx.popup_open(popup_id) {
        let mut close = false;
        rust_glass::widgets::popup::popup(ctx, popup_id, area, 240.0, |ui| {
            close = items(ui);
        });
        if close {
            ctx.set_popup(popup_id, false);
        }
    }
}

pub enum TabEvent {
    Switch(usize),
    Close(usize),
}

pub fn tab_bar(ctx: &mut Context, id: &'static str, area: Rect, titles: &[String], active: usize, pal: &Palette, dark: bool) -> Option<TabEvent> {
    let n = titles.len();
    if n == 0 {
        return None;
    }
    let tw = (area.width() / n as f32).min(220.0);
    let mut event = None;
    region(ctx, id, area, |ui| {
        for i in 0..n {
            let r = rect(area.min.x + tw * i as f32, area.min.y, tw - 4.0, area.height());
            let res = ui.interact(Id::new((id, "tab", i)), r, Sense::Click);
            let layout = ui.layout_text(&titles[i], &TextStyle::new(12.0).weight(Weight::Medium));
            let closer = rect(r.max.x - 22.0, r.min.y + 4.0, 18.0, 18.0);
            let cres = ui.interact(Id::new((id, "close", i)), closer, Sense::Click);
            let mut p = ui.painter();
            if i == active {
                p.fill(r, Corner::Radius(10.0), if dark { Color::white(0.14) } else { Color::black(0.08) });
            } else if res.hovered {
                p.fill(r, Corner::Radius(10.0), Color::black(0.04));
            }
            p.text_centered(r, &layout, pal.text(), 1.0);
            if res.hovered || i == active {
                p.icon(closer.center(), 9.0, Icon::Close, pal.text_secondary);
            }
            if cres.clicked() {
                event = Some(TabEvent::Close(i));
            } else if res.clicked() {
                event = Some(TabEvent::Switch(i));
            }
        }
    });
    event
}

pub struct HeaderColumn<'a> {
    pub label: &'a str,
    pub x: f32,
}

pub fn sortable_header(ctx: &mut Context, id: &'static str, bar: Rect, columns: &[HeaderColumn], sort_col: usize, ascending: bool, pal: &Palette) -> Option<usize> {
    let mut clicked = None;
    region(ctx, id, bar, |ui| {
        ui.painter().fill(bar, 0.0, pal.window);
        ui.painter().line(vec2(bar.min.x, bar.max.y), vec2(bar.max.x, bar.max.y), 1.0, Color::black(0.1));
        for (i, col) in columns.iter().enumerate() {
            let layout = ui.layout_text(col.label, &TextStyle::new(12.0).weight(Weight::Semibold));
            let width = if i == 0 { 200.0 } else { layout.size.x + 24.0 };
            let r = rect(col.x - 4.0, bar.min.y, width, bar.height());
            let res = ui.interact(Id::new((id, "col", i)), r, Sense::Click);
            let mut p = ui.painter();
            p.text(vec2(col.x, bar.center().y - layout.size.y * 0.5), &layout, pal.text_secondary);
            if sort_col == i {
                let icon = if ascending { Icon::ChevronUp } else { Icon::ChevronDown };
                p.icon(vec2(col.x + layout.size.x + 10.0, bar.center().y), 10.0, icon, pal.text_secondary);
            }
            if res.clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

pub struct TextPrompt {
    pub value: String,
    pub error: bool,
    fresh: bool,
    select: bool,
}

impl TextPrompt {
    pub fn new(value: String) -> Self {
        Self { value, error: false, fresh: true, select: false }
    }
}

#[derive(PartialEq, Eq)]
pub enum PromptResult {
    Open,
    Commit,
    Cancel,
}

pub struct PromptLabels<'a> {
    pub title: &'a str,
    pub hint: &'a str,
    pub error: &'a str,
    pub ok: &'a str,
    pub cancel: &'a str,
}

pub fn text_prompt(ctx: &mut Context, id: &'static str, state: &mut TextPrompt, labels: &PromptLabels) -> PromptResult {
    let mut open = true;
    let mut commit = false;
    let mut cancel = false;
    modal(ctx, Id::new(id), &mut open, 380.0, |ui| {
        ui.heading(labels.title);
        ui.space(6.0);
        if state.select {
            let all = rust_glass::input::Modifiers { command: true, ..Default::default() };
            ui.ctx.input.keys.push((rust_glass::input::Key::Char('a'), all));
            state.select = false;
        }
        let r = ui.text_edit(&mut state.value, labels.hint);
        if state.fresh {
            ui.ctx.set_focus(Some(r.id));
            state.fresh = false;
            state.select = true;
        }
        if state.error {
            ui.secondary(labels.error);
        }
        ui.space(6.0);
        ui.horizontal_right(|ui| {
            if ui.button(labels.cancel).clicked() {
                cancel = true;
            }
            if ui.prominent_button(labels.ok).clicked() {
                commit = true;
            }
        });
        if ui.ctx.input.take_key(rust_glass::input::Key::Enter) {
            commit = true;
        }
    });
    if commit {
        PromptResult::Commit
    } else if cancel || !open {
        PromptResult::Cancel
    } else {
        PromptResult::Open
    }
}

pub fn empty_state(ctx: &mut Context, id: &'static str, area: Rect, text: &str) {
    region(ctx, id, area, |ui| {
        ui.in_rect(Id::new((id, "text")), rect(area.min.x, area.center().y - 20.0, area.width(), 40.0), |ui| {
            ui.align = Align::Center;
            ui.secondary(text);
        });
    });
}

pub fn path_bar(ctx: &mut Context, id: &'static str, area: Rect, segments: &[String], pal: &Palette) -> Option<usize> {
    let mut clicked = None;
    region(ctx, id, area, |ui| {
        ui.painter().fill(area, 0.0, pal.window);
        let mut x = area.min.x + 14.0;
        let last = segments.len().saturating_sub(1);
        for (i, seg) in segments.iter().enumerate() {
            let weight = if i == last { Weight::Semibold } else { Weight::Regular };
            let layout = ui.layout_text(seg, &TextStyle::new(12.0).weight(weight));
            let r = rect(x - 4.0, area.min.y, layout.size.x + 8.0, area.height());
            let res = ui.interact(Id::new((id, i)), r, Sense::Click);
            let mut p = ui.painter();
            if res.hovered {
                p.fill(r.shrink2(vec2(0.0, 4.0)), Corner::Radius(6.0), Color::black(0.06));
            }
            let color = if i == last { pal.text() } else { pal.text_secondary };
            p.text(vec2(x, area.center().y - layout.size.y * 0.5), &layout, color);
            x += layout.size.x + 6.0;
            if i != last {
                p.icon(vec2(x + 4.0, area.center().y), 9.0, Icon::ChevronRight, pal.text_secondary);
                x += 14.0;
            }
            if res.clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

pub fn status_bar(ctx: &mut Context, id: &'static str, area: Rect, text: &str, pal: &Palette) {
    region(ctx, id, area, |ui| {
        ui.painter().fill(area, 0.0, pal.window);
        let layout = ui.layout_text(text, &TextStyle::new(12.0));
        ui.painter().text_centered(area, &layout, pal.text_secondary, 1.0);
    });
}

pub fn info_dialog(ctx: &mut Context, id: &'static str, open: &mut bool, title: &str, rows: &[(String, String)]) {
    modal(ctx, Id::new(id), open, 440.0, |ui| {
        ui.heading(title);
        ui.space(8.0);
        for (k, v) in rows {
            let key_l = ui.layout_text(k, &TextStyle::new(13.0));
            let val_l = ui.layout_text(&truncate(v, 44), &TextStyle::new(13.0));
            let row = ui.allocate(vec2(ui.available_width(), 26.0));
            let mut p = ui.painter();
            let sec = Color::black(0.5);
            p.text(vec2(row.min.x, row.center().y - key_l.size.y * 0.5), &key_l, sec);
            p.text(vec2(row.min.x + 150.0, row.center().y - val_l.size.y * 0.5), &val_l, Color::black(0.88));
        }
    });
}

pub enum SidebarItem<'a> {
    Header(&'a str),
    Row { icon: Icon, label: &'a str, ejectable: bool },
}

#[derive(Default)]
pub struct SidebarOut {
    pub clicked: Option<usize>,
    pub eject: Option<usize>,
    pub hovered: Option<usize>,
}

pub fn sidebar_list(ui: &mut Ui, selected: Option<usize>, items: &[SidebarItem], hint_color: Color) -> SidebarOut {
    let mut out = SidebarOut::default();
    let w = ui.available_width();
    let old = ui.spacing;
    ui.spacing = 2.0;
    for (i, item) in items.iter().enumerate() {
        match item {
            SidebarItem::Header(text) => {
                ui.space(8.0);
                let layout = ui.layout_text(text, &TextStyle::new(12.0).weight(Weight::Semibold));
                let r = ui.allocate(vec2(w, 22.0));
                ui.painter().text(vec2(r.min.x + 10.0, r.center().y - layout.size.y * 0.5), &layout, hint_color);
            }
            SidebarItem::Row { icon, label, ejectable } => {
                let r = ui.allocate_response(vec2(w, 36.0), Sense::Press);
                let eject_rect = rect(r.rect.max.x - 32.0, r.rect.min.y + 6.0, 24.0, 24.0);
                let eject = if *ejectable { Some(ui.interact(Id::new(("eject", i)), eject_rect, Sense::Click)) } else { None };
                let on = selected == Some(i);
                let layout = ui.layout_text(label, &TextStyle::new(ui.ctx.theme.body_size).weight(if on { Weight::Semibold } else { Weight::Medium }));
                let accent = ui.ctx.theme.accent;
                let text_color = ui.surface.text_color();
                let strong = ui.surface.strong_fill_color();
                let soft = ui.surface.fill_color();
                let pointer_in = ui.ctx.input.pointer.map(|p| r.rect.contains(p)).unwrap_or(false);
                let mut p = ui.painter();
                if on {
                    p.fill(r.rect, Corner::Capsule, strong);
                } else if r.hovered {
                    p.fill(r.rect, Corner::Capsule, soft);
                }
                p.icon(vec2(r.rect.min.x + 22.0, r.rect.center().y), 17.0, *icon, if on { accent } else { text_color });
                p.text(vec2(r.rect.min.x + 42.0, r.rect.center().y - layout.size.y * 0.5), &layout, text_color);
                if let Some(e) = &eject {
                    let c = eject_rect.center();
                    p.icon(vec2(c.x, c.y - 2.0), 11.0, Icon::ChevronUp, hint_color);
                    p.line(vec2(c.x - 5.0, c.y + 5.0), vec2(c.x + 5.0, c.y + 5.0), 1.6, hint_color);
                    if e.clicked() {
                        out.eject = Some(i);
                    }
                }
                if pointer_in {
                    out.hovered = Some(i);
                }
                if r.clicked && out.eject.is_none() {
                    out.clicked = Some(i);
                }
            }
        }
    }
    ui.spacing = old;
    out
}
