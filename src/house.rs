//! Levi's House: the shop, his toy box and wardrobe, tricks, the album and settings.
//! It's the same exe started with --house, and only runs while the window's open.

use crate::body::Body;
use crate::catalog::{self, Cat, Item};
use crate::render::{cam, Renderer, Scene};
use crate::save::{self, Cmd, Save, Stat};
use crate::world::World;
use crate::{app, photos, rig, win};
use eframe::egui::*;
use glam::{Mat4, Vec2 as V2, Vec3 as V3};
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant, SystemTime};
use crate::win::RECT;

// the colours come from his collar and tag
const BG: Color32 = Color32::from_rgb(247, 243, 235);
const CARD: Color32 = Color32::from_rgb(255, 254, 251);
const INK: Color32 = Color32::from_rgb(38, 35, 38);
const SOFT: Color32 = Color32::from_rgb(112, 105, 102);
const LINE: Color32 = Color32::from_rgb(230, 222, 208);
const TAG: Color32 = Color32::from_rgb(14, 122, 166);
const TAN: Color32 = Color32::from_rgb(214, 170, 104);
const GOLD: Color32 = Color32::from_rgb(166, 112, 18);

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Home,
    Shop,
    Toys,
    Closet,
    Tricks,
    Album,
    Settings,
}
const TABS: [(Tab, &str); 7] = [(Tab::Home, "Home"), (Tab::Shop, "Shop"), (Tab::Toys, "Toy box"), (Tab::Closet, "Closet"), (Tab::Tricks, "Tricks"), (Tab::Album, "Album"), (Tab::Settings, "Settings")];

struct House {
    tab: Tab,
    shelf: Cat,
    s: Save,
    seen: Option<SystemTime>,
    look: Instant,
    r: Option<Renderer>,
    body: Body,
    turn: f32,
    drag_turn: f32,
    pic: Option<TextureHandle>,
    drawn: Instant,
    thumbs: HashMap<&'static str, TextureHandle>,
    todo: Vec<&'static Item>,
    toast: Option<(String, Instant)>,
    try_on: Option<&'static str>,
    snaps: Vec<TextureHandle>,
    rx: Option<Receiver<photos::Picture>>,
    photo_count: usize,
    edited: Option<Instant>,
    woke: Instant,
    moods: Vec<TextureHandle>,
    more: bool,
}

pub fn run() {
    let arg = std::env::args().skip_while(|a| a != "--tab").nth(1).unwrap_or_default();
    let tab = TABS.iter().find(|t| t.1.eq_ignore_ascii_case(&arg)).map_or(Tab::Home, |t| t.0);
    // checks take their pictures without getting in anybody's way
    let aside = std::env::args().any(|a| a == "--aside");
    if !aside && !win::running() {
        wake();
    }
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/logo.png")).unwrap_or_default();
    let mut view = ViewportBuilder::default().with_inner_size([980.0, 700.0]).with_min_inner_size([760.0, 520.0]).with_icon(icon);
    if aside {
        view = view.with_position([-4000.0, 100.0]).with_active(false).with_taskbar(false);
    }
    let mut gpu = eframe::egui_wgpu::WgpuConfiguration::default();
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(n) = &mut gpu.wgpu_setup {
        n.instance_descriptor.backends = if cfg!(windows) { wgpu::Backends::DX12 } else { wgpu::Backends::METAL };
        n.power_preference = wgpu::PowerPreference::LowPower;
    }
    let opts = eframe::NativeOptions { viewport: view, wgpu_options: gpu, ..Default::default() };
    let _ = eframe::run_native("Levi's House", opts, Box::new(move |cc| {
        style(&cc.egui_ctx);
        win::at_home();
        Ok(Box::new(House::new(tab)))
    }));
}
fn wake() {
    if let Ok(e) = std::env::current_exe() {
        let _ = std::process::Command::new(e).spawn();
    }
}

fn style(ctx: &Context) {
    let mut f = FontDefinitions::default();
    // the system's own letters: (file, which one inside it)
    let (body, bold) = if cfg!(windows) {
        let d = std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into())).join("Fonts");
        ((d.join("segoeui.ttf"), 0), (d.join("seguisb.ttf"), 0))
    } else {
        let d = std::path::PathBuf::from("/System/Library/Fonts/HelveticaNeue.ttc");
        ((d.clone(), 0), (d, 1))
    };
    for (name, (file, index), fam) in [("body", body, FontFamily::Proportional), ("bold", bold, FontFamily::Name("bold".into()))] {
        let base = f.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
        let list = f.families.entry(fam).or_insert(base);
        if let Ok(b) = std::fs::read(file) {
            f.font_data.insert(name.into(), FontData { index, ..FontData::from_owned(b) }.into());
            list.insert(0, name.into());
        }
    }
    ctx.set_fonts(f);
    ctx.set_theme(Theme::Light);
    ctx.style_mut(|s| {
        let v = &mut s.visuals;
        *v = Visuals::light();
        v.panel_fill = BG;
        v.window_fill = CARD;
        v.override_text_color = Some(INK);
        v.selection.bg_fill = Color32::from_rgb(120, 186, 212);
        v.selection.stroke = Stroke::new(1.0_f32, TAG);
        v.extreme_bg_color = Color32::from_rgb(236, 229, 216);
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
            w.corner_radius = CornerRadius::same(7);
            w.bg_stroke = Stroke::new(1.0_f32, LINE);
        }
        v.widgets.inactive.weak_bg_fill = CARD;
        v.widgets.inactive.bg_fill = Color32::from_rgb(222, 212, 194);
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(243, 236, 222);
        v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, TAN);
        v.widgets.active.weak_bg_fill = Color32::from_rgb(235, 225, 205);
        s.spacing.item_spacing = vec2(10.0, 10.0);
        s.spacing.button_padding = vec2(13.0, 7.0);
        s.spacing.slider_width = 190.0;
        s.spacing.icon_width = 18.0;
        s.spacing.icon_width_inner = 11.0;
        s.spacing.interact_size.y = 28.0;
        s.interaction.selectable_labels = false;
        for (k, z) in [(TextStyle::Body, 15.0), (TextStyle::Button, 15.0), (TextStyle::Small, 13.0), (TextStyle::Heading, 25.0)] {
            s.text_styles.insert(k, FontId::proportional(z));
        }
    });
}
fn bold(s: impl Into<String>, size: f32) -> RichText {
    RichText::new(s).font(FontId::new(size, FontFamily::Name("bold".into())))
}
fn soft(s: impl Into<String>) -> RichText {
    RichText::new(s).color(SOFT)
}
fn card() -> Frame {
    Frame::new().fill(CARD).corner_radius(14).stroke(Stroke::new(1.0_f32, LINE)).inner_margin(16)
}
/// A label in a column of its own, lined up on the left (or right).
fn column(ui: &mut Ui, w: f32, text: RichText, right: bool) {
    let l = if right { Layout::right_to_left(Align::Center) } else { Layout::left_to_right(Align::Center) };
    ui.allocate_ui_with_layout(vec2(w, 20.0), l, |ui| {
        ui.set_width(w);
        ui.label(text);
    });
}
fn main_button(ui: &mut Ui, s: &str, on: bool) -> Response {
    ui.add_enabled(on, Button::new(bold(s, 15.0).color(Color32::WHITE)).fill(TAG).stroke(Stroke::NONE))
}
fn coin(ui: &mut Ui, r: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(r * 2.0), Sense::hover());
    let p = ui.painter();
    p.circle_filled(rect.center(), r, Color32::from_rgb(214, 152, 32));
    p.circle_filled(rect.center() - vec2(0.0, r * 0.08), r * 0.84, Color32::from_rgb(249, 200, 74));
    p.circle_filled(rect.center() + vec2(0.0, r * 0.2), r * 0.28, Color32::from_rgb(214, 152, 32));
    for a in [-0.9f32, -0.3, 0.3, 0.9] {
        p.circle_filled(rect.center() + vec2(a.sin(), -a.cos()) * r * 0.46, r * 0.12, Color32::from_rgb(214, 152, 32));
    }
}

/// Draw something and trim the empty edges.
fn trimmed(r: &mut Renderer, rect: RECT, ppu: f32, s: &Scene, bones: &[Mat4]) -> Option<ColorImage> {
    let (w, h) = ((rect.right - rect.left) as usize, (rect.bottom - rect.top) as usize);
    r.draw(rect, ppu, s, bones).ok()?;
    let px = r.read(w as u32, h as u32);
    let (mut a, mut b, mut c, mut d) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if px[(y * w + x) * 4 + 3] > 40 {
                (a, b, c, d) = (a.min(x), b.min(y), c.max(x), d.max(y));
            }
        }
    }
    if c <= a || d <= b {
        return None;
    }
    let side = (c - a).max(d - b) + 9;
    let (ox, oy) = ((a + c) as i32 / 2 - side as i32 / 2, (b + d) as i32 / 2 - side as i32 / 2);
    let mut out = ColorImage::new([side, side], Color32::TRANSPARENT);
    for y in 0..side as i32 {
        for x in 0..side as i32 {
            let (u, v) = (x + ox, y + oy);
            if u >= 0 && v >= 0 && (u as usize) < w && (v as usize) < h {
                let i = (v as usize * w + u as usize) * 4;
                out.pixels[(y * side as i32 + x) as usize] = Color32::from_rgba_unmultiplied(px[i], px[i + 1], px[i + 2], px[i + 3]);
            }
        }
    }
    Some(out)
}

fn posed(p: rig::Pose, yaw: f32) -> Body {
    let mut b = Body::new(V2::ZERO);
    b.yaw = yaw;
    b.pose = p;
    b.target = p;
    b.replant();
    for _ in 0..40 {
        b.step(1.0 / 60.0);
    }
    b
}

pub fn thumb(r: &mut Renderer, i: &'static Item) -> Option<ColorImage> {
    let mut s = Scene::default();
    if i.cat == Cat::Wear {
        let b = posed(rig::SIT, 0.55);
        let tint = catalog::COLOURS[if i.id == "collar" { 0 } else { 1 }].1;
        app::levi_draws(&b, &[(i.mesh, tint)], 12, 0.0, &mut s);
        let whole = catalog::slot(i.id) == "body";
        let ppu = if whole { 210.0 } else { 330.0 };
        let c = if whole { V3::new(0.0, 0.42, 0.0) } else { b.joint(rig::b::HEAD) + V3::Y * 0.02 };
        let (x, y) = (c.x * ppu, (c.z * cam().0 - c.y * cam().1) * ppu);
        let k = if whole { 130.0 } else { 118.0 };
        let rect = RECT { left: (x - k) as i32, top: (y - k) as i32, right: (x + k) as i32, bottom: (y + k) as i32 };
        return trimmed(r, rect, ppu, &s, &b.solved.skin);
    }
    let mut w = World::new(3);
    let id = w.spawn(i, V3::new(0.0, 0.0, 0.0));
    let t = w.things.iter_mut().find(|t| t.id == id)?;
    if t.body.is_some() {
        t.rot = glam::Quat::from_rotation_x(0.25) * glam::Quat::from_rotation_y(0.55);
    }
    w.ppu = 100.0;
    let q = w.thing_rect(w.get(id)?);
    w.ppu = 100.0 * 210.0 / ((q.right - q.left).max(q.bottom - q.top) as f32);
    let t = w.get(id)?;
    w.draws(t, &mut s);
    let rect = w.thing_rect(t);
    trimmed(r, rect, w.ppu, &s, &[Mat4::IDENTITY])
}

type Mood = (&'static str, &'static str, Color32, [f32; 5]);
/// name, what it means, the card's colour, and energy, mischief, clinginess, appetite, bravery
const MOODS: [Mood; 4] = [
    ("Couch potato", "Naps. Snacks. Naps.", Color32::from_rgb(216, 221, 238), [0.15, 0.2, 0.45, 0.95, 0.4]),
    ("Good boy", "Plays, then rests", Color32::from_rgb(236, 224, 199), [0.6, 0.5, 0.6, 0.8, 0.4]),
    ("Velcro dog", "Never far from you", Color32::from_rgb(243, 214, 212), [0.5, 0.25, 1.0, 0.7, 0.2]),
    ("Little menace", "Zoomies and schemes", Color32::from_rgb(203, 227, 218), [1.0, 1.0, 0.55, 0.9, 0.9]),
];
fn mood(s: &save::Settings) -> Option<usize> {
    MOODS.iter().position(|m| m.3.iter().zip([s.energy, s.mischief, s.cling, s.greed, s.brave]).all(|(a, b)| (a - b).abs() < 0.02))
}
fn mood_picture(r: &mut Renderer, i: usize) -> Option<ColorImage> {
    let b = match i {
        0 => posed(rig::Pose { lid: 0.8, ..rig::HEAD_DOWN }, 0.8),
        1 => posed(rig::SIT, 0.4),
        2 => posed(rig::Pose { head_p: -0.3, tongue: 0.4, jaw: 0.2, ..rig::PAW }, 0.1),
        _ => posed(rig::Pose { jaw: 0.6, tongue: 0.6, ..rig::BOW }, 0.85),
    };
    let mut s = Scene::default();
    app::levi_draws(&b, &[("collar_tint", catalog::COLOURS[0].1)], 13, 0.0, &mut s);
    let ppu = 300.0;
    let cy = (-0.42 * cam().1 * ppu) as i32;
    trimmed(r, RECT { left: -270, right: 270, top: cy - 270, bottom: cy + 270 }, ppu, &s, &b.solved.skin)
}

/// A friendly on/off row: the whole card is the button.
fn switch(ui: &mut Ui, on: &mut bool, title: &str, what: &str) {
    let (r, q) = ui.allocate_exact_size(vec2(ui.available_width(), 60.0), Sense::click());
    let t = ui.ctx().animate_bool(q.id, *on);
    let p = ui.painter();
    p.rect(r, 14, CARD, Stroke::new(1.0_f32, if q.hovered() { TAN } else { LINE }), StrokeKind::Inside);
    p.text(r.left_center() + vec2(16.0, -10.0), Align2::LEFT_CENTER, title, FontId::new(15.5, FontFamily::Name("bold".into())), INK);
    p.text(r.left_center() + vec2(16.0, 11.0), Align2::LEFT_CENTER, what, FontId::proportional(13.0), SOFT);
    let k = Rect::from_center_size(r.right_center() - vec2(42.0, 0.0), vec2(46.0, 26.0));
    p.rect_filled(k, 13, Color32::from_rgb(214, 204, 188).lerp_to_gamma(TAG, t));
    p.circle_filled(pos2(lerp(k.left() + 13.0..=k.right() - 13.0, t), k.center().y), 10.0, Color32::WHITE);
    if q.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        *on = !*on;
    }
}

impl House {
    /// Four Levis, small to large. Pick one.
    fn sizes(&mut self, ui: &mut Ui) {
        let all = [(100.0, "Pocket"), (150.0, "Just right"), (215.0, "Big"), (290.0, "Huge")];
        let now = self.s.settings.size;
        let near = all.iter().map(|a| a.0).min_by(|a, b| (a - now).abs().total_cmp(&(b - now).abs())).unwrap_or(150.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let w = (ui.available_width() - 12.0) / 4.0;
            for (i, (z, name)) in all.into_iter().enumerate() {
                let (r, q) = ui.allocate_exact_size(vec2(w, 118.0), Sense::click());
                let on = near == z;
                if on || q.hovered() {
                    ui.painter().rect_filled(r, 10, if on { Color32::from_rgb(214, 233, 241) } else { Color32::from_rgb(243, 237, 225) });
                }
                if let Some(t) = self.moods.get(1) {
                    let k = [34.0, 50.0, 66.0, 84.0][i];
                    ui.painter().image(t.id(), Rect::from_min_size(pos2(r.center().x - k / 2.0, r.bottom() - 28.0 - k), Vec2::splat(k)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                }
                ui.painter().text(pos2(r.center().x, r.bottom() - 14.0), Align2::CENTER_CENTER, name, FontId::proportional(13.0), if on { INK } else { SOFT });
                if q.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    self.s.settings.size = z;
                }
            }
        });
    }
    fn louds(&mut self, ui: &mut Ui) {
        let s = &mut self.s.settings;
        let now = if s.sound < 0.05 { 0 } else if !s.barks { 1 } else if s.sound < 0.7 { 2 } else { 3 };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let w = (ui.available_width() - 12.0) / 4.0;
            for (i, name) in ["Silent", "No barking", "Normal", "Loud"].into_iter().enumerate() {
                let (r, q) = ui.allocate_exact_size(vec2(w, 118.0), Sense::click());
                let on = now == i;
                let p = ui.painter();
                if on || q.hovered() {
                    p.rect_filled(r, 10, if on { Color32::from_rgb(214, 233, 241) } else { Color32::from_rgb(243, 237, 225) });
                }
                // a little speaker, with more waves the louder it gets
                let c = pos2(r.center().x - [0.0, 4.0, 7.0, 10.0][i], r.top() + 48.0);
                let ink = if on { TAG } else { Color32::from_rgb(150, 141, 133) };
                p.rect_filled(Rect::from_center_size(c - vec2(9.0, 0.0), vec2(9.0, 13.0)), 2, ink);
                p.add(Shape::convex_polygon(vec![c + vec2(-6.0, -6.0), c + vec2(5.0, -15.0), c + vec2(5.0, 15.0), c + vec2(-6.0, 6.0)], ink, Stroke::NONE));
                for k in 0..i {
                    let rad = 10.0 + 7.5 * k as f32;
                    let pts: Vec<Pos2> = (-6..=6).map(|a| c + vec2(6.0, 0.0) + Vec2::angled(a as f32 * 0.13) * rad).collect();
                    p.add(Shape::line(pts, Stroke::new(2.6_f32, ink)));
                }
                if i == 0 {
                    p.line_segment([c + vec2(-17.0, -17.0), c + vec2(15.0, 17.0)], Stroke::new(3.0_f32, ink));
                }
                p.text(pos2(r.center().x, r.bottom() - 14.0), Align2::CENTER_CENTER, name, FontId::proportional(13.0), if on { INK } else { SOFT });
                if q.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    (s.sound, s.barks) = [(0.0, true), (0.5, false), (0.5, true), (1.0, true)][i];
                }
            }
        });
    }
    fn new(tab: Tab) -> House {
        House { tab, shelf: Cat::Toy, s: Save::load(), seen: None, look: Instant::now(), r: Renderer::new().ok(), body: posed(rig::SIT, 0.35), turn: 0.35, drag_turn: 0.0, pic: None, drawn: Instant::now(), thumbs: HashMap::new(), todo: catalog::ITEMS.iter().rev().collect(), toast: None, try_on: None, snaps: vec![], rx: None, photo_count: 0, edited: None, woke: Instant::now(), moods: vec![], more: false }
    }
    fn ask(&mut self, c: Cmd) {
        if !win::send(&c) {
            self.say("Levi's still waking up. Try again in a second.");
            if self.woke.elapsed() > Duration::from_secs(4) {
                self.woke = Instant::now();
                wake();
            }
        }
        self.seen = None;
        self.look = Instant::now().checked_sub(Duration::from_secs(1)).unwrap_or_else(Instant::now);
    }
    fn say(&mut self, s: impl Into<String>) {
        self.toast = Some((s.into(), Instant::now()));
    }
    fn refresh(&mut self) {
        if self.look.elapsed() < Duration::from_millis(250) || self.edited.is_some() {
            return;
        }
        self.look = Instant::now();
        let m = std::fs::metadata(save::path()).and_then(|m| m.modified()).ok();
        if m != self.seen {
            self.seen = m;
            // read-only: the overlay looks after this file
            if let Some(s) = std::fs::read(save::path()).ok().and_then(|b| serde_json::from_slice(&b).ok()) {
                self.s = s;
            }
        }
    }

    fn picture(&mut self, ui: &mut Ui, id: &'static str, size: f32, known: bool) -> Response {
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click_and_drag());
        match self.thumbs.get(id) {
            Some(t) => {
                let tint = if known { Color32::WHITE } else { Color32::from_rgba_unmultiplied(0, 0, 0, 38) };
                ui.painter().image(t.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
            }
            None => {
                ui.painter().circle_filled(rect.center(), size * 0.2, LINE);
            }
        }
        resp
    }

    /// Him, live, turning as you drag.
    fn mirror(&mut self, ui: &mut Ui, w: f32, h: f32) {
        let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click_and_drag());
        self.drag_turn = resp.drag_delta().x * 0.012;
        self.turn += self.drag_turn;
        ui.painter().rect_filled(rect, 14, Color32::from_rgb(236, 229, 214));
        ui.painter().add(Shape::ellipse_filled(rect.center() + vec2(0.0, h * 0.30), vec2(w * 0.32, h * 0.10), Color32::from_rgb(222, 211, 189)));
        let dt = self.drawn.elapsed().as_secs_f32();
        if dt > 1.0 / 32.0 {
            self.drawn = Instant::now();
            let mut p = rig::SIT;
            if let Some(m) = resp.hover_pos() {
                p.head_y = ((m.x - rect.center().x) / w * 1.6).clamp(-0.8, 0.8);
                p.head_p = ((m.y - rect.center().y) / h * 0.9).clamp(-0.4, 0.4);
                p.wag = 0.7;
            }
            self.body.target = p;
            let d = crate::body::wrap(self.turn - self.body.yaw);
            self.body.yaw += d * (dt * 10.0).min(1.0);
            self.body.replant();
            for _ in 0..((dt * 60.0) as usize).clamp(1, 4) {
                self.body.step(1.0 / 60.0);
            }
            let scale = ui.ctx().pixels_per_point();
            let (pw, ph) = (((w * scale) as i32 / 2) * 2, ((h * scale) as i32 / 2) * 2);
            let ppu = ph as f32 * 0.74;
            let mut wear = app::wearing(&self.s);
            if let Some(i) = self.try_on.and_then(catalog::get) {
                wear.retain(|w| catalog::ITEMS.iter().find(|q| q.mesh == w.0).is_none_or(|q| catalog::slot(q.id) != catalog::slot(i.id)));
                wear.push((i.mesh, catalog::COLOURS[1].1));
            }
            let mut s = Scene::default();
            app::levi_draws(&self.body, &wear, 14, 0.0, &mut s);
            let cy = (-0.47 * cam().1 * ppu) as i32;
            let q = RECT { left: -pw / 2, right: pw / 2, top: cy - ph / 2, bottom: cy + ph / 2 };
            if let Some(r) = &mut self.r {
                if r.draw(q, ppu, &s, &self.body.solved.skin).is_ok() {
                    let img = ColorImage::from_rgba_unmultiplied([pw as usize, ph as usize], &r.read(pw as u32, ph as u32));
                    match &mut self.pic {
                        Some(t) => t.set(img, TextureOptions::LINEAR),
                        None => self.pic = Some(ui.ctx().load_texture("levi", img, TextureOptions::LINEAR)),
                    }
                }
            }
        }
        if let Some(t) = &self.pic {
            ui.painter().image(t.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        ui.ctx().request_repaint_after(Duration::from_millis(33));
    }

    // ---- pages -------------------------------------------------------------------------------------------

    fn home(&mut self, ui: &mut Ui) {
        ui.horizontal_top(|ui| {
            self.mirror(ui, (ui.available_width() * 0.46).min(430.0), 400.0);
            ui.vertical(|ui| {
                ui.label(bold("Levi", 32.0));
                let d = if self.s.doing.is_empty() { "Pottering about".into() } else { self.s.doing.clone() };
                ui.label(soft(d));
                ui.add_space(4.0);
                let n = self.s.needs;
                for (name, v) in [("Energy", n.energy), ("Tummy", n.food), ("Fun", n.fun), ("Cuddles", n.love), ("Clean", n.clean)] {
                    ui.horizontal(|ui| {
                        column(ui, 64.0, soft(name), false);
                        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width().min(260.0), 10.0), Sense::hover());
                        ui.painter().rect_filled(r, 5, Color32::from_rgb(234, 227, 213));
                        let mut f = r;
                        f.set_width(r.width() * v.clamp(0.03, 1.0));
                        ui.painter().rect_filled(f, 5, if v < 0.25 { Color32::from_rgb(206, 104, 66) } else { TAG });
                    });
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(bold(self.s.bond_name(), 15.0));
                    ui.label(soft("is how things stand between you"));
                });
                ui.horizontal_wrapped(|ui| {
                    if main_button(ui, "Come here", true).clicked() {
                        self.ask(Cmd::Come);
                    }
                    if ui.button("Go to your spot").clicked() {
                        self.ask(Cmd::Place);
                    }
                    if ui.button("Hide and seek").clicked() {
                        self.ask(Cmd::Seek);
                    }
                    if ui.button("Take his picture").clicked() {
                        self.ask(Cmd::PhotoMode);
                    }
                });
            });
        });
        ui.add_space(8.0);
        ui.label(bold("Today", 18.0));
        for g in self.s.goals.clone() {
            card().inner_margin(12).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(g.text()).color(if g.paid { SOFT } else { INK }));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if g.paid {
                            ui.label(bold("Done", 14.0).color(TAG));
                        } else {
                            ui.label(bold(g.coins.to_string(), 14.0).color(GOLD));
                            coin(ui, 8.0);
                            ui.label(soft(format!("{} of {}", g.done.min(g.need), g.need)));
                        }
                    });
                });
            });
        }
    }

    fn grid(&mut self, ui: &mut Ui, items: Vec<&'static Item>, mut each: impl FnMut(&mut House, &mut Ui, &'static Item, f32)) {
        let gap = 12.0;
        let n = ((ui.available_width() + gap) / 218.0).floor().max(2.0) as usize;
        let w = (ui.available_width() - gap * (n - 1) as f32) / n as f32;
        for row in items.chunks(n) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for i in row {
                    Frame::new().fill(CARD).corner_radius(14).stroke(Stroke::new(1.0_f32, LINE)).inner_margin(12).show(ui, |ui| {
                        ui.set_width(w - 26.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 5.0;
                            each(self, ui, i, w - 26.0);
                        });
                    });
                }
            });
        }
    }

    fn shop(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            for (c, n) in [(Cat::Toy, "Toys"), (Cat::Food, "Food"), (Cat::Home, "Big things"), (Cat::Wear, "Clothes")] {
                if ui.selectable_label(self.shelf == c, bold(n, 15.0)).clicked() {
                    self.shelf = c;
                }
            }
        });
        let month = win::clock().1;
        let mut items: Vec<_> = catalog::of(self.shelf).filter(|i| i.price > 0 || i.cat == Cat::Food).collect();
        items.sort_by_key(|i| (i.cat != Cat::Food && self.s.has(i.id) > 0, i.price));
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            self.grid(ui, items, |h, ui, i, w| {
                let mine = h.s.has(i.id);
                let price = h.s.price(i.id, month).unwrap_or(i.price);
                ui.vertical_centered(|ui| h.picture(ui, i.id, 118.0, true));
                ui.label(bold(i.name, 15.5));
                ui.allocate_ui_with_layout(vec2(w, 54.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_min_size(vec2(w, 54.0));
                    ui.add(Label::new(soft(i.blurb).size(13.0)).wrap());
                });
                ui.horizontal(|ui| {
                    if mine > 0 && i.cat != Cat::Food {
                        ui.label(soft("Already his"));
                        return;
                    }
                    coin(ui, 9.0);
                    ui.label(bold(if price == 0 { "Free".into() } else { price.to_string() }, 15.0).color(GOLD));
                    if i.cat == Cat::Food && mine > 0 {
                        ui.label(soft(format!("have {mine}")).size(13.0));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if main_button(ui, "Buy", h.s.coins >= price).on_disabled_hover_text(format!("{} more coins to go", price.saturating_sub(h.s.coins))).clicked() {
                            h.ask(Cmd::Buy(i.id.into()));
                            h.say(match i.cat {
                                Cat::Food => format!("{} is in the cupboard. Find it in the Toy box, or right-click Levi.", i.name),
                                Cat::Wear => format!("He's trying on the {}.", i.name.to_lowercase()),
                                _ => format!("{} is out on your desktop.", i.name),
                            });
                        }
                    });
                });
            });
            ui.add_space(20.0);
        });
    }

    fn toys(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(soft("Drag something out of this window onto your desktop, or press Take out."));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Put everything away").clicked() {
                    self.ask(Cmd::PutAllAway);
                }
            });
        });
        let items: Vec<_> = catalog::ITEMS.iter().filter(|i| matches!(i.cat, Cat::Toy | Cat::Food | Cat::Home) && self.s.has(i.id) > 0).collect();
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            self.grid(ui, items, |h, ui, i, _| {
                let out = i.cat != Cat::Food && h.s.out.iter().any(|o| o.id == i.id);
                let r = ui.vertical_centered(|ui| h.picture(ui, i.id, 112.0, true)).inner.on_hover_cursor(CursorIcon::Grab);
                if r.drag_started() {
                    h.ask(Cmd::TakeOut(i.id.into(), true));
                }
                ui.label(bold(i.name, 15.5));
                ui.horizontal(|ui| {
                    ui.label(soft(if i.cat == Cat::Food { format!("{} left", h.s.has(i.id)) } else if out { "Out on the desktop".into() } else { "In the box".into() }).size(13.0));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button(if out { "Put away" } else if i.cat == Cat::Food { "Give" } else { "Take out" }).clicked() {
                            h.ask(if out { Cmd::PutAway(i.id.into()) } else { Cmd::TakeOut(i.id.into(), false) });
                        }
                    });
                });
            });
            ui.add_space(20.0);
        });
    }

    fn closet(&mut self, ui: &mut Ui) {
        ui.horizontal_top(|ui| {
            let h = ui.available_height().min(560.0);
            self.mirror(ui, (ui.available_width() * 0.5).min(460.0), h);
            self.try_on = None;
            ui.vertical(|ui| ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                for i in catalog::of(Cat::Wear) {
                    let own = self.s.has(i.id) > 0;
                    let on = self.s.wearing.get(i.id).copied();
                    let resp = card().inner_margin(10).stroke(Stroke::new(if on.is_some() { 1.5 } else { 1.0 } as f32, if on.is_some() { TAG } else { LINE })).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            self.picture(ui, i.id, 54.0, true);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 5.0;
                                ui.horizontal(|ui| {
                                    ui.label(bold(i.name, 15.5));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if !own {
                                            let p = self.s.price(i.id, win::clock().1).unwrap_or(0);
                                            if ui.add_enabled(self.s.coins >= p, Button::new(format!("Buy, {p}"))).clicked() {
                                                self.ask(Cmd::Buy(i.id.into()));
                                            }
                                        } else if on.is_some() {
                                            if ui.button("Take off").clicked() {
                                                self.ask(Cmd::TakeOff(i.id.into()));
                                            }
                                        } else if ui.button("Put on").clicked() {
                                            self.ask(Cmd::Wear(i.id.into(), if i.id == "collar" { 0 } else { 1 }));
                                        }
                                    });
                                });
                                if own && matches!(i.id, "collar" | "bandana" | "bow_tie" | "sweater" | "raincoat" | "cape" | "backpack" | "party_hat") {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 5.0;
                                        for (k, (name, c)) in catalog::COLOURS.iter().enumerate() {
                                            let (r, q) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
                                            let col = Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8);
                                            ui.painter().circle(r.center(), 7.5, col, Stroke::new(1.0_f32, Color32::from_black_alpha(40)));
                                            if on == Some(k) {
                                                ui.painter().circle_stroke(r.center(), 9.0, Stroke::new(1.8_f32, INK));
                                            }
                                            if q.on_hover_text(*name).clicked() {
                                                self.ask(Cmd::Wear(i.id.into(), k));
                                            }
                                        }
                                    });
                                }
                            });
                        });
                    });
                    // hover to see it on him before buying
                    if !own && ui.rect_contains_pointer(resp.response.rect) {
                        self.try_on = Some(i.id);
                    }
                }
            }));
        });
    }

    fn tricks(&mut self, ui: &mut Ui) {
        ui.label(soft("He gets better with practice. Early on you might ask for a paw and get a bow."));
        for t in catalog::TRICKS {
            let k = self.s.tricks.get(t.id).copied().unwrap_or(0.0);
            card().inner_margin(12).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_width(ui.available_width());
                    ui.allocate_ui_with_layout(vec2(250.0, 40.0), Layout::top_down(Align::Min), |ui| {
                        ui.set_min_width(250.0);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(bold(t.name, 16.0));
                        ui.label(soft(t.blurb).size(13.0));
                    });
                    let (r, _) = ui.allocate_exact_size(vec2(170.0, 10.0), Sense::hover());
                    ui.painter().rect_filled(r, 5, Color32::from_rgb(234, 227, 213));
                    let mut f = r;
                    f.set_width(r.width() * k);
                    if k > 0.0 {
                        ui.painter().rect_filled(f, 5, TAG);
                    }
                    ui.label(soft(if k >= 1.0 { "Knows it" } else if k > 0.5 { "Nearly there" } else if k > 0.0 { "Learning" } else { "Not tried yet" }).size(13.0));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if main_button(ui, "Ask him", true).clicked() {
                            self.ask(Cmd::Trick(t.id.into()));
                        }
                    });
                });
            });
        }
        ui.horizontal(|ui| {
            if ui.button("Run the agility course").clicked() {
                self.ask(Cmd::Course);
            }
            if ui.button("Bath time").clicked() {
                self.ask(Cmd::Bath);
            }
            if let Some(b) = self.s.best_course {
                ui.label(soft(format!("Best course time: {b:.1} seconds")));
            }
        });
    }

    fn album(&mut self, ui: &mut Ui) {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            if photos::DEV {
                self.dev_album(ui);
            }
            ui.horizontal(|ui| {
                ui.label(bold("Things he's found", 18.0));
                ui.label(soft(format!("{} of 25", self.s.finds.len())));
            });
            let finds: Vec<_> = catalog::of(Cat::Find).collect();
            let n = ((ui.available_width() + 10.0) / 138.0).floor().max(3.0) as usize;
            let w = (ui.available_width() - 10.0 * (n - 1) as f32) / n as f32;
            for row in finds.chunks(n) {
                ui.horizontal_top(|ui| {
                    for i in row {
                        let got = self.s.finds.contains(i.id);
                        Frame::new().fill(CARD).corner_radius(12).stroke(Stroke::new(1.0_f32, LINE)).inner_margin(10).show(ui, |ui| {
                            ui.allocate_ui_with_layout(vec2(w - 22.0, 96.0), Layout::top_down(Align::Center), |ui| {
                                ui.set_width(w - 22.0);
                                ui.spacing_mut().item_spacing.y = 4.0;
                                let r = self.picture(ui, i.id, 70.0, got);
                                ui.label(if got { RichText::new(i.name).size(13.0) } else { soft("Not found yet").size(13.0) });
                                if got {
                                    r.on_hover_text(i.blurb);
                                }
                            });
                        });
                    }
                });
            }
            ui.add_space(14.0);
            ui.label(bold("So far", 18.0));
            let n = |s: Stat| self.s.stats.get(&s).copied().unwrap_or(0);
            ui.label(soft(format!("{} fetches, {} mid-air catches, {} good pets, {} things eaten, {} tricks, {} holes dug, {} naps.", n(Stat::Fetch), n(Stat::Catch), n(Stat::Pet), n(Stat::Eat), n(Stat::Trick), n(Stat::Dig), n(Stat::Nap))));
            ui.add_space(20.0);
        });
    }

    /// Only while developing: what he can bring, and the folder it comes from.
    fn dev_album(&mut self, ui: &mut Ui) {
        if self.rx.is_none() {
            let (tx, rx) = channel();
            std::thread::spawn(move || {
                for p in photos::list().into_iter().take(18) {
                    if photos::load(&p, 260).is_ok_and(|i| tx.send(i).is_err()) {
                        break;
                    }
                }
            });
            self.rx = Some(rx);
            self.snaps.clear();
            self.photo_count = photos::list().len();
        }
        while let Some(Ok(i)) = self.rx.as_ref().map(|r| r.try_recv()) {
            let img = ColorImage::from_rgba_unmultiplied([i.w as usize, i.h as usize], &i.rgba);
            self.snaps.push(ui.ctx().load_texture("photo", img, TextureOptions::LINEAR));
        }
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(bold("Dev: the album", 16.0));
                ui.label(soft(format!("{} photos in the folder", self.photo_count)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if main_button(ui, "Open folder", true).clicked() {
                        win::open(&photos::folder());
                    }
                    if ui.button("Look again").clicked() {
                        self.rx = None;
                    }
                    if ui.button("Bring one now").clicked() {
                        self.ask(Cmd::PhotoNow);
                    }
                });
            });
            ui.horizontal_wrapped(|ui| {
                for t in &self.snaps {
                    let z = t.size_vec2();
                    ui.add(Image::new((t.id(), z * (86.0 / z.y))).corner_radius(8));
                }
            });
        });
        ui.add_space(8.0);
    }

    fn settings(&mut self, ui: &mut Ui) {
        let was = self.s.settings.clone();
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.label(bold("What's he like?", 18.0));
            let gap = 12.0;
            let w = (ui.available_width() - gap * 3.0) / 4.0;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (i, m) in MOODS.iter().enumerate() {
                    let on = mood(&self.s.settings) == Some(i);
                    let (r, q) = ui.allocate_exact_size(vec2(w, w * 0.92 + 58.0), Sense::click());
                    let p = ui.painter();
                    p.rect(r, 14, CARD, Stroke::new(if on { 2.5_f32 } else { 1.0 }, if on { TAG } else if q.hovered() { TAN } else { LINE }), StrokeKind::Inside);
                    let pic = Rect::from_min_size(r.min + vec2(5.0, 5.0), vec2(w - 10.0, w * 0.92 - 10.0));
                    p.rect_filled(pic, 10, m.2);
                    if let Some(t) = self.moods.get(i) {
                        let k = pic.height() * if q.hovered() { 1.0 } else { 0.93 };
                        p.image(t.id(), Rect::from_center_size(pic.center(), Vec2::splat(k)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                    }
                    p.text(pos2(r.center().x, pic.bottom() + 20.0), Align2::CENTER_CENTER, m.0, FontId::new(15.5, FontFamily::Name("bold".into())), INK);
                    p.text(pos2(r.center().x, pic.bottom() + 40.0), Align2::CENTER_CENTER, m.1, FontId::proportional(12.5), SOFT);
                    if q.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        let s = &mut self.s.settings;
                        [s.energy, s.mischief, s.cling, s.greed, s.brave] = m.3;
                    }
                }
            });
            ui.add_space(10.0);
            ui.columns(2, |c| {
                let ui = &mut c[0];
                card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(bold("How big?", 17.0));
                    self.sizes(ui);
                });
                let ui = &mut c[1];
                card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(bold("How loud?", 17.0));
                    self.louds(ui);
                });
            });
            ui.add_space(6.0);
            let s = &mut self.s.settings;
            switch(ui, &mut s.calm, "Calm mode", "He keeps to the bottom of the screen and leaves your cursor alone.");
            let on = &mut s.quiet;
            switch(ui, on, "Sleep at night", "He naps from ten at night until eight in the morning.");
            switch(ui, &mut s.autostart, "There when you start up", "Levi's waiting for you when the computer turns on.");
            ui.add_space(2.0);
            let more = ui.add(Button::new(soft(if self.more { "Fewer options" } else { "A few more options" })).fill(Color32::TRANSPARENT).stroke(Stroke::NONE));
            if more.clicked() {
                self.more = !self.more;
            }
            if self.more {
                let s = &mut self.s.settings;
                switch(ui, &mut s.hide_fullscreen, "Hide for films and games", "He slips away whenever something fills the screen.");
                switch(ui, &mut s.presents, "Bring me things", "Now and then he turns up with a toy, or something odd he found.");
                switch(ui, &mut s.thief, "Cursor thief", "Once in a while he grabs your pointer and runs. Shake it to get it back.");
                switch(ui, &mut s.smooth, "Extra smooth", "Turn this off to save a little battery.");
                card().inner_margin(Margin::symmetric(16, 12)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(bold("Levi's birthday", 15.5));
                        const M: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let (mut m, mut d) = s.birthday.unwrap_or((0, 1));
                            let b = (m, d);
                            if m > 0 {
                                ui.add(DragValue::new(&mut d).range(1..=31));
                            }
                            ComboBox::from_id_salt("month").selected_text(if m == 0 { "Pick a month" } else { M[(m as usize - 1).min(11)] }).show_ui(ui, |ui| {
                                for (i, n) in M.iter().enumerate() {
                                    ui.selectable_value(&mut m, i as u32 + 1, *n);
                                }
                            });
                            if (m, d) != b {
                                s.birthday = Some((m, d));
                            }
                        });
                    });
                });
            }
            ui.add_space(4.0);
            ui.label(soft(if cfg!(windows) { "Want him out of the way right now? Press Ctrl+Alt+L, or drag him to the bottom of the screen." } else { "Want him out of the way right now? Press Control+Option+L, or drag him to the bottom of the screen." }).size(13.0));
            ui.add_space(20.0);
        });
        let s = &self.s.settings;
        if *s != was {
            self.edited = Some(Instant::now());
        }
        // send once the slider settles
        if self.edited.is_some_and(|t| t.elapsed() > Duration::from_millis(180)) && !ui.input(|i| i.pointer.any_down()) {
            self.edited = None;
            self.ask(Cmd::Settings(self.s.settings.clone()));
        }
    }
}

impl eframe::App for House {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.refresh();
        // a few pictures at a time, so the window opens straight away
        if let Some(r) = &mut self.r {
            if self.tab == Tab::Settings && self.moods.len() < MOODS.len() {
                if let Some(img) = mood_picture(r, self.moods.len()) {
                    self.moods.push(ctx.load_texture("mood", img, TextureOptions::LINEAR));
                }
                ctx.request_repaint();
            }
            for _ in 0..4 {
                let Some(i) = self.todo.pop() else { break };
                if let Some(img) = thumb(r, i) {
                    self.thumbs.insert(i.id, ctx.load_texture(i.id, img, TextureOptions::LINEAR));
                }
            }
            if !self.todo.is_empty() {
                ctx.request_repaint();
            } else if self.tab != Tab::Home && self.tab != Tab::Closet {
                r.trim(|_| false);
            }
        }
        SidePanel::left("tabs").exact_width(168.0).resizable(false).frame(Frame::new().fill(Color32::from_rgb(238, 231, 217)).inner_margin(14)).show_separator_line(false).show(ctx, |ui| {
            ui.add_space(4.0);
            ui.label(bold("Levi's House", 20.0));
            ui.add_space(8.0);
            Frame::new().fill(CARD).corner_radius(12).inner_margin(10).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_width(ui.available_width());
                    coin(ui, 11.0);
                    ui.label(bold(self.s.coins.to_string(), 20.0).color(GOLD));
                });
            }).response.on_hover_text("Play with him to earn coins. There's no real money anywhere in here.");
            ui.add_space(8.0);
            ui.spacing_mut().item_spacing.y = 4.0;
            for (t, n) in TABS {
                let on = self.tab == t;
                let b = Button::new(if on { bold(n, 15.5).color(Color32::WHITE) } else { RichText::new(n).size(15.5) }).fill(if on { TAG } else { Color32::TRANSPARENT }).stroke(Stroke::NONE).min_size(vec2(140.0, 34.0));
                if ui.add(b).clicked() {
                    self.tab = t;
                }
            }
        });
        CentralPanel::default().frame(Frame::new().fill(BG).inner_margin(Margin { left: 22, right: 16, top: 18, bottom: 8 })).show(ctx, |ui| {
            if self.tab != Tab::Home {
                ui.label(bold(TABS.iter().find(|t| t.0 == self.tab).unwrap().1, 25.0));
            }
            match self.tab {
                Tab::Home => {
                    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.home(ui));
                }
                Tab::Shop => self.shop(ui),
                Tab::Toys => self.toys(ui),
                Tab::Closet => self.closet(ui),
                Tab::Tricks => {
                    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.tricks(ui));
                }
                Tab::Album => self.album(ui),
                Tab::Settings => self.settings(ui),
            }
        });
        if let Some((s, t)) = &self.toast {
            if t.elapsed() > Duration::from_secs(4) {
                self.toast = None;
            } else {
                Area::new("toast".into()).anchor(Align2::CENTER_BOTTOM, vec2(84.0, -18.0)).show(ctx, |ui| {
                    Frame::new().fill(INK).corner_radius(12).inner_margin(Margin::symmetric(16, 10)).show(ui, |ui| ui.label(RichText::new(s).color(Color32::WHITE)));
                });
            }
        }
        ctx.request_repaint_after(Duration::from_millis(300));
    }
}
