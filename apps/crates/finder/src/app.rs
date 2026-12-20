use crate::fs::{self, Entry, Kind, Place};
use lickintosh_ui::chrome::{self, INSET, TOOLBAR_HEIGHT};
use lickintosh_ui::components::{self, HeaderColumn, PromptLabels, PromptResult, SidebarIcon, SidebarItem, TabEvent, TextPrompt};
use lickintosh_ui::files::{draw_glyph, draw_texture, draw_thumb};
use lickintosh_ui::icons::{IconTheme, mime_icon_names};
use lickintosh_ui::thumbs::Tex;
use lickintosh_ui::format::truncate;
use lickintosh_ui::thumbs::Thumbs;
use lickintosh_ui::theme::{self, Palette};
use lickintosh_ui::{I18n, ThemeWatcher, palette};
use rust_glass::input::Key;
use rust_glass::prelude::*;
use rust_glass::widgets::scroll::{scroll_offset, set_scroll_offset};
use rust_glass::winit;
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;

const CELL: Vec2 = Vec2 { x: 104.0, y: 112.0 };
const ROW_HEIGHT: f32 = 30.0;
const HEADER_HEIGHT: f32 = 24.0;

#[derive(Clone, Copy, PartialEq)]
enum Cmd {
    NewTab,
    Compress,
    Extract,
    OpenWith(usize),
    Duplicate,
    Alias,
    Info,
    GoTo,
    CloseTab,
    Open,
    Rename,
    Copy,
    Cut,
    Paste,
    Trash,
    CopyPath,
    NewFolder,
    Restore,
    EmptyTrash,
    QuickLook,
}

enum Event {
    ContextOpen(usize),
    Press(usize),
    Drag(usize, f32),
    DropHover(usize),
    Open(usize),
    Click { idx: usize, additive: bool, range: bool },
    ContextSelect(usize),
    Cmd(Cmd),
    Clear,
}

#[derive(Clone)]
struct Column {
    entries: Vec<Entry>,
    sel: Option<usize>,
}

#[derive(Clone)]
struct TabState {
    cwd: PathBuf,
    history: Vec<PathBuf>,
    position: usize,
    entries: Vec<Entry>,
    selected: HashSet<PathBuf>,
    view: usize,
    search: String,
    place: usize,
    sort_col: usize,
    sort_asc: bool,
    anchor: Option<usize>,
    cursor: Option<usize>,
    error: Option<String>,
    columns: Vec<Column>,
    col_active: usize,
}

struct RenameState {
    path: PathBuf,
    prompt: TextPrompt,
}

fn item_menu(ui: &mut Ui, tr: &I18n, in_trash: bool, can_paste: bool, apps: &[(String, String)], archive: bool) -> Option<Cmd> {
    let mut out = None;
    if ui.add(MenuItem::new(tr.tr("Ouvrir")).icon(Icon::Folder)).clicked() {
        out = Some(Cmd::Open);
    }
    for (i, (name, _)) in apps.iter().enumerate() {
        let label = format!("{} {}", tr.tr("Ouvrir avec"), name);
        if ui.add(MenuItem::new(&label)).clicked() {
            out = Some(Cmd::OpenWith(i));
        }
    }
    if ui.add(MenuItem::new(tr.tr("Aperçu rapide")).icon(Icon::Eye).shortcut("Espace")).clicked() {
        out = Some(Cmd::QuickLook);
    }
    ui.separator();
    if in_trash {
        if ui.add(MenuItem::new(tr.tr("Remettre")).icon(Icon::Backward)).clicked() {
            out = Some(Cmd::Restore);
        }
    } else {
        if ui.add(MenuItem::new(tr.tr("Renommer")).icon(Icon::Pencil)).clicked() {
            out = Some(Cmd::Rename);
        }
        if ui.add(MenuItem::new(tr.tr("Copier")).icon(Icon::Copy).shortcut("Ctrl C")).clicked() {
            out = Some(Cmd::Copy);
        }
        if ui.add(MenuItem::new(tr.tr("Couper")).shortcut("Ctrl X")).clicked() {
            out = Some(Cmd::Cut);
        }
        if can_paste && ui.add(MenuItem::new(tr.tr("Coller")).shortcut("Ctrl V")).clicked() {
            out = Some(Cmd::Paste);
        }
        if ui.add(MenuItem::new(tr.tr("Dupliquer")).shortcut("Ctrl D")).clicked() {
            out = Some(Cmd::Duplicate);
        }
        if ui.add(MenuItem::new(tr.tr("Créer un alias")).shortcut("Ctrl L")).clicked() {
            out = Some(Cmd::Alias);
        }
        if ui.add(MenuItem::new(tr.tr("Compresser"))).clicked() {
            out = Some(Cmd::Compress);
        }
        if archive && ui.add(MenuItem::new(tr.tr("Extraire"))).clicked() {
            out = Some(Cmd::Extract);
        }
    }
    ui.separator();
    if ui.add(MenuItem::new(tr.tr("Lire les informations")).icon(Icon::Info).shortcut("Ctrl I")).clicked() {
        out = Some(Cmd::Info);
    }
    if ui.add(MenuItem::new(tr.tr("Copier le chemin")).icon(Icon::Link)).clicked() {
        out = Some(Cmd::CopyPath);
    }
    if !in_trash && ui.add(MenuItem::new(tr.tr("Mettre à la corbeille")).icon(Icon::Trash).destructive()).clicked() {
        out = Some(Cmd::Trash);
    }
    out
}

fn background_menu(ui: &mut Ui, tr: &I18n, in_trash: bool, can_paste: bool) -> Option<Cmd> {
    let mut out = None;
    if in_trash {
        if ui.add(MenuItem::new(tr.tr("Vider la corbeille")).icon(Icon::Trash).destructive()).clicked() {
            out = Some(Cmd::EmptyTrash);
        }
        return out;
    }
    if ui.add(MenuItem::new(tr.tr("Nouveau dossier")).icon(Icon::Plus)).clicked() {
        out = Some(Cmd::NewFolder);
    }
    if can_paste && ui.add(MenuItem::new(tr.tr("Coller")).shortcut("Ctrl V")).clicked() {
        out = Some(Cmd::Paste);
    }
    out
}


pub struct Finder {
    icons: Option<IconTheme>,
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
    sort_col: usize,
    sort_asc: bool,
    anchor: Option<usize>,
    cursor: Option<usize>,
    reveal: Option<usize>,
    cols: usize,
    clipboard: Option<(Vec<PathBuf>, bool)>,
    rename: Option<RenameState>,
    search_focused: bool,
    thumbs: Option<Thumbs>,
    quick: bool,
    quick_path: Option<PathBuf>,
    quick_text: Option<String>,
    confirm_empty: bool,
    tabs: Vec<TabState>,
    active: usize,
    columns: Vec<Column>,
    col_active: usize,
    last_view: usize,
    drag: Option<Vec<PathBuf>>,
    press: Option<(usize, f32)>,
    drop_hover: Option<usize>,
    show_path_bar: bool,
    show_status_bar: bool,
    free: Option<u64>,
    sidebar_hover: Option<usize>,
    open_with: (PathBuf, Vec<(String, String)>),
    info: Option<Vec<(String, String)>>,
    goto: Option<TextPrompt>,
}



fn entry_icon(icons: Option<&mut IconTheme>, ctx: &mut Context, e: &Entry, places: &[Place], size: f32) -> Option<Tex> {
    let theme = icons?;
    let names = if e.is_dir { fs::folder_icon_names(&e.path, places) } else { mime_icon_names(&e.name, false) };
    theme.get(ctx, &names, size)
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
        let places = fs::all_places();
        let cwd = places[0].path.clone();
        let mut f = Self {
            icons: None,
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
            sort_col: 0,
            sort_asc: true,
            anchor: None,
            cursor: None,
            reveal: None,
            cols: 1,
            clipboard: None,
            rename: None,
            search_focused: false,
            thumbs: None,
            quick: false,
            quick_path: None,
            quick_text: None,
            confirm_empty: false,
            tabs: Vec::new(),
            active: 0,
            columns: Vec::new(),
            col_active: 0,
            last_view: 0,
            drag: None,
            press: None,
            drop_hover: None,
            show_path_bar: true,
            show_status_bar: true,
            free: None,
            sidebar_hover: None,
            open_with: (PathBuf::new(), Vec::new()),
            info: None,
            goto: None,
        };
        f.reload();
        f.tabs = vec![f.capture_tab()];
        f
    }

    fn capture_tab(&self) -> TabState {
        TabState {
            cwd: self.cwd.clone(),
            history: self.history.clone(),
            position: self.position,
            entries: self.entries.clone(),
            selected: self.selected.clone(),
            view: self.view,
            search: self.search.clone(),
            place: self.place,
            sort_col: self.sort_col,
            sort_asc: self.sort_asc,
            anchor: self.anchor,
            cursor: self.cursor,
            error: self.error.clone(),
            columns: self.columns.clone(),
            col_active: self.col_active,
        }
    }

    fn restore_tab(&mut self, t: TabState) {
        self.cwd = t.cwd;
        self.history = t.history;
        self.position = t.position;
        self.entries = t.entries;
        self.selected = t.selected;
        self.view = t.view;
        self.search = t.search;
        self.place = t.place;
        self.sort_col = t.sort_col;
        self.sort_asc = t.sort_asc;
        self.anchor = t.anchor;
        self.cursor = t.cursor;
        self.error = t.error;
        self.columns = t.columns;
        self.col_active = t.col_active;
        self.last_view = self.view;
    }

    fn new_tab(&mut self) {
        let cur = self.capture_tab();
        self.tabs[self.active] = cur.clone();
        self.tabs.insert(self.active + 1, cur);
        self.active += 1;
    }

    fn switch_tab(&mut self, to: usize) {
        if to == self.active || to >= self.tabs.len() {
            return;
        }
        let cur = self.capture_tab();
        self.tabs[self.active] = cur;
        self.active = to;
        let t = self.tabs[to].clone();
        self.restore_tab(t);
    }

    fn close_tab(&mut self, i: usize) {
        if self.tabs.len() < 2 || i >= self.tabs.len() {
            return;
        }
        let cur = self.capture_tab();
        self.tabs[self.active] = cur;
        self.tabs.remove(i);
        if i < self.active {
            self.active -= 1;
        } else if i == self.active {
            self.active = self.active.min(self.tabs.len() - 1);
        }
        let t = self.tabs[self.active].clone();
        self.restore_tab(t);
    }

    fn bars_height(&self) -> f32 {
        (if self.show_path_bar && self.cwd != std::path::Path::new(fs::RECENT) { 26.0 } else { 0.0 }) + (if self.show_status_bar { 24.0 } else { 0.0 })
    }

    fn bottom_bars(&mut self, ctx: &mut Context, f: chrome::Frame, pal: &Palette) {
        let tr = self.i18n.clone();
        let x = f.content.min.x;
        let w = f.content.width();
        let mut y = f.screen.max.y;
        if self.show_status_bar {
            y -= 24.0;
            let n = self.entries.len();
            let items = if n == 1 { tr.tr("élément").to_string() } else { tr.tr("éléments").to_string() };
            let mut text = if self.selected.is_empty() {
                format!("{n} {items}")
            } else {
                format!("{} {} {n} {items}", self.selected.len(), tr.tr("sélectionné sur"))
            };
            if let Some(free) = self.free {
                text.push_str(&format!(", {} {}", fs::format_size(free, tr.tr("o")), tr.tr("disponibles")));
            }
            components::status_bar(ctx, "status-bar", rect(x, y, w, 24.0), &text, pal);
        }
        if self.show_path_bar && self.cwd != std::path::Path::new(fs::RECENT) {
            y -= 26.0;
            let mut paths: Vec<PathBuf> = Vec::new();
            let mut segments: Vec<String> = Vec::new();
            let mut acc = PathBuf::new();
            for comp in self.cwd.components() {
                acc.push(comp);
                let name = match comp {
                    std::path::Component::RootDir => "/".to_string(),
                    other => other.as_os_str().to_string_lossy().to_string(),
                };
                paths.push(acc.clone());
                segments.push(name);
            }
            if let Some(i) = components::path_bar(ctx, "path-bar", rect(x, y, w, 26.0), &segments, pal) {
                self.navigate(paths[i].clone());
            }
        }
    }

    fn goto_dialog(&mut self, ctx: &mut Context) {
        let Some(mut st) = self.goto.take() else { return };
        let tr = self.i18n.clone();
        let labels = PromptLabels {
            title: tr.tr("Aller au dossier"),
            hint: tr.tr("Chemin"),
            error: tr.tr("Ce dossier est introuvable"),
            ok: tr.tr("Aller"),
            cancel: tr.tr("Annuler"),
        };
        match components::text_prompt(ctx, "goto", &mut st, &labels) {
            PromptResult::Cancel => {}
            PromptResult::Open => self.goto = Some(st),
            PromptResult::Commit => {
                let raw = st.value.trim().to_string();
                let home = std::env::var("HOME").unwrap_or_default();
                let expanded = if let Some(rest) = raw.strip_prefix('~') { format!("{home}{rest}") } else { raw };
                let p = PathBuf::from(expanded);
                if p.is_dir() {
                    self.navigate(p);
                } else {
                    st.error = true;
                    self.goto = Some(st);
                }
            }
        }
    }

    fn info_dialog(&mut self, ctx: &mut Context) {
        let Some(rows) = self.info.take() else { return };
        let tr = self.i18n.clone();
        let mut open = true;
        components::info_dialog(ctx, "info", &mut open, tr.tr("Informations"), &rows);
        if open {
            self.info = Some(rows);
        }
    }

    fn tab_title(&self, i: usize) -> String {
        let path = if i == self.active { &self.cwd } else { &self.tabs[i].cwd };
        path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "/".into())
    }

    fn tab_height(&self) -> f32 {
        if self.tabs.len() > 1 { 30.0 } else { 0.0 }
    }

    fn rebuild_columns(&mut self) {
        if self.view != 2 {
            return;
        }
        self.columns = vec![Column { entries: self.entries.clone(), sel: None }];
        self.col_active = 0;
    }

    fn col_select(&mut self, col: usize, idx: usize) {
        if col >= self.columns.len() || idx >= self.columns[col].entries.len() {
            return;
        }
        self.columns.truncate(col + 1);
        self.columns[col].sel = Some(idx);
        self.col_active = col;
        let e = self.columns[col].entries[idx].clone();
        self.selected.clear();
        self.selected.insert(e.path.clone());
        if e.is_dir
            && let Ok(entries) = fs::read_dir(&e.path, self.show_hidden)
        {
            self.columns.push(Column { entries, sel: None });
        }
    }

    fn col_entry(&self) -> Option<Entry> {
        self.columns.iter().rev().find_map(|c| c.sel.and_then(|i| c.entries.get(i).cloned()))
    }

    fn current_entry(&self) -> Option<Entry> {
        if self.view == 2 { self.col_entry() } else { self.first_selected().map(|i| self.entries[i].clone()) }
    }

    fn col_move(&mut self, delta: isize) {
        let Some(col) = self.columns.get(self.col_active) else { return };
        let n = col.entries.len() as isize;
        if n == 0 {
            return;
        }
        let next = match col.sel {
            Some(i) => (i as isize + delta).clamp(0, n - 1) as usize,
            None => 0,
        };
        self.col_select(self.col_active, next);
    }

    fn col_right(&mut self) {
        if self.col_active + 1 < self.columns.len() && !self.columns[self.col_active + 1].entries.is_empty() {
            let c = self.col_active + 1;
            self.col_select(c, 0);
        }
    }

    fn col_left(&mut self) {
        if self.col_active > 0 {
            self.columns.truncate(self.col_active);
            self.col_active -= 1;
        }
    }

    fn reload(&mut self) {
        match fs::read_dir(&self.cwd, self.show_hidden) {
            Ok(mut e) => {
                fs::sort_entries(&mut e, self.sort_col, self.sort_asc);
                self.entries = e;
                self.error = None;
            }
            Err(e) => {
                self.entries.clear();
                self.error = Some(e);
            }
        }
        self.selected.clear();
        self.anchor = None;
        self.cursor = None;
        self.rebuild_columns();
        self.free = fs::free_space(&self.cwd);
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
        self.sync_place();
    }

    fn sync_place(&mut self) {
        if let Some(i) = self.places.iter().position(|p| p.path == self.cwd) {
            self.place = i;
        }
    }

    fn refresh_places(&mut self) {
        let current = self.places.get(self.place).map(|p| p.path.clone());
        let fresh = fs::all_places();
        if fresh.len() == self.places.len() && fresh.iter().zip(self.places.iter()).all(|(a, b)| a.path == b.path) {
            return;
        }
        self.places = fresh;
        self.place = current.and_then(|c| self.places.iter().position(|p| p.path == c)).unwrap_or(0);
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
        self.sync_place();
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

    fn select_only(&mut self, idx: usize) {
        self.selected.clear();
        self.selected.insert(self.entries[idx].path.clone());
        self.anchor = Some(idx);
        self.cursor = Some(idx);
    }

    fn select_range(&mut self, idx: usize) {
        let vis = self.visible();
        let from = self.anchor.and_then(|a| vis.iter().position(|&i| i == a)).unwrap_or(0);
        let to = vis.iter().position(|&i| i == idx).unwrap_or(0);
        let (lo, hi) = (from.min(to), from.max(to));
        self.selected.clear();
        for &i in &vis[lo..=hi] {
            self.selected.insert(self.entries[i].path.clone());
        }
        self.cursor = Some(idx);
    }

    fn move_cursor(&mut self, delta: isize, extend: bool) {
        let vis = self.visible();
        if vis.is_empty() {
            return;
        }
        let pos = self.cursor.and_then(|c| vis.iter().position(|&i| i == c));
        let next = match pos {
            Some(p) => (p as isize + delta).clamp(0, vis.len() as isize - 1) as usize,
            None if delta >= 0 => 0,
            None => vis.len() - 1,
        };
        let idx = vis[next];
        if extend {
            self.select_range(idx);
        } else {
            self.select_only(idx);
        }
        self.reveal = Some(next);
    }

    fn first_selected(&self) -> Option<usize> {
        let vis = self.visible();
        vis.into_iter().find(|&i| self.selected.contains(&self.entries[i].path))
    }

    fn start_rename(&mut self, path: PathBuf) {
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        self.rename = Some(RenameState { path, prompt: TextPrompt::new(name) });
    }

    fn select_paths(&mut self, paths: Vec<PathBuf>) {
        self.selected.clear();
        for p in paths {
            if let Some(i) = self.entries.iter().position(|e| e.path == p) {
                self.anchor = Some(i);
                self.cursor = Some(i);
                self.selected.insert(p);
            }
        }
    }

    fn apply(&mut self, ctx: &mut Context, cmd: Cmd) {
        let tr = self.i18n.clone();
        let suffix = tr.tr("copie").to_string();
        match cmd {
            Cmd::NewTab => self.new_tab(),
            Cmd::Compress => {
                let paths: Vec<PathBuf> = self.selected.iter().cloned().collect();
                if let Some(d) = fs::compress(&paths, &self.cwd, tr.tr("Archive")) {
                    self.reload();
                    self.select_paths(vec![d]);
                }
            }
            Cmd::Extract => {
                if let Some(e) = self.current_entry() {
                    fs::extract(&e.path, &self.cwd);
                    self.reload();
                }
            }
            Cmd::OpenWith(i) => {
                if let (Some(e), Some((_, id))) = (self.current_entry(), self.open_with.1.get(i)) {
                    fs::launch_with(id, &e.path);
                }
            }
            Cmd::CloseTab => self.close_tab(self.active),
            Cmd::Open if self.view == 2 => {
                if let Some(e) = self.col_entry() {
                    if e.is_dir {
                        self.navigate(e.path);
                    } else {
                        fs::open(&e.path);
                    }
                }
            }
            Cmd::Open => {
                for i in self.visible() {
                    if self.selected.contains(&self.entries[i].path) {
                        self.open_entry(i);
                        break;
                    }
                }
            }
            Cmd::Rename => {
                if let Some(e) = self.current_entry() {
                    self.start_rename(e.path);
                }
            }
            Cmd::Copy | Cmd::Cut => {
                if !self.selected.is_empty() {
                    self.clipboard = Some((self.selected.iter().cloned().collect(), cmd == Cmd::Cut));
                }
            }
            Cmd::Paste => {
                if let Some((paths, cut)) = self.clipboard.clone() {
                    let mut made = Vec::new();
                    for p in &paths {
                        let r = if cut { fs::move_into(p, &self.cwd, &suffix) } else { fs::copy_into(p, &self.cwd, &suffix) };
                        if let Ok(d) = r {
                            made.push(d);
                        }
                    }
                    if cut {
                        self.clipboard = None;
                    }
                    self.reload();
                    self.select_paths(made);
                }
            }
            Cmd::Trash => self.trash_selected(),
            Cmd::CopyPath => {
                let text: Vec<String> = self.selected.iter().map(|p| p.to_string_lossy().to_string()).collect();
                if !text.is_empty() {
                    ctx.copy_text(text.join("\n"));
                }
            }
            Cmd::QuickLook => {
                if self.current_entry().is_some() {
                    self.quick = !self.quick;
                    self.quick_path = None;
                }
            }
            Cmd::Restore => {
                if let Ok(items) = trash::os_limited::list() {
                    let wanted: Vec<_> = items
                        .into_iter()
                        .filter(|it| {
                            let id = PathBuf::from(&it.id);
                            self.selected.contains(&id)
                                || self.selected.iter().any(|p| p.file_name().map(|n| n.to_string_lossy() == it.name.to_string_lossy()).unwrap_or(false))
                        })
                        .collect();
                    let _ = trash::os_limited::restore_all(wanted);
                }
                self.reload();
            }
            Cmd::EmptyTrash => {
                self.confirm_empty = true;
            }
            Cmd::Duplicate => {
                let mut made = Vec::new();
                for p in self.selected.clone() {
                    if let Ok(d) = fs::copy_into(&p, &self.cwd, &suffix) {
                        made.push(d);
                    }
                }
                self.reload();
                self.select_paths(made);
            }
            Cmd::Alias => {
                let alias = tr.tr("alias").to_string();
                let mut made = Vec::new();
                for p in self.selected.clone() {
                    if let Ok(d) = fs::make_alias(&p, &self.cwd, &alias) {
                        made.push(d);
                    }
                }
                self.reload();
                self.select_paths(made);
            }
            Cmd::Info => {
                if let Some(e) = self.current_entry() {
                    let (size, items) = if e.is_dir { fs::dir_size(&e.path, 50000) } else { (e.size, 0) };
                    let mut rows = vec![
                        (tr.tr("Nom").to_string(), e.name.clone()),
                        (tr.tr("Type").to_string(), tr.tr(fs::kind_label(e.kind)).to_string()),
                        (tr.tr("Taille").to_string(), fs::format_size(size, tr.tr("o"))),
                    ];
                    if e.is_dir {
                        rows.push((tr.tr("Contenu").to_string(), format!("{items}")));
                    }
                    rows.push((tr.tr("Emplacement").to_string(), e.path.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default()));
                    rows.push((tr.tr("Date de modification").to_string(), fs::format_date(e.modified)));
                    if let Ok(m) = std::fs::metadata(&e.path) {
                        use std::os::unix::fs::PermissionsExt;
                        rows.push((tr.tr("Permissions").to_string(), format!("{:o}", m.permissions().mode() & 0o7777)));
                    }
                    self.info = Some(rows);
                }
            }
            Cmd::GoTo => {
                self.goto = Some(TextPrompt::new(self.cwd.to_string_lossy().to_string()));
            }
            Cmd::NewFolder => {
                if let Ok(p) = fs::create_folder(&self.cwd, tr.tr("Dossier sans titre")) {
                    self.reload();
                    self.select_paths(vec![p.clone()]);
                    self.start_rename(p);
                }
            }
        }
    }

    fn shortcuts(&mut self, ctx: &mut Context) {
        if self.rename.is_some() || self.search_focused {
            return;
        }
        let mods = ctx.input.modifiers;
        if mods.command {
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
                self.apply(ctx, Cmd::Trash);
            }
            if mods.shift && ctx.input.take_key(Key::Char('.')) {
                self.show_hidden = !self.show_hidden;
                self.reload();
            }
            if ctx.input.take_key(Key::Char('t')) {
                self.apply(ctx, Cmd::NewTab);
            }
            if ctx.input.take_key(Key::Char('w')) {
                self.apply(ctx, Cmd::CloseTab);
            }
            if ctx.input.take_key(Key::Tab) {
                let n = self.tabs.len();
                let to = if mods.shift { (self.active + n - 1) % n } else { (self.active + 1) % n };
                self.switch_tab(to);
            }
            if mods.shift && ctx.input.take_key(Key::Char('g')) {
                self.apply(ctx, Cmd::GoTo);
            }
            if ctx.input.take_key(Key::Char('d')) {
                self.apply(ctx, Cmd::Duplicate);
            }
            if ctx.input.take_key(Key::Char('l')) {
                self.apply(ctx, Cmd::Alias);
            }
            if ctx.input.take_key(Key::Char('i')) {
                self.apply(ctx, Cmd::Info);
            }
            if mods.shift && ctx.input.take_key(Key::Char('n')) {
                self.apply(ctx, Cmd::NewFolder);
            }
            if ctx.input.take_key(Key::Char('a')) {
                for i in self.visible() {
                    self.selected.insert(self.entries[i].path.clone());
                }
            }
            if ctx.input.take_key(Key::Char('c')) {
                self.apply(ctx, Cmd::Copy);
            }
            if ctx.input.take_key(Key::Char('x')) {
                self.apply(ctx, Cmd::Cut);
            }
            if ctx.input.take_key(Key::Char('v')) {
                self.apply(ctx, Cmd::Paste);
            }
            return;
        }
        if self.view == 2 {
            if ctx.input.take_key(Key::Down) {
                self.col_move(1);
            }
            if ctx.input.take_key(Key::Up) {
                self.col_move(-1);
            }
            if ctx.input.take_key(Key::Right) {
                self.col_right();
            }
            if ctx.input.take_key(Key::Left) {
                self.col_left();
            }
            if ctx.input.take_key(Key::Enter) {
                self.apply(ctx, Cmd::Open);
            }
            if ctx.input.take_key(Key::Space) {
                self.apply(ctx, Cmd::QuickLook);
            }
            return;
        }
        let extend = mods.shift;
        let cols = if self.view == 0 { self.cols as isize } else { 1 };
        if ctx.input.take_key(Key::Down) {
            self.move_cursor(cols, extend);
        }
        if ctx.input.take_key(Key::Up) {
            self.move_cursor(-cols, extend);
        }
        if self.view == 0 || self.view == 3 {
            if ctx.input.take_key(Key::Right) {
                self.move_cursor(1, extend);
            }
            if ctx.input.take_key(Key::Left) {
                self.move_cursor(-1, extend);
            }
        }
        if ctx.input.take_key(Key::Enter) {
            self.apply(ctx, Cmd::Open);
        }
        if ctx.input.take_key(Key::Space) {
            self.apply(ctx, Cmd::QuickLook);
        }
        if ctx.input.take_key(Key::Escape) {
            self.selected.clear();
        }
        if ctx.input.take_key(Key::Delete) {
            self.apply(ctx, Cmd::Trash);
        }
    }

    fn page(&mut self, ctx: &mut Context, f: chrome::Frame, pal: &Palette) {
        let tr = self.i18n.clone();
        let visible = self.visible();
        let mut events: Vec<Event> = Vec::new();
        let view = self.view;
        let in_trash = self.cwd == fs::trash_files_dir();
        let can_paste = self.clipboard.is_some();
        let reveal = self.reveal.take();
        let hover_prev = self.drop_hover;
        let open_with = &self.open_with.1;
        self.drop_hover = None;
        let bars = self.bars_height();
        let bottom = 12.0;
        let tab_h = self.tab_height();
        let dragging = self.drag.clone();
        let entries = &self.entries;
        let selected = &self.selected;
        let mut thumbs = self.thumbs.as_mut();
        let mut icons = self.icons.as_mut();
        let places = &self.places;
        let message = if let Some(e) = &self.error {
            Some(e.clone())
        } else if entries.is_empty() {
            Some(tr.tr("Dossier vide").to_string())
        } else if visible.is_empty() {
            Some(tr.tr("Aucun résultat").to_string())
        } else {
            None
        };
        let gap = 4.0;
        let width = f.content.width() - 2.0 * INSET - 16.0;
        let cols = (((width + gap) / (CELL.x + gap)) as usize).max(1);
        let base_top = TOOLBAR_HEIGHT + 2.0 * INSET + tab_h;
        let top = if view == 0 { base_top } else { base_top + HEADER_HEIGHT };
        let mut page_rect = f.content.shrink2(vec2(INSET, 0.0));
        page_rect.max.y -= bars;
        region(ctx, "page", page_rect, |ui| {
            let bg = ui.interact(Id::new("page-bg"), page_rect, Sense::Click);
            if bg.clicked() {
                events.push(Event::Clear);
            }
            let bg_pid = bg.id.with("ctx");
            let mut bg_cmd = None;
            context_menu(ui.ctx, &bg, 220.0, |ui| {
                bg_cmd = background_menu(ui, &tr, in_trash, can_paste);
                if bg_cmd.is_some() {
                    ui.ctx.set_popup(bg_pid, false);
                }
            });
            if let Some(c) = bg_cmd {
                events.push(Event::Cmd(c));
            }
            if let Some(m) = &message {
                ui.in_rect(Id::new("empty"), rect(f.content.min.x, f.screen.center().y - 20.0, f.content.width(), 40.0), |ui| {
                    ui.align = Align::Center;
                    ui.secondary(m);
                });
                return;
            }
            let area_h = f.screen.height() - top - bottom;
            if let Some(pos) = reveal {
                let (row, rh) = if view == 0 { (pos / cols, CELL.y) } else { (pos, ROW_HEIGHT) };
                let id = if view == 0 { "files" } else { "list" };
                let off = scroll_offset(ui, id);
                let item_top = row as f32 * rh;
                let mut y = off.y;
                if item_top < y {
                    y = item_top;
                } else if item_top + rh > y + area_h {
                    y = item_top + rh - area_h;
                }
                if y != off.y {
                    set_scroll_offset(ui, id, vec2(off.x, y));
                }
            }
            let handle = |ui: &mut Ui, res: &Response, idx: usize, e: &Entry, events: &mut Vec<Event>| {
                let pid = res.id.with("ctx");
                if res.pressed {
                    events.push(Event::Press(idx));
                }
                if res.held {
                    let d = res.delta;
                    events.push(Event::Drag(idx, (d.x * d.x + d.y * d.y).sqrt()));
                }
                if let Some(paths) = &dragging
                    && e.is_dir
                    && !paths.contains(&e.path)
                    && ui.ctx.input.pointer.map(|p| res.rect.contains(p)).unwrap_or(false)
                {
                    events.push(Event::DropHover(idx));
                }
                if res.secondary_clicked {
                    events.push(Event::ContextOpen(idx));
                    if !selected.contains(&e.path) {
                        events.push(Event::ContextSelect(idx));
                    }
                }
                let mut cmd = None;
                context_menu(ui.ctx, res, 230.0, |ui| {
                    cmd = item_menu(ui, &tr, in_trash, can_paste, open_with, e.kind == Kind::Archive);
                    if cmd.is_some() {
                        ui.ctx.set_popup(pid, false);
                    }
                });
                if let Some(c) = cmd {
                    events.push(Event::Cmd(c));
                }
                if res.double_clicked {
                    events.push(Event::Open(idx));
                } else if res.clicked() {
                    let m = ui.ctx.input.modifiers;
                    events.push(Event::Click { idx, additive: m.command, range: m.shift });
                }
            };
            if view == 0 {
                let rows = visible.len().div_ceil(cols);
                ScrollArea::new().id("files").insets(top, bottom).show_rows(ui, CELL.y, rows, |ui, range| {
                    ui.spacing = 0.0;
                    for r in range {
                        ui.horizontal(|ui| {
                            for c in 0..cols {
                                let Some(&idx) = visible.get(r * cols + c) else { break };
                                let e = &entries[idx];
                                let name = truncate(&e.name, 24);
                                let layout = ui.layout_text(&name, &TextStyle::new(12.0).wrap(CELL.x - 12.0));
                                let res = ui.allocate_response(CELL, Sense::Drag);
                                let is_sel = selected.contains(&e.path);
                                let tex = if e.kind == Kind::Image { thumbs.as_mut().and_then(|t| t.get(&e.path)) } else { None };
                                let thumb_a = if tex.is_some() { ui.ctx.animate_bool(Id::new(("fth", &e.path)), true, Tuning::SNAP) } else { 0.0 };
                                let sel_a = ui.ctx.animate_bool(Id::new(("fsel", &e.path)), is_sel, Tuning::SNAP);
                                let hov_a = ui.ctx.animate_bool(Id::new(("fhov", &e.path)), res.hovered && !is_sel, Tuning::SNAP);
                                let glyph = if tex.is_none() { entry_icon(icons.as_deref_mut(), ui.ctx, e, places, 64.0) } else { None };
                                let mut p = ui.painter();
                                let body = res.rect.shrink(2.0);
                                let icon_center = vec2(res.rect.center().x, res.rect.min.y + 46.0);
                                let label = Rect { min: vec2(res.rect.min.x + 6.0, res.rect.min.y + 78.0), max: vec2(res.rect.max.x - 6.0, res.rect.max.y - 2.0) };
                                if Some(idx) == hover_prev {
                                    p.fill(body, Corner::Radius(12.0), pal.accent.alpha(0.3));
                                    p.stroke(body, Corner::Radius(12.0), 2.0, pal.accent);
                                }
                                if hov_a > 0.01 {
                                    p.fill(Rect::from_center_size(icon_center, vec2(76.0, 76.0)), Corner::Radius(12.0), Color::black(0.05 * hov_a));
                                }
                                if sel_a > 0.01 {
                                    p.fill(Rect::from_center_size(icon_center, vec2(76.0, 76.0)), Corner::Radius(12.0), components::fade(Color::black(0.12), sel_a));
                                    let pill = Rect::from_center_size(label.center(), layout.size + vec2(12.0, 4.0));
                                    p.fill(pill, Corner::Radius(8.0), components::fade(pal.accent, sel_a));
                                }
                                match (tex, glyph) {
                                    (Some(t), _) => draw_thumb(&mut p, icon_center, 64.0, t, thumb_a),
                                    (None, Some(g)) => draw_texture(&mut p, icon_center, 64.0, g),
                                    _ => draw_glyph(&mut p, icon_center, 56.0, e.kind, pal),
                                }
                                let label_color = pal.text().lerp(Color::white(1.0), sel_a);
                                p.text_centered(label, &layout, label_color, 1.0);
                                handle(ui, &res, idx, e, &mut events);
                            }
                        });
                    }
                });
            } else {
                ScrollArea::new().id("list").insets(top, bottom).show_rows(ui, ROW_HEIGHT, visible.len(), |ui, range| {
                    ui.spacing = 0.0;
                    for i in range {
                        let idx = visible[i];
                        let e = &entries[idx];
                        let w = ui.available_width() - 12.0;
                        let name = truncate(&e.name, 60);
                        let name_l = ui.layout_text(&name, &TextStyle::new(13.0));
                        let date_l = ui.layout_text(&fs::format_date(e.modified), &TextStyle::new(12.0));
                        let size_text = if e.is_dir { String::new() } else { fs::format_size(e.size, tr.tr("o")) };
                        let size_l = ui.layout_text(&size_text, &TextStyle::new(12.0));
                        let kind_l = ui.layout_text(tr.tr(fs::kind_label(e.kind)), &TextStyle::new(12.0));
                        let res = ui.allocate_response(vec2(w, ROW_HEIGHT), Sense::Drag);
                        let is_sel = selected.contains(&e.path);
                        let tex = if e.kind == Kind::Image { thumbs.as_mut().and_then(|t| t.get(&e.path)) } else { None };
                        let thumb_a = if tex.is_some() { ui.ctx.animate_bool(Id::new(("fth", &e.path)), true, Tuning::SNAP) } else { 0.0 };
                        let sel_a = ui.ctx.animate_bool(Id::new(("fsel", &e.path)), is_sel, Tuning::SNAP);
                        let hov_a = ui.ctx.animate_bool(Id::new(("fhov", &e.path)), res.hovered && !is_sel, Tuning::SNAP);
                        let glyph = if tex.is_none() { entry_icon(icons.as_deref_mut(), ui.ctx, e, places, 22.0) } else { None };
                        let mut p = ui.painter();
                        let body = res.rect.shrink2(vec2(0.0, 1.0));
                        if i % 2 == 1 {
                            p.fill(body, Corner::Radius(8.0), Color::black(0.025));
                        }
                        if hov_a > 0.01 {
                            p.fill(body, Corner::Radius(8.0), Color::black(0.05 * hov_a));
                        }
                        if sel_a > 0.01 {
                            p.fill(body, Corner::Radius(8.0), components::fade(pal.selection, sel_a));
                        }
                        if Some(idx) == hover_prev {
                            p.fill(body, Corner::Radius(8.0), pal.accent.alpha(0.3));
                            p.stroke(body, Corner::Radius(8.0), 2.0, pal.accent);
                        }
                        match (tex, glyph) {
                            (Some(t), _) => draw_thumb(&mut p, vec2(res.rect.min.x + 20.0, res.rect.center().y), 22.0, t, thumb_a),
                            (None, Some(g)) => draw_texture(&mut p, vec2(res.rect.min.x + 20.0, res.rect.center().y), 22.0, g),
                            _ => draw_glyph(&mut p, vec2(res.rect.min.x + 20.0, res.rect.center().y), 18.0, e.kind, pal),
                        }
                        let text_color = pal.text();
                        p.text(vec2(res.rect.min.x + 38.0, res.rect.center().y - name_l.size.y * 0.5), &name_l, text_color);
                        let sec = pal.text_secondary;
                        p.text(vec2(res.rect.max.x - 400.0, res.rect.center().y - date_l.size.y * 0.5), &date_l, sec);
                        p.text(vec2(res.rect.max.x - 230.0, res.rect.center().y - size_l.size.y * 0.5), &size_l, sec);
                        p.text(vec2(res.rect.max.x - 130.0, res.rect.center().y - kind_l.size.y * 0.5), &kind_l, sec);
                        handle(ui, &res, idx, e, &mut events);
                    }
                });
            }
        });
        self.cols = cols;
        let was_dragging = self.drag.is_some();
        for ev in events {
            match ev {
                Event::Clear => {
                    self.selected.clear();
                }
                Event::Press(idx) => self.press = Some((idx, 0.0)),
                Event::Drag(idx, d) => {
                    if let Some((p, dist)) = self.press.as_mut()
                        && *p == idx
                    {
                        *dist += d;
                        if *dist > 8.0 && self.drag.is_none() {
                            let path = self.entries[idx].path.clone();
                            if !self.selected.contains(&path) {
                                self.select_only(idx);
                            }
                            self.drag = Some(self.selected.iter().cloned().collect());
                        }
                    }
                }
                Event::DropHover(idx) => self.drop_hover = Some(idx),
                Event::ContextOpen(idx) => {
                    let e = &self.entries[idx];
                    if self.open_with.0 != e.path {
                        self.open_with = (e.path.clone(), if e.is_dir { Vec::new() } else { fs::open_with_apps(&e.path) });
                    }
                }
                Event::Open(idx) => self.open_entry(idx),
                Event::ContextSelect(idx) => self.select_only(idx),
                Event::Click { .. } if was_dragging => {}
                Event::Click { idx, additive, range } => {
                    if range {
                        self.select_range(idx);
                    } else if additive {
                        let p = self.entries[idx].path.clone();
                        if !self.selected.remove(&p) {
                            self.selected.insert(p);
                        }
                        self.anchor = Some(idx);
                        self.cursor = Some(idx);
                    } else {
                        self.select_only(idx);
                    }
                }
                Event::Cmd(c) => self.apply(ctx, c),
            }
        }
        if self.drag.is_some() {
            ctx.request_repaint();
            if ctx.input.released {
                let paths = self.drag.take().unwrap_or_default();
                self.press = None;
                if self.drop_hover.is_none()
                    && let Some(pi) = self.sidebar_hover
                {
                    let place = &self.places[pi];
                    if place.path == fs::trash_files_dir() {
                        for p in &paths {
                            let _ = trash::delete(p);
                        }
                    } else if place.path != std::path::Path::new(fs::RECENT) {
                        let dest = place.path.clone();
                        let suffix = tr.tr("copie").to_string();
                        let copy = ctx.input.modifiers.command;
                        for p in &paths {
                            let _ = if copy { fs::copy_into(p, &dest, &suffix) } else { fs::move_into(p, &dest, &suffix) };
                        }
                    }
                    self.reload();
                }
                if let Some(t) = self.drop_hover {
                    let dest = self.entries[t].path.clone();
                    let suffix = tr.tr("copie").to_string();
                    let copy = ctx.input.modifiers.command;
                    for p in &paths {
                        if *p == dest {
                            continue;
                        }
                        let _ = if copy { fs::copy_into(p, &dest, &suffix) } else { fs::move_into(p, &dest, &suffix) };
                    }
                    self.reload();
                }
            }
        } else if ctx.input.released {
            self.press = None;
        }
    }

    fn tab_bar(&mut self, ctx: &mut Context, f: chrome::Frame, pal: &Palette) {
        let n = self.tabs.len();
        if n < 2 {
            return;
        }
        let titles: Vec<String> = (0..n).map(|i| truncate(&self.tab_title(i), 22)).collect();
        let area = rect(f.content.min.x + 12.0, TOOLBAR_HEIGHT + 2.0 * INSET - 4.0, f.content.width() - 24.0, 26.0);
        match components::tab_bar(ctx, "tabbar", area, &titles, self.active, pal, self.dark) {
            Some(TabEvent::Close(i)) => self.close_tab(i),
            Some(TabEvent::Switch(i)) => self.switch_tab(i),
            None => {}
        }
    }

    fn columns_page(&mut self, ctx: &mut Context, f: chrome::Frame, pal: &Palette) {
        let tr = self.i18n.clone();
        let col_w = 230.0;
        let top = TOOLBAR_HEIGHT + 2.0 * INSET + self.tab_height();
        let current = self.col_entry();
        let preview_entry = current.clone().filter(|e| !e.is_dir);
        let n = self.columns.len();
        let bars = self.bars_height();
        let total = (n + preview_entry.is_some() as usize) as f32 * col_w;
        let shift = (total - f.content.width()).max(0.0);
        let active = self.col_active;
        let accent = pal.accent;
        let mut picked: Option<(usize, usize, bool)> = None;
        let columns = &self.columns;
        let mut thumbs = self.thumbs.as_mut();
        let mut icons = self.icons.as_mut();
        let places = &self.places;
        let col_h = f.screen.height() - bars;
        let col_area = Rect { min: f.content.min, max: vec2(f.content.max.x, f.content.max.y - bars) };
        region(ctx, "columns", col_area, |ui| {
            for (ci, col) in columns.iter().enumerate() {
                let x = f.content.min.x - shift + ci as f32 * col_w;
                let area = rect(x, 0.0, col_w, col_h);
                ui.in_rect(Id::new(("col", ci)), area, |ui| {
                    ScrollArea::new().id("col-scroll").insets(top, 10.0).show_rows(ui, 28.0, col.entries.len(), |ui, range| {
                        ui.spacing = 0.0;
                        for i in range {
                            let e = &col.entries[i];
                            let name = truncate(&e.name, 24);
                            let layout = ui.layout_text(&name, &TextStyle::new(13.0));
                            let res = ui.allocate_response(vec2(col_w - 12.0, 28.0), Sense::Click);
                            let glyph = entry_icon(icons.as_deref_mut(), ui.ctx, e, places, 20.0);
                            let selected = col.sel == Some(i);
                            let hot = selected && ci == active;
                            let mut p = ui.painter();
                            let body = res.rect.shrink2(vec2(4.0, 1.0));
                            if hot {
                                p.fill(body, Corner::Radius(8.0), accent);
                            } else if selected {
                                p.fill(body, Corner::Radius(8.0), Color::black(0.1));
                            } else if res.hovered {
                                p.fill(body, Corner::Radius(8.0), Color::black(0.04));
                            }
                            match glyph {
                                Some(g) => draw_texture(&mut p, vec2(body.min.x + 16.0, res.rect.center().y), 20.0, g),
                                None => draw_glyph(&mut p, vec2(body.min.x + 16.0, res.rect.center().y), 18.0, e.kind, pal),
                            }
                            let color = if hot { Color::white(1.0) } else { pal.text() };
                            p.text(vec2(body.min.x + 32.0, res.rect.center().y - layout.size.y * 0.5), &layout, color);
                            if e.is_dir {
                                p.icon(vec2(body.max.x - 12.0, res.rect.center().y), 10.0, Icon::ChevronRight, if hot { Color::white(0.9) } else { pal.text_secondary });
                            }
                            if res.double_clicked {
                                picked = Some((ci, i, true));
                            } else if res.clicked() {
                                picked = Some((ci, i, false));
                            }
                        }
                    });
                });
                ui.painter().line(vec2(x + col_w, 0.0), vec2(x + col_w, col_h), 1.0, Color::black(0.08));
            }
            if let Some(e) = &preview_entry {
                let x = f.content.min.x - shift + n as f32 * col_w;
                let cx = x + col_w * 0.5;
                let tex = if e.kind == Kind::Image { thumbs.as_mut().and_then(|t| t.get(&e.path)) } else { None };
                let name_l = ui.layout_text(&truncate(&e.name, 26), &TextStyle::new(14.0).weight(Weight::Semibold));
                let meta_l = ui.layout_text(&format!("{} · {}", tr.tr(fs::kind_label(e.kind)), fs::format_size(e.size, tr.tr("o"))), &TextStyle::new(12.0));
                let date_l = ui.layout_text(&fs::format_date(e.modified), &TextStyle::new(12.0));
                let big = if tex.is_none() { entry_icon(icons.as_deref_mut(), ui.ctx, e, places, 120.0) } else { None };
                let mut p = ui.painter();
                let c = vec2(cx, top + 90.0);
                match (tex, big) {
                    (Some(t), _) => draw_thumb(&mut p, c, 150.0, t, 1.0),
                    (None, Some(g)) => draw_texture(&mut p, c, 120.0, g),
                    _ => draw_glyph(&mut p, c, 110.0, e.kind, pal),
                }
                p.text_centered(rect(x, top + 180.0, col_w, 24.0), &name_l, pal.text(), 1.0);
                p.text_centered(rect(x, top + 206.0, col_w, 20.0), &meta_l, pal.text_secondary, 1.0);
                p.text_centered(rect(x, top + 228.0, col_w, 20.0), &date_l, pal.text_secondary, 1.0);
            }
        });
        if let Some((ci, i, double)) = picked {
            self.col_select(ci, i);
            if double {
                self.apply(ctx, Cmd::Open);
            }
        }
    }

    fn gallery_page(&mut self, ctx: &mut Context, f: chrome::Frame, pal: &Palette) {
        let tr = self.i18n.clone();
        let vis = self.visible();
        if vis.is_empty() {
            components::empty_state(ctx, "empty-gallery", f.content, tr.tr("Dossier vide"));
            return;
        }
        let top = TOOLBAR_HEIGHT + 2.0 * INSET + self.tab_height();
        let bars = self.bars_height();
        let cur = self.cursor.filter(|c| vis.contains(c)).unwrap_or(vis[0]);
        if self.cursor != Some(cur) || self.selected.len() != 1 {
            self.select_only(cur);
        }
        let entry = self.entries[cur].clone();
        if entry.kind == Kind::Image
            && let Some(t) = self.thumbs.as_mut()
        {
            t.open_preview(ctx, &entry.path);
        }
        let preview = if entry.kind == Kind::Image { self.thumbs.as_ref().and_then(|t| t.preview()) } else { None };
        let strip_h = 104.0;
        let area = rect(f.content.min.x + INSET, top, f.content.width() - 2.0 * INSET, f.screen.height() - top - strip_h - bars - 40.0);
        let strip_y = f.screen.height() - bars - strip_h;
        let pos = vis.iter().position(|&i| i == cur).unwrap_or(0);
        let cell = 88.0;
        let per = (((f.content.width() - 24.0) / cell) as usize).max(1);
        let start = pos.saturating_sub(per / 2).min(vis.len().saturating_sub(per));
        let end = (start + per).min(vis.len());
        let meta = format!("{} · {}", tr.tr(fs::kind_label(entry.kind)), if entry.is_dir { String::new() } else { fs::format_size(entry.size, tr.tr("o")) });
        let mut picked = None;
        let mut opened = None;
        let entries = &self.entries;
        let mut thumbs = self.thumbs.as_mut();
        let mut icons = self.icons.as_mut();
        let places = &self.places;
        region(ctx, "gallery", f.content, |ui| {
            let name_l = ui.layout_text(&truncate(&entry.name, 60), &TextStyle::new(14.0).weight(Weight::Semibold));
            let meta_l = ui.layout_text(&meta, &TextStyle::new(12.0));
            let big = if preview.is_none() { entry_icon(icons.as_deref_mut(), ui.ctx, &entry, places, 200.0) } else { None };
            {
                let mut p = ui.painter();
                match preview {
                    Some(tex) => {
                        let scale = (area.width() / tex.width as f32).min(area.height() / tex.height as f32).min(1.0);
                        let r = Rect::from_center_size(area.center(), vec2(tex.width as f32 * scale, tex.height as f32 * scale));
                        p.image(r, Corner::Radius(10.0), tex.id, rect(0.0, 0.0, 1.0, 1.0), Color::WHITE);
                    }
                    None => match big {
                        Some(g) => draw_texture(&mut p, area.center(), 190.0, g),
                        None => draw_glyph(&mut p, area.center(), 180.0, entry.kind, pal),
                    },
                }
                p.text_centered(rect(area.min.x, area.max.y + 2.0, area.width(), 22.0), &name_l, pal.text(), 1.0);
                p.text_centered(rect(area.min.x, area.max.y + 22.0, area.width(), 18.0), &meta_l, pal.text_secondary, 1.0);
            }
            let total = (end - start) as f32 * cell;
            let x0 = f.content.min.x + (f.content.width() - total) * 0.5;
            for (k, &idx) in vis[start..end].iter().enumerate() {
                let e = &entries[idx];
                let r = rect(x0 + k as f32 * cell, strip_y + 12.0, cell - 6.0, 78.0);
                let res = ui.interact(Id::new(("gal", k)), r, Sense::Click);
                let tex = if e.kind == Kind::Image { thumbs.as_mut().and_then(|t| t.get(&e.path)) } else { None };
                let small = if tex.is_none() { entry_icon(icons.as_deref_mut(), ui.ctx, e, places, 60.0) } else { None };
                let mut p = ui.painter();
                if idx == cur {
                    p.fill(r.expand(3.0), Corner::Radius(12.0), pal.selection);
                    p.stroke(r.expand(3.0), Corner::Radius(12.0), 2.0, pal.accent);
                } else if res.hovered {
                    p.fill(r.expand(3.0), Corner::Radius(12.0), Color::black(0.05));
                }
                match (tex, small) {
                    (Some(t), _) => draw_thumb(&mut p, r.center(), 68.0, t, 1.0),
                    (None, Some(g)) => draw_texture(&mut p, r.center(), 64.0, g),
                    _ => draw_glyph(&mut p, r.center(), 52.0, e.kind, pal),
                }
                if res.double_clicked {
                    opened = Some(idx);
                } else if res.clicked() {
                    picked = Some(idx);
                }
            }
        });
        if let Some(i) = picked {
            self.select_only(i);
        }
        if let Some(i) = opened {
            self.open_entry(i);
        }
    }

    fn drag_badge(&mut self, ctx: &mut Context) {
        let Some(paths) = &self.drag else { return };
        let Some(p) = ctx.input.pointer else { return };
        let first = paths.first().and_then(|p| p.file_name()).map(|n| truncate(&n.to_string_lossy(), 22)).unwrap_or_default();
        let text = if paths.len() > 1 { format!("{first} +{}", paths.len() - 1) } else { first };
        Panel::new("drag-badge", rect(p.x + 14.0, p.y + 14.0, 190.0, 34.0)).corner(Corner::Capsule).padding(8.0).show(ctx, |ui| {
            ui.label(&text);
        });
    }

    fn header(&mut self, ctx: &mut Context, f: chrome::Frame, pal: &Palette) {
        if self.view != 1 || self.entries.is_empty() || self.error.is_some() {
            return;
        }
        let tr = self.i18n.clone();
        let x0 = f.content.min.x + INSET;
        let w = f.content.width() - 2.0 * INSET - 12.0;
        let y = TOOLBAR_HEIGHT + 2.0 * INSET - 6.0 + self.tab_height();
        let bar = rect(x0, y, w, HEADER_HEIGHT);
        let columns = [
            HeaderColumn { label: tr.tr("Nom"), x: x0 + 38.0 },
            HeaderColumn { label: tr.tr("Date de modification"), x: x0 + w - 400.0 },
            HeaderColumn { label: tr.tr("Taille"), x: x0 + w - 230.0 },
            HeaderColumn { label: tr.tr("Type"), x: x0 + w - 130.0 },
        ];
        if let Some(col) = components::sortable_header(ctx, "list-header", bar, &columns, self.sort_col, self.sort_asc, pal) {
            if self.sort_col == col {
                self.sort_asc = !self.sort_asc;
            } else {
                self.sort_col = col;
                self.sort_asc = true;
            }
            let keep: Vec<PathBuf> = self.selected.iter().cloned().collect();
            self.reload();
            self.select_paths(keep);
        }
    }

    fn quick_look(&mut self, ctx: &mut Context, pal: &Palette) {
        let tr = self.i18n.clone();
        let target = self.current_entry();
        let Some(entry) = target else {
            self.quick = false;
            if let Some(t) = self.thumbs.as_mut() {
                t.close_preview(ctx);
            }
            return;
        };
        if self.quick && self.quick_path.as_ref() != Some(&entry.path) {
            self.quick_path = Some(entry.path.clone());
            self.quick_text = None;
            if entry.kind == Kind::Image {
                if let Some(t) = self.thumbs.as_mut() {
                    t.open_preview(ctx, &entry.path);
                }
            } else if let Some(t) = self.thumbs.as_mut() {
                t.close_preview(ctx);
            }
            if entry.kind == Kind::Text
                && let Ok(bytes) = std::fs::read(&entry.path)
            {
                let head = &bytes[..bytes.len().min(6000)];
                self.quick_text = Some(String::from_utf8_lossy(head).to_string());
            }
        }
        let mut open = self.quick;
        let preview = self.thumbs.as_ref().and_then(|t| t.preview());
        let text = self.quick_text.clone();
        modal(ctx, Id::new("quicklook"), &mut open, 640.0, |ui| {
            ui.heading(&truncate(&entry.name, 48));
            let meta = format!("{} · {} · {}", tr.tr(fs::kind_label(entry.kind)), if entry.is_dir { String::new() } else { fs::format_size(entry.size, tr.tr("o")) }, fs::format_date(entry.modified));
            ui.secondary(&meta);
            ui.space(10.0);
            let area = ui.allocate(vec2(ui.available_width(), 380.0));
            let layouts: Vec<_> = match (&text, preview) {
                (Some(t), None) => t.lines().take(22).map(|l| ui.layout_text(&truncate(l, 78), &TextStyle::new(12.0).mono())).collect(),
                _ => Vec::new(),
            };
            let mut p = ui.painter();
            match (preview, &text) {
                (Some(tex), _) => {
                    let scale = (area.width() / tex.width as f32).min(area.height() / tex.height as f32).min(1.0);
                    let r = Rect::from_center_size(area.center(), vec2(tex.width as f32 * scale, tex.height as f32 * scale));
                    p.image(r, Corner::Radius(10.0), tex.id, rect(0.0, 0.0, 1.0, 1.0), Color::WHITE);
                }
                (None, Some(_)) => {
                    p.fill(area, Corner::Radius(10.0), Color::black(0.04));
                    for (i, l) in layouts.iter().enumerate() {
                        p.text(vec2(area.min.x + 14.0, area.min.y + 10.0 + i as f32 * 16.0), l, pal.text());
                    }
                }
                _ => draw_glyph(&mut p, area.center(), 150.0, entry.kind, pal),
            }
        });
        if !open {
            self.quick = false;
            self.quick_path = None;
            if let Some(t) = self.thumbs.as_mut() {
                t.close_preview(ctx);
            }
        }
    }

    fn confirm_dialog(&mut self, ctx: &mut Context) {
        let tr = self.i18n.clone();
        let buttons = [tr.tr("Annuler"), tr.tr("Vider la corbeille")];
        let picked = alert(ctx, Id::new("empty-trash"), &mut self.confirm_empty, tr.tr("Vider la corbeille"), tr.tr("Les éléments seront supprimés définitivement."), &buttons);
        if picked == Some(1) {
            if let Ok(items) = trash::os_limited::list() {
                let _ = trash::os_limited::purge_all(items);
            }
            self.reload();
        }
    }

    fn rename_dialog(&mut self, ctx: &mut Context) {
        let Some(mut st) = self.rename.take() else { return };
        let tr = self.i18n.clone();
        let labels = PromptLabels {
            title: tr.tr("Renommer"),
            hint: tr.tr("Nouveau nom"),
            error: tr.tr("Ce nom existe déjà"),
            ok: tr.tr("Valider"),
            cancel: tr.tr("Annuler"),
        };
        match components::text_prompt(ctx, "rename", &mut st.prompt, &labels) {
            PromptResult::Cancel => {}
            PromptResult::Open => self.rename = Some(st),
            PromptResult::Commit => {
                let name = st.prompt.value.trim().to_string();
                if !name.is_empty() && !name.contains('/') {
                    match fs::rename(&st.path, &name) {
                        Ok(newp) => {
                            self.reload();
                            self.select_paths(vec![newp]);
                            return;
                        }
                        Err(_) => st.prompt.error = true,
                    }
                }
                self.rename = Some(st);
            }
        }
    }

    fn sidebar(&mut self, ctx: &mut Context, f: chrome::Frame) {
        let tr = self.i18n.clone();
        let pal = palette(self.dark);
        let mut items: Vec<SidebarItem> = Vec::new();
        let mut map: Vec<Option<usize>> = Vec::new();
        items.push(SidebarItem::Header(tr.tr("Favoris")));
        map.push(None);
        for (i, p) in self.places.iter().enumerate().filter(|(_, p)| !p.ejectable) {
            let label = if p.translate { tr.tr(&p.label) } else { p.label.as_str() };
            let icon = match self.icons.as_mut().and_then(|t| t.symbolic(ctx, p.symbolic, 18.0)) {
                Some(t) => SidebarIcon::Texture(t),
                None => SidebarIcon::Builtin(p.icon),
            };
            items.push(SidebarItem::Row { icon, label, ejectable: false });
            map.push(Some(i));
        }
        if self.places.iter().any(|p| p.ejectable) {
            items.push(SidebarItem::Header(tr.tr("Emplacements")));
            map.push(None);
            for (i, p) in self.places.iter().enumerate().filter(|(_, p)| p.ejectable) {
                let icon = match self.icons.as_mut().and_then(|t| t.symbolic(ctx, p.symbolic, 18.0)) {
                    Some(t) => SidebarIcon::Texture(t),
                    None => SidebarIcon::Builtin(p.icon),
                };
                items.push(SidebarItem::Row { icon, label: p.label.as_str(), ejectable: true });
                map.push(Some(i));
            }
        }
        let selected = map.iter().position(|m| *m == Some(self.place));
        let labels = [tr.tr("Fermer"), tr.tr("Réduire"), tr.tr("Agrandir")];
        let mut light = None;
        let mut out = components::SidebarOut::default();
        let origin = vec2(f.sidebar.min.x + 20.0, f.sidebar.min.y + 20.0);
        chrome::sidebar(ctx, "sidebar", f.sidebar, |ui| {
            light = chrome::traffic_lights(ui, origin, labels);
            ui.space(30.0);
            ScrollArea::new().id("places").show(ui, |ui| {
                out = components::sidebar_list(ui, selected, &items, pal.text_secondary);
            });
        });
        self.sidebar_hover = out.hovered.and_then(|i| map[i]);
        if let Some(i) = light {
            chrome::window_action(ctx, i);
        }
        if let Some(pi) = out.eject.and_then(|i| map[i]) {
            fs::eject(&self.places[pi].path);
        } else if let Some(pi) = out.clicked.and_then(|i| map[i]) {
            self.place = pi;
            let path = self.places[pi].path.clone();
            self.navigate(path);
        }
    }

    fn toolbar(&mut self, ctx: &mut Context, f: chrome::Frame) {
        let tr = self.i18n.clone();
        let y = f.toolbar_y;
        let left = f.content.min.x + 12.0;
        let (back, forward) = components::nav_buttons(ctx, "nav", vec2(left, y), self.position > 0, self.position + 1 < self.history.len());
        if back {
            self.step(true);
        }
        if forward {
            self.step(false);
        }
        let title = if self.cwd == fs::trash_files_dir() {
            tr.tr("Corbeille").to_string()
        } else if self.cwd == std::path::Path::new(fs::RECENT) {
            tr.tr("Récents").to_string()
        } else {
            self.cwd.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "/".into())
        };
        components::toolbar_title(ctx, "title", vec2(left + 108.0, y), &title);
        let right = f.screen.max.x - 12.0;
        let search_w = 190.0;
        self.search_focused = components::search_capsule(ctx, "search", rect(right - search_w, y, search_w, 40.0), &mut self.search, tr.tr("Rechercher"));
        let labels = [tr.tr("Icônes"), tr.tr("Liste"), tr.tr("Colonnes"), tr.tr("Galerie")];
        let seg_w = 310.0;
        components::segmented_capsule(ctx, "view", rect(right - search_w - 12.0 - seg_w, y, seg_w, 40.0), &mut self.view, &labels);
        let hidden = self.show_hidden;
        let (sort_col, path_bar, status_bar) = (self.sort_col, self.show_path_bar, self.show_status_bar);
        let mut action = 0usize;
        components::menu_capsule(ctx, "options", rect(right - search_w - seg_w - 68.0, y, 44.0, 40.0), Icon::Ellipsis, |ui| {
            if ui.add(MenuItem::new(tr.tr("Nouvel onglet")).icon(Icon::Plus).shortcut("Ctrl T")).clicked() {
                action = 1;
            }
            ui.separator();
            for (i, key) in ["Nom", "Date de modification", "Taille", "Type"].iter().enumerate() {
                if ui.add(MenuItem::new(tr.tr(key)).checked(sort_col == i)).clicked() {
                    action = 10 + i;
                }
            }
            ui.separator();
            if ui.add(MenuItem::new(tr.tr("Afficher les fichiers cachés")).checked(hidden)).clicked() {
                action = 2;
            }
            if ui.add(MenuItem::new(tr.tr("Afficher la barre des chemins")).checked(path_bar)).clicked() {
                action = 3;
            }
            if ui.add(MenuItem::new(tr.tr("Afficher la barre d'état")).checked(status_bar)).clicked() {
                action = 4;
            }
            if ui.add(MenuItem::new(tr.tr("Aller au dossier")).shortcut("Ctrl Maj G")).clicked() {
                action = 5;
            }
            action != 0
        });
        match action {
            1 => self.new_tab(),
            3 => self.show_path_bar = !self.show_path_bar,
            4 => self.show_status_bar = !self.show_status_bar,
            5 => self.goto = Some(TextPrompt::new(self.cwd.to_string_lossy().to_string())),
            10..=13 => {
                let col = action - 10;
                if self.sort_col == col {
                    self.sort_asc = !self.sort_asc;
                } else {
                    self.sort_col = col;
                    self.sort_asc = true;
                }
                let keep: Vec<PathBuf> = self.selected.iter().cloned().collect();
                self.reload();
                self.select_paths(keep);
            }
            2 => {
                self.show_hidden = !self.show_hidden;
                self.reload();
            }
            _ => {}
        }
    }
}

impl App for Finder {
    fn setup(&mut self, ctx: &mut Context) {
        self.thumbs = Some(Thumbs::new(ctx.waker()));
        let watcher = ThemeWatcher::start(ctx.waker());
        self.dark = watcher.dark();
        self.icons = IconTheme::load(self.dark);
        theme::apply(ctx, self.dark);
        self.watcher = Some(watcher);
    }

    fn window_created(&mut self, window: &winit::window::Window) {
        window.set_decorations(false);
    }

    fn file_dropped(&mut self, ctx: &mut Context, path: &std::path::Path) {
        let suffix = self.i18n.tr("copie").to_string();
        if let Ok(dst) = fs::copy_into(path, &self.cwd, &suffix) {
            self.reload();
            self.select_paths(vec![dst]);
            ctx.request_repaint();
        }
    }

    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        self.refresh_places();
        ctx.request_repaint_after(std::time::Duration::from_secs(3));
        if let Some(t) = self.thumbs.as_mut() {
            t.pump(ctx);
        }
        if let Some(w) = &self.watcher {
            let d = w.dark();
            if d != self.dark {
                self.dark = d;
                theme::apply(ctx, d);
                if let Some(t) = self.icons.as_mut() {
                    t.clear(ctx);
                }
                self.icons = IconTheme::load(d);
            }
        }
        let pal = palette(self.dark);
        chrome::background(ctx, &pal);
        let f = chrome::frame(ctx.screen);
        self.shortcuts(ctx);
        if self.view != self.last_view {
            self.last_view = self.view;
            self.rebuild_columns();
        }
        if self.view == 2 {
            self.columns_page(ctx, f, &pal);
        } else if self.view == 3 {
            self.gallery_page(ctx, f, &pal);
        } else {
            self.page(ctx, f, &pal);
        }
        let fade = Rect { min: vec2(f.content.min.x, 0.0), max: vec2(f.screen.max.x, TOOLBAR_HEIGHT + 2.0 * INSET + 4.0) };
        chrome::edge_fade(ctx, "edge-fade", fade, pal.window);
        self.bottom_bars(ctx, f, &pal);
        self.tab_bar(ctx, f, &pal);
        self.header(ctx, f, &pal);
        self.sidebar(ctx, f);
        self.toolbar(ctx, f);
        self.rename_dialog(ctx);
        self.quick_look(ctx, &pal);
        self.confirm_dialog(ctx);
        self.goto_dialog(ctx);
        self.info_dialog(ctx);
        self.drag_badge(ctx);
    }
}
