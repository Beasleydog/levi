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

#[path = "salon.rs"]
mod salon;
#[path = "bye.rs"]
pub mod bye;

use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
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
    Levi,
    Toys,
    Closet,
    Salon,
    Shop,
    Album,
    Kills,
    Settings,
}
const TABS: [(Tab, &str); 8] = [(Tab::Levi, "Levi"), (Tab::Toys, "Toy box"), (Tab::Closet, "Closet"), (Tab::Salon, "Salon"), (Tab::Shop, "Shop"), (Tab::Album, "Album"), (Tab::Kills, "Kills"), (Tab::Settings, "Settings")];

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
    studio: Option<Studio>,
    todo: Vec<&'static Item>,
    toast: Option<(String, Instant)>,
    try_on: Option<&'static str>,
    snaps: Vec<TextureHandle>,
    /// pictures of what he's caught, by file name; None if one's missing
    shots: HashMap<String, Option<TextureHandle>>,
    /// the one being looked at, counting from the oldest
    big: Option<usize>,
    rx: Option<Receiver<photos::Picture>>,
    photo_count: usize,
    edited: Option<Instant>,
    woke: Instant,
    moods: Vec<TextureHandle>,
    more: bool,
    /// what Levi last told us: see app::LINK
    link: u32,
    polled: Instant,
    /// where the box is, last we told him
    told: Option<([i32; 4], Instant)>,
    /// just moved in or out, before he's had time to say so
    moved: HashMap<&'static str, (bool, Instant)>,
    /// the outfit being looked at
    pick: Option<&'static str>,
    aside: bool,
    /// which shelf of the closet
    place: &'static str,
    tall: f32,
    /// going to or from your hand: where the hand was
    fly: HashMap<&'static str, Pos2>,
    hand_at: Pos2,
    salon: Option<salon::Salon>,
    /// how his hair was when we last looked
    combed: Instant,
    len: Vec<u8>,
}

const SKY: Color32 = Color32::from_rgb(214, 233, 241);
const DIM: Color32 = Color32::from_rgb(243, 237, 225);
const WOOD: Color32 = Color32::from_rgb(196, 141, 86);
const WOOD_DARK: Color32 = Color32::from_rgb(158, 104, 58);
const FULL: Rect = Rect { min: Pos2::ZERO, max: Pos2 { x: 1.0, y: 1.0 } };

pub fn run() {
    let arg = std::env::args().skip_while(|a| a != "--tab").nth(1).unwrap_or_default();
    let tab = TABS.iter().find(|t| t.1.eq_ignore_ascii_case(&arg)).map_or(Tab::Levi, |t| t.0);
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
    let opts = eframe::NativeOptions { viewport: view, wgpu_options: gpu(), ..Default::default() };
    let _ = eframe::run_native("Levi's House", opts, Box::new(move |cc| {
        style(&cc.egui_ctx);
        win::at_home();
        Ok(Box::new(House::new(tab, aside)))
    }));
}
fn gpu() -> eframe::egui_wgpu::WgpuConfiguration {
    let mut gpu = eframe::egui_wgpu::WgpuConfiguration::default();
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(n) = &mut gpu.wgpu_setup {
        n.instance_descriptor.backends = if cfg!(windows) { wgpu::Backends::DX12 } else { wgpu::Backends::METAL };
        n.power_preference = wgpu::PowerPreference::LowPower;
    }
    gpu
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
        // a good look at the thing itself: from behind for wings and tails, down low for shoes
        let place = catalog::slot(i.id);
        let (pose, yaw) = match place {
            "body" => (rig::STAND, 0.85),
            "back" => (rig::STAND, 2.35),
            "tail" => (rig::STAND, 2.6),
            "feet" => (rig::STAND, 0.6),
            "eyes" => (rig::SIT, 0.35),
            _ => (rig::SIT, 0.55),
        };
        let b = posed(pose, yaw);
        let tint = catalog::COLOURS[catalog::dye(i.id).unwrap_or(1)].1;
        app::levi_draws(&b, &[(i.mesh, tint)], 12, 0.0, &mut s);
        let (ppu, c, k) = match place {
            "body" => (195.0, V3::new(0.0, 0.52, 0.0), 128.0),
            "back" => (195.0, V3::new(0.0, 0.62, 0.0), 128.0),
            "feet" => (330.0, V3::new(0.0, 0.17, 0.0), 118.0),
            "tail" => (360.0, b.joint(rig::b::TAIL[1]) + V3::Y * 0.03, 118.0),
            "neck" | "collar" => (285.0, b.joint(rig::b::HEAD) - V3::Y * 0.10, 118.0),
            _ => (285.0, b.joint(rig::b::HEAD) + V3::Y * if place == "head" { 0.08 } else { 0.0 }, 118.0),
        };
        let (x, y) = (c.x * ppu, (c.z * cam().0 - c.y * cam().1) * ppu);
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

/// One line of settings: what it is on the left, one control on the right.
/// Gives back the whole line and the space for the control.
fn line(ui: &mut Ui, title: &str, what: &str) -> (Response, Rect) {
    let (r, q) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::click());
    let p = ui.painter();
    if q.hovered() {
        p.rect_filled(r.expand2(vec2(8.0, 0.0)), 10, Color32::from_rgb(250, 246, 238));
    }
    p.text(r.left_center() - vec2(0.0, 9.0), Align2::LEFT_CENTER, title, FontId::new(15.5, FontFamily::Name("bold".into())), INK);
    p.text(r.left_center() + vec2(0.0, 11.0), Align2::LEFT_CENTER, what, FontId::proportional(13.0), SOFT);
    (q, Rect::from_min_max(pos2(r.right() - 250.0, r.top()), r.max))
}
fn switch(ui: &mut Ui, on: &mut bool, title: &str, what: &str) {
    let (q, r) = line(ui, title, what);
    if q.clone().on_hover_cursor(CursorIcon::PointingHand).clicked() {
        *on = !*on;
    }
    let t = ui.ctx().animate_bool(q.id, *on);
    let k = Rect::from_center_size(r.right_center() - vec2(23.0, 0.0), vec2(46.0, 26.0));
    let p = ui.painter();
    p.rect_filled(k, 13, Color32::from_rgb(214, 204, 188).lerp_to_gamma(TAG, t));
    p.circle_filled(pos2(lerp(k.left() + 13.0..=k.right() - 13.0, t), k.center().y), 10.0, Color32::WHITE);
}
fn hour(h: f32) -> String {
    let m = (h * 60.0).round() as u32 % 1440;
    let (a, b) = (m / 60, m % 60);
    let (n, half) = (if a % 12 == 0 { 12 } else { a % 12 }, if a < 12 { "am" } else { "pm" });
    if b == 0 { format!("{n} {half}") } else { format!("{n}:{b:02} {half}") }
}
/// Noon to noon, with his bedtime as a dark stretch you can pull at either end.
fn night(ui: &mut Ui, from: &mut f32, to: &mut f32) {
    let (all, _) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::hover());
    let r = Rect::from_min_size(all.min + vec2(0.0, 4.0), vec2(all.width(), 26.0));
    let p = ui.painter().clone();
    p.rect_filled(r, 13, Color32::from_rgb(250, 228, 170));
    let x = |h: f32| r.left() + 13.0 + (r.width() - 26.0) * ((h + 12.0).rem_euclid(24.0) / 24.0);
    let (a, b) = (x(*from), x(*to));
    let navy = Color32::from_rgb(58, 66, 110);
    p.rect_filled(Rect::from_min_max(pos2(a - 13.0, r.top()), pos2(b + 13.0, r.bottom())), 13, navy);
    for (i, k) in [0.22f32, 0.4, 0.63, 0.8].into_iter().enumerate() {
        if b - a > 90.0 {
            p.circle_filled(pos2(lerp(a..=b, k), r.center().y + [-4.0, 5.0, -5.0, 3.0][i]), 1.4, Color32::from_rgb(255, 240, 190));
        }
    }
    for (i, h) in [from, to].into_iter().enumerate() {
        let c = pos2(if i == 0 { a } else { b }, r.center().y);
        let q = ui.interact(Rect::from_center_size(c, Vec2::splat(34.0)), ui.id().with(("bed", i)), Sense::drag()).on_hover_cursor(CursorIcon::ResizeHorizontal);
        p.circle(c, if q.hovered() || q.dragged() { 12.0 } else { 10.5 }, Color32::WHITE, Stroke::new(1.0_f32, navy));
        if let (true, Some(m)) = (q.dragged(), q.interact_pointer_pos()) {
            let k = ((m.x - r.left() - 13.0) / (r.width() - 26.0)).clamp(0.0, 1.0);
            // evenings on the left handle, mornings on the right, so they never cross
            let v = if i == 0 { k.clamp(0.0, 0.5 - 1.0 / 48.0) } else { k.clamp(0.5, 1.0 - 1.0 / 48.0) };
            *h = ((v * 48.0).round() / 2.0 + 12.0) % 24.0;
        }
        p.text(pos2(c.x.clamp(all.left() + 24.0, all.right() - 24.0), r.bottom() + 13.0), Align2::CENTER_CENTER, hour(*h), FontId::proportional(13.0), INK);
    }
}
fn paw(p: &Painter, c: Pos2, r: f32, col: Color32) {
    p.add(Shape::ellipse_filled(c + vec2(0.0, r * 0.3), vec2(r * 0.55, r * 0.45), col));
    for (x, y) in [(-0.72f32, -0.2f32), (-0.27, -0.62), (0.27, -0.62), (0.72, -0.2)] {
        p.add(Shape::ellipse_filled(c + vec2(x, y) * r, vec2(r * 0.2, r * 0.27), col));
    }
}
/// 2026-12-24 -> 24 Dec 2026
fn date(d: &str) -> String {
    const M: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let f: Vec<usize> = d.split('-').filter_map(|x| x.parse().ok()).collect();
    match f[..] {
        [y, m, d] if (1..=12).contains(&m) => format!("{d} {} {y}", M[m - 1]),
        _ => d.into(),
    }
}
fn bone(p: &Painter, c: Pos2) {
    let col = Color32::from_rgb(134, 125, 118);
    let d = vec2(0.80, -0.60);
    p.line_segment([c - d * 8.0, c + d * 8.0], Stroke::new(5.0_f32, col));
    for e in [-1.0, 1.0f32] {
        for s in [-1.0, 1.0f32] {
            p.circle_filled(c + d * 9.0 * e + vec2(-d.y, d.x) * 3.6 * s, 4.0, col);
        }
    }
}
fn gear(p: &Painter, c: Pos2, r: f32, col: Color32, hole: Color32) {
    for k in 0..8 {
        let d = Vec2::angled(k as f32 * std::f32::consts::FRAC_PI_4);
        p.line_segment([c + d * r * 0.5, c + d * r], Stroke::new(r * 0.42, col));
    }
    p.circle_filled(c, r * 0.74, col);
    p.circle_filled(c, r * 0.32, hole);
}
/// The open wooden box everything lives in.
fn wooden_box(p: &Painter, r: Rect, lit: f32) {
    p.rect_filled(r.translate(vec2(0.0, 3.0)), 18, Color32::from_black_alpha(26));
    p.rect_filled(r, 18, WOOD.lerp_to_gamma(TAG, lit * 0.8));
    p.rect_stroke(r.shrink(2.5), 16, Stroke::new(1.5_f32, Color32::from_white_alpha(70)), StrokeKind::Inside);
    let mut inner = r.shrink(12.0);
    inner.max.y -= 34.0;
    p.rect_filled(inner, 10, Color32::from_rgb(252, 245, 230).lerp_to_gamma(SKY, lit));
    let q = p.with_clip_rect(inner.shrink(2.0).intersect(p.clip_rect()));
    let faint = Color32::from_rgba_unmultiplied(196, 141, 86, 30);
    let (cols, rows) = ((inner.width() / 84.0) as i32 + 1, (inner.height() / 62.0) as i32 + 1);
    for y in 0..rows {
        for x in 0..cols {
            paw(&q, inner.min + vec2(30.0 + x as f32 * 84.0 + if y % 2 == 1 { 42.0 } else { 0.0 }, 32.0 + y as f32 * 62.0), 9.0, faint);
        }
    }
    p.rect_stroke(inner, 10, Stroke::new(2.0_f32, Color32::from_black_alpha(34)), StrokeKind::Inside);
    for x in [r.left() + 22.0, r.right() - 22.0] {
        p.circle_filled(pos2(x, r.bottom() - 23.0), 3.5, WOOD_DARK);
    }
}

/// Takes the pictures of everything he owns on its own thread, and packs up when there's nothing left.
struct Studio {
    ask: Sender<&'static Item>,
    done: Receiver<(&'static str, Option<ColorImage>)>,
    out: usize,
}
impl Studio {
    fn open(ctx: Context) -> Studio {
        let (ask, todo) = channel::<&'static Item>();
        let (tell, done) = channel();
        let _ = std::thread::Builder::new().name("studio".into()).spawn(move || {
            let Ok(mut r) = Renderer::new() else { return };
            // clothes are easier to see on short hair
            r.hair(&vec![crate::hair::CUT; r.lib().points()]);
            for i in todo {
                let img = thumb(&mut r, i);
                if tell.send((i.id, img)).is_err() {
                    return;
                }
                ctx.request_repaint();
            }
        });
        Studio { ask, done, out: 0 }
    }
}

impl House {
    fn new(tab: Tab, aside: bool) -> House {
        House { tab, shelf: Cat::Toy, s: Save::load(), seen: None, look: Instant::now(), r: Renderer::new().ok(), body: posed(rig::SIT, 0.35), turn: 0.35, drag_turn: 0.0, pic: None, drawn: Instant::now(), thumbs: HashMap::new(), studio: None, todo: {
            // the pictures down the side first
            let first = |i: &&Item| matches!(i.id, "old_soccer_ball" | "santa_hat" | "find_photo_cat");
            catalog::ITEMS.iter().rev().filter(|i| !first(i)).chain(catalog::ITEMS.iter().filter(first)).collect()
        }, toast: None, try_on: None, snaps: vec![], shots: HashMap::new(), big: None, rx: None, photo_count: 0, edited: None, woke: Instant::now(), moods: vec![], more: photos::DEV && std::env::var_os("LEVI_MORE").is_some(), link: 0, polled: Instant::now(), told: None, moved: HashMap::new(), pick: None, aside, place: "head", tall: 1.0, fly: HashMap::new(), hand_at: Pos2::ZERO, salon: None, len: vec![], combed: Instant::now().checked_sub(Duration::from_secs(9999)).unwrap_or_else(Instant::now) }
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
        if self.look.elapsed() < Duration::from_millis(120) || self.edited.is_some() {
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
            let mut wear = app::wearing(&self.s);
            if let Some(i) = self.try_on.and_then(catalog::get) {
                wear.retain(|w| catalog::ITEMS.iter().find(|q| q.mesh == w.0).is_none_or(|q| catalog::slot(q.id) != catalog::slot(i.id)));
                wear.push((i.mesh, catalog::COLOURS[catalog::dye(i.id).unwrap_or(1)].1));
            }
            // room for whatever's on his head
            let hat = wear.iter().any(|w| catalog::ITEMS.iter().any(|i| i.mesh == w.0 && i.cat == Cat::Wear && catalog::slot(i.id) == "head"));
            self.tall += (hat as u8 as f32 - self.tall) * (dt * 8.0).min(1.0);
            let ppu = ph as f32 * (0.69 - 0.09 * self.tall);
            let mut s = Scene::default();
            app::levi_draws(&self.body, &wear, 14, 0.0, &mut s);
            let cy = (-(0.47 + 0.10 * self.tall) * cam().1 * ppu) as i32;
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

    fn levi(&mut self, ui: &mut Ui) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 24.0;
            self.mirror(ui, (ui.available_width() * 0.46).min(430.0), 420.0);
            ui.vertical(|ui| {
                ui.add_space(4.0);
                ui.label(bold("Levi", 32.0));
                let d = if self.s.doing.is_empty() { "Pottering about".into() } else { self.s.doing.clone() };
                ui.label(soft(d));
                ui.add_space(10.0);
                let n = self.s.needs;
                for (name, v) in [("Energy", n.energy), ("Tummy", n.food), ("Fun", n.fun), ("Cuddles", n.love), ("Clean", n.clean)] {
                    ui.horizontal(|ui| {
                        column(ui, 64.0, soft(name), false);
                        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 10.0), Sense::hover());
                        ui.painter().rect_filled(r, 5, Color32::from_rgb(234, 227, 213));
                        let mut f = r;
                        f.set_width(r.width() * v.clamp(0.03, 1.0));
                        ui.painter().rect_filled(f, 5, if v < 0.25 { Color32::from_rgb(206, 104, 66) } else { TAG });
                    });
                }
                ui.add_space(12.0);
                ui.label(bold("Do something together", 16.0));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                    for (name, c) in [("Come here", Cmd::Come), ("Hide and seek", Cmd::Seek), ("Agility course", Cmd::Course), ("Bath time", Cmd::Bath), ("Take his picture", Cmd::PhotoMode), ("Go to your spot", Cmd::Place), ("Peek over the edge", Cmd::Peek)] {
                        if ui.button(name).clicked() {
                            self.ask(c);
                        }
                    }
                });
            });
        });
        ui.add_space(12.0);
        ui.columns(2, |c| {
            let ui = &mut c[0];
            ui.label(bold("Ask for a trick", 16.0));
            ui.label(soft("The bar fills as he learns.").size(13.0));
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                for t in catalog::TRICKS {
                    let k = self.s.tricks.get(t.id).copied().unwrap_or(0.0).clamp(0.0, 1.0);
                    let q = ui.add(Button::new(t.name).min_size(vec2(0.0, 38.0))).on_hover_text(t.blurb);
                    let r = Rect::from_min_max(pos2(q.rect.left() + 12.0, q.rect.bottom() - 8.0), pos2(q.rect.right() - 12.0, q.rect.bottom() - 5.0));
                    ui.painter().rect_filled(r, 2, LINE);
                    ui.painter().rect_filled(Rect::from_min_size(r.min, vec2(r.width() * k, r.height())), 2, TAG);
                    if q.clicked() {
                        self.ask(Cmd::Trick(t.id.into()));
                    }
                }
            });
            let ui = &mut c[1];
            ui.label(bold("Today", 16.0));
            ui.label(soft("Three little things, for coins.").size(13.0));
            for g in self.s.goals.clone() {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                    let p = ui.painter();
                    if g.paid {
                        p.circle_filled(r.center(), 9.0, TAG);
                        p.add(Shape::line(vec![r.center() + vec2(-4.0, 0.0), r.center() + vec2(-1.0, 3.5), r.center() + vec2(4.5, -3.5)], Stroke::new(2.0_f32, Color32::WHITE)));
                    } else {
                        p.circle_stroke(r.center(), 8.5, Stroke::new(1.5_f32, TAN));
                    }
                    ui.label(RichText::new(g.text()).color(if g.paid { SOFT } else { INK }));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if !g.paid {
                            ui.label(bold(g.coins.to_string(), 14.0).color(GOLD));
                            coin(ui, 8.0);
                            ui.label(soft(format!("{} of {}", g.done.min(g.need), g.need)));
                        }
                    });
                });
            }
        });
        ui.add_space(16.0);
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
        if self.shelf == Cat::Wear {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                self.places(ui);
            });
        }
        let month = win::clock().1;
        let mut items: Vec<_> = catalog::of(self.shelf).filter(|i| (i.price > 0 || i.cat == Cat::Food) && (i.cat != Cat::Wear || self.on_shelf(i))).collect();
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
                                Cat::Food => format!("{} is yours. It's on the shelf in the Toy box.", i.name),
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

    /// Is it out on the desktop?
    fn is_out(&self, i: &Item) -> bool {
        match self.moved.get(i.id) {
            Some((out, t)) if t.elapsed() < Duration::from_millis(900) => *out,
            _ => self.s.out.iter().any(|o| o.id == i.id),
        }
    }
    /// What's in your hand out on the desktop, and whether it's over the box.
    fn hand(&self) -> Option<(&'static Item, bool)> {
        let k = self.link & (app::OVER - 1);
        catalog::ITEMS.get((k as usize).checked_sub(1)?).map(|i| (i, self.link & app::OVER != 0))
    }
    fn take(&mut self, i: &'static Item, held: bool) {
        if i.cat == Cat::Food {
            // one fewer straight away
            if let Some(n) = self.s.owned.get_mut(i.id) {
                *n = n.saturating_sub(1);
            }
        } else {
            self.moved.insert(i.id, (true, Instant::now()));
        }
        self.ask(Cmd::TakeOut(i.id.into(), held));
    }

    fn toys(&mut self, ui: &mut Ui) {
        let things: Vec<&'static Item> = [Cat::Toy, Cat::Home].into_iter().flat_map(catalog::of).filter(|i| self.s.has(i.id) > 0).collect();
        let hand = self.hand();
        let over = hand.filter(|h| h.1).map(|h| h.0);
        ui.horizontal(|ui| {
            ui.label(bold("Toy box", 25.0));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let any = things.iter().any(|i| self.is_out(i));
                if ui.add_enabled(any, Button::new("Tidy up")).on_hover_text("Everything back in the box").clicked() {
                    for i in things.iter() {
                        self.moved.insert(i.id, (false, Instant::now()));
                    }
                    self.ask(Cmd::PutAllAway);
                }
            });
        });
        ui.label(soft("Pull a toy out onto your desktop. When you're done, drop it back in."));
        ui.add_space(4.0);

        let shelf = 112.0;
        let (area, _) = ui.allocate_exact_size(ui.available_size() - vec2(6.0, 8.0), Sense::hover());
        let bx = Rect::from_min_max(area.min, pos2(area.right(), area.bottom() - shelf - 14.0));
        let lit = ui.ctx().animate_bool_with_time(Id::new("box lit"), over.is_some(), 0.12);
        let p = ui.painter().clone();
        wooden_box(&p, bx, lit);
        let inner = Rect::from_min_max(bx.min + vec2(20.0, 18.0), bx.max - vec2(20.0, 50.0));
        // as big as will fit without scrolling
        let n = things.len().max(1);
        let cols = (3..=14).max_by(|a, b| {
            let z = |c: usize| (inner.width() / c as f32).min(inner.height() / n.div_ceil(c) as f32);
            z(*a).total_cmp(&z(*b)).then(b.cmp(a))
        }).unwrap_or(6);
        let rows = n.div_ceil(cols);
        let cell = vec2(inner.width() / cols as f32, (inner.height() / rows as f32).min(170.0));
        let z = (cell.x.min(cell.y) - 10.0).min(132.0);
        let top = inner.center().y - cell.y * rows as f32 / 2.0;
        let mut plate: Option<String> = None;
        for (k, i) in things.iter().copied().enumerate() {
            let in_row = if k / cols == rows - 1 { n - cols * (rows - 1) } else { cols };
            let left = inner.center().x - cell.x * in_row as f32 / 2.0;
            let c = pos2(left + (k % cols) as f32 * cell.x + cell.x / 2.0, top + (k / cols) as f32 * cell.y + cell.y / 2.0);
            let r = Rect::from_center_size(c, Vec2::splat(z));
            let out = self.is_out(i) || hand.is_some_and(|h| h.0.id == i.id);
            let q = ui.interact(r, Id::new(("toy", i.id)), Sense::click_and_drag());
            let t = ui.ctx().animate_bool_with_time(q.id.with("in"), !out, 0.22);
            let up = ui.ctx().animate_bool_with_time(q.id.with("up"), q.hovered() && hand.is_none(), 0.10);
            if let Some(tex) = self.thumbs.get(i.id) {
                // it shrinks into your hand on the way out, and flies home from it on the way in
                let hand_at = self.fly.get(i.id).copied().unwrap_or(c);
                let e = 1.0 - (1.0 - t).powi(3);
                if t < 1.0 {
                    // its place, kept for it
                    p.image(tex.id(), Rect::from_center_size(c, Vec2::splat(z * 0.9)), FULL, Color32::from_rgba_unmultiplied(120, 90, 60, 42 + (up * 40.0) as u8));
                }
                if t > 0.0 {
                    let size = lerp(0.3..=0.93, e) * (1.0 + 0.10 * (t * std::f32::consts::PI).sin() + up * 0.07);
                    p.image(tex.id(), Rect::from_center_size(hand_at.lerp(c, e) - vec2(0.0, up * 4.0), Vec2::splat(z * size)), FULL, Color32::WHITE.gamma_multiply(if out { t } else { (t * 3.0).min(1.0) }));
                } else {
                    self.fly.remove(i.id);
                }
            }
            if over.is_some_and(|o| o.id == i.id) {
                p.rect(r.expand(3.0), 14, Color32::from_white_alpha(130), Stroke::new(2.0_f32, TAG), StrokeKind::Inside);
                plate = Some(format!("Let go to put the {} away", i.name.trim_start_matches("The ").trim_start_matches("Your ")));
            }
            if q.hovered() && hand.is_none() {
                plate = Some(if out { format!("{} is out. Click to bring it back", i.name) } else { format!("{}. Pull it out, or click", i.name) });
            }
            let q = q.on_hover_cursor(if out { CursorIcon::PointingHand } else { CursorIcon::Grab });
            if q.drag_started_by(PointerButton::Primary) {
                if let Some(m) = ui.ctx().pointer_interact_pos() {
                    self.fly.insert(i.id, m);
                }
                self.take(i, true);
            } else if q.clicked() {
                self.fly.remove(i.id);
                if out {
                    self.moved.insert(i.id, (false, Instant::now()));
                    self.ask(Cmd::PutAway(i.id.into()));
                } else {
                    self.take(i, false);
                }
            }
        }
        // the plate on the front says whose it is, or what you're pointing at
        let c = pos2(bx.center().x, bx.bottom() - 23.0);
        let g = p.layout_no_wrap(plate.clone().unwrap_or_else(|| "LEVI".into()), FontId::new(if plate.is_some() { 14.5 } else { 16.0 }, FontFamily::Name("bold".into())), INK);
        p.rect(Rect::from_center_size(c, g.size() + vec2(34.0, 9.0)), 8, Color32::from_rgb(250, 232, 196), Stroke::new(1.0_f32, WOOD_DARK), StrokeKind::Inside);
        p.galley(c - g.size() / 2.0, g, INK);

        // the treat shelf
        let sh = Rect::from_min_max(pos2(area.left(), area.bottom() - shelf), area.max);
        p.rect_filled(sh, 14, CARD);
        p.rect_filled(Rect::from_min_max(pos2(sh.left(), sh.bottom() - 12.0), sh.max), CornerRadius { nw: 0, ne: 0, sw: 14, se: 14 }, WOOD);
        let foods: Vec<&'static Item> = catalog::of(Cat::Food).filter(|i| self.s.has(i.id) > 0).collect();
        if foods.is_empty() {
            p.text(sh.center() - vec2(0.0, 18.0), Align2::CENTER_CENTER, "The treat shelf is empty.", FontId::proportional(15.0), SOFT);
            if ui.put(Rect::from_center_size(sh.center() + vec2(0.0, 14.0), vec2(150.0, 30.0)), Button::new("Get some treats")).clicked() {
                self.tab = Tab::Shop;
                self.shelf = Cat::Food;
            }
        }
        let w = ((sh.width() - 24.0) / foods.len().max(1) as f32).min(92.0);
        for (k, i) in foods.into_iter().enumerate() {
            let c = pos2(sh.left() + 12.0 + w * (k as f32 + 0.5), sh.center().y - 6.0);
            let q = ui.interact(Rect::from_center_size(c, vec2(w, 90.0)), Id::new(("treat", i.id)), Sense::click_and_drag());
            let up = ui.ctx().animate_bool_with_time(q.id.with("up"), q.hovered() && hand.is_none(), 0.10);
            let z = (w - 10.0).min(68.0) * (1.0 + up * 0.08);
            if let Some(t) = self.thumbs.get(i.id) {
                p.image(t.id(), Rect::from_center_size(c - vec2(0.0, up * 4.0), Vec2::splat(z)), FULL, Color32::WHITE);
            }
            let b = c + vec2(w.min(76.0) * 0.36, -28.0);
            p.circle_filled(b, 11.0, TAG);
            p.text(b, Align2::CENTER_CENTER, self.s.has(i.id).to_string(), FontId::new(12.5, FontFamily::Name("bold".into())), Color32::WHITE);
            let q = q.on_hover_cursor(CursorIcon::Grab).on_hover_text(format!("{}. Hold it out to him, or click to put it down", i.name));
            if q.drag_started_by(PointerButton::Primary) {
                self.take(i, true);
            } else if q.clicked() {
                self.take(i, false);
            }
        }
    }

    /// Pictures get taken off to one side, so the window never waits for them.
    fn pictures(&mut self, ctx: &Context) {
        if let Some(s) = &mut self.studio {
            loop {
                match s.done.try_recv() {
                    Ok((id, img)) => {
                        s.out -= 1;
                        if let Some(img) = img {
                            self.thumbs.insert(id, ctx.load_texture(id, img, TextureOptions::LINEAR));
                        }
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        // it couldn't open: no use asking again
                        self.studio = None;
                        self.todo.clear();
                        return;
                    }
                }
            }
        }
        // only a couple ahead, so changing shelves changes what comes next
        while self.studio.as_ref().is_none_or(|s| s.out < 3) {
            let Some(i) = self.next_picture() else { break };
            let s = self.studio.get_or_insert_with(|| Studio::open(ctx.clone()));
            s.out += 1;
            let _ = s.ask.send(i);
        }
        if self.studio.as_ref().is_some_and(|s| s.out == 0) {
            self.studio = None;
        }
    }

    /// The next thing to take a picture of. Clothes wait until you go and look at them.
    fn next_picture(&mut self) -> Option<&'static Item> {
        let clothes = self.tab == Tab::Closet || self.tab == Tab::Shop && self.shelf == Cat::Wear;
        let k = if clothes {
            // the shelf you're looking at first
            self.todo.iter().rposition(|i| i.cat == Cat::Wear && self.on_shelf(i)).or(self.todo.len().checked_sub(1))
        } else {
            self.todo.iter().rposition(|i| i.cat != Cat::Wear || i.id == "santa_hat")
        }?;
        Some(self.todo.remove(k))
    }

    /// Hats, glasses, neck... The closet and the shop share these.
    fn places(&mut self, ui: &mut Ui) {
        for (id, name) in catalog::PLACES {
            let g = ui.painter().layout_no_wrap(name.into(), FontId::new(14.5, FontFamily::Name("bold".into())), INK);
            let (r, q) = ui.allocate_exact_size(vec2(g.size().x + 26.0, 32.0), Sense::click());
            let on = self.place == id;
            ui.painter().rect_filled(r, 16, if on { TAG } else if q.hovered() { Color32::from_rgb(226, 216, 197) } else { Color32::from_rgb(236, 229, 214) });
            ui.painter().galley_with_override_text_color(r.center() - g.size() / 2.0, g, if on { Color32::WHITE } else { INK });
            if q.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                self.place = id;
            }
        }
    }
    fn on_shelf(&self, i: &Item) -> bool {
        let p = catalog::slot(i.id);
        (if p == "collar" { "neck" } else { p }) == self.place
    }
    /// Something new from what he owns.
    fn surprise(&mut self) {
        let mut n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as usize);
        let mut roll = |k: usize| {
            n = n.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (n >> 33) % k
        };
        for (place, _) in catalog::PLACES {
            let own: Vec<_> = catalog::of(Cat::Wear).filter(|i| catalog::slot(i.id) == place && self.s.has(i.id) > 0).collect();
            let was: Vec<String> = self.s.wearing.keys().filter(|k| catalog::slot(k) == place).cloned().collect();
            for w in was {
                self.s.wearing.remove(&w);
                self.ask(Cmd::TakeOff(w));
            }
            // not everything at once, or he's just a pile of laundry
            if !own.is_empty() && roll(10) < 6 {
                let i = own[roll(own.len())];
                let c = if catalog::dye(i.id).is_some() { roll(catalog::COLOURS.len()) } else { 1 };
                self.s.wearing.insert(i.id.into(), c);
                self.ask(Cmd::Wear(i.id.into(), c));
            }
        }
        self.pick = None;
    }

    fn closet(&mut self, ui: &mut Ui) {
        let month = win::clock().1;
        ui.horizontal(|ui| {
            ui.label(bold("Closet", 25.0));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Surprise me").on_hover_text("Something from what he owns").clicked() {
                    self.surprise();
                }
                let some = self.s.wearing.keys().any(|k| k != "collar");
                if ui.add_enabled(some, Button::new("All off")).clicked() {
                    for k in self.s.wearing.keys().filter(|k| *k != "collar").cloned().collect::<Vec<_>>() {
                        self.s.wearing.remove(&k);
                        self.ask(Cmd::TakeOff(k));
                    }
                    self.pick = None;
                }
            });
        });
        let before = self.place;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 7.0;
            self.places(ui);
        });
        if self.place != before {
            self.pick = None;
            // he turns to show you where it goes
            self.turn = match self.place { "back" => 2.5, "tail" => 2.75, "body" => 0.8, _ => 0.4 };
        }
        ui.add_space(4.0);
        let pick = self.pick.and_then(catalog::get);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 20.0;
            let h = ui.available_height() - 8.0;
            let w = (ui.available_width() * 0.5).min(460.0);
            let glass = ui.vertical(|ui| {
                let r = Rect::from_min_size(ui.cursor().min, vec2(w, h - 74.0));
                self.mirror(ui, w, h - 74.0);
                // about the thing you last clicked
                ui.allocate_ui_with_layout(vec2(w, 56.0), Layout::left_to_right(Align::Center), |ui| {
                    ui.set_min_size(vec2(w, 56.0));
                    let Some(i) = pick else { return };
                    if self.s.has(i.id) == 0 {
                        let cost = self.s.price(i.id, month).unwrap_or(0);
                        ui.label(bold(i.name, 16.0));
                        coin(ui, 9.0);
                        ui.label(bold(cost.to_string(), 15.0).color(GOLD));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if self.s.coins >= cost {
                                if main_button(ui, "Buy it", true).clicked() {
                                    self.ask(Cmd::Buy(i.id.into()));
                                }
                            } else {
                                ui.label(soft(format!("{} more coins to go", cost - self.s.coins)));
                            }
                        });
                    } else if catalog::dye(i.id).is_some() {
                        ui.spacing_mut().item_spacing.x = 7.0;
                        let on = self.s.wearing.get(i.id).copied();
                        for (k, (name, c)) in catalog::COLOURS.iter().enumerate() {
                            let (r, q) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
                            let col = Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8);
                            ui.painter().circle(r.center(), if q.hovered() { 13.0 } else { 11.5 }, col, Stroke::new(1.0_f32, Color32::from_black_alpha(40)));
                            if on == Some(k) {
                                ui.painter().circle_stroke(r.center(), 14.5, Stroke::new(2.0_f32, INK));
                            }
                            if q.on_hover_text(*name).clicked() {
                                self.s.wearing.insert(i.id.into(), k);
                                self.ask(Cmd::Wear(i.id.into(), k));
                            }
                        }
                    } else {
                        ui.label(bold(i.name, 16.0));
                        ui.label(soft(i.blurb));
                    }
                });
                r
            }).inner;
            // something he doesn't own yet goes on in the mirror only
            self.try_on = pick.filter(|i| self.s.has(i.id) == 0).map(|i| i.id);
            ui.vertical(|ui| ScrollArea::vertical().id_salt(self.place).auto_shrink(false).show(ui, |ui| {
                let mut all: Vec<&'static Item> = catalog::of(Cat::Wear).filter(|i| self.on_shelf(i)).collect();
                all.sort_by_key(|i| (self.s.has(i.id) == 0, i.price));
                let gap = 10.0;
                let z = (ui.available_width() - 6.0 - gap * 2.0) / 3.0;
                ui.spacing_mut().item_spacing = Vec2::splat(gap);
                for row in all.chunks(3) {
                    ui.horizontal(|ui| for i in row.iter().copied() {
                        let own = self.s.has(i.id) > 0;
                        let on = self.s.wearing.contains_key(i.id);
                        let (r, q) = ui.allocate_exact_size(vec2(z, z + 24.0), Sense::click_and_drag());
                        let p = ui.painter();
                        p.rect(r, 14, if on { SKY } else if q.hovered() { DIM } else { CARD }, if on || self.pick == Some(i.id) { Stroke::new(2.0_f32, TAG) } else { Stroke::new(1.0_f32, LINE) }, StrokeKind::Inside);
                        let c = pos2(r.center().x, r.top() + z / 2.0 + 2.0);
                        if let Some(t) = self.thumbs.get(i.id) {
                            p.image(t.id(), Rect::from_center_size(c, Vec2::splat(z - 22.0)), FULL, if own { Color32::WHITE } else { Color32::from_white_alpha(215) });
                        }
                        let foot = pos2(r.center().x, r.bottom() - 15.0);
                        if own {
                            p.text(foot, Align2::CENTER_CENTER, i.name, FontId::proportional(13.0), INK);
                        } else {
                            p.text(foot + vec2(8.0, 0.0), Align2::CENTER_CENTER, self.s.price(i.id, month).unwrap_or(0).to_string(), FontId::new(14.0, FontFamily::Name("bold".into())), GOLD);
                            p.circle_filled(foot - vec2(12.0, 0.0), 6.5, Color32::from_rgb(249, 200, 74));
                        }
                        if on {
                            let k = r.right_top() + vec2(-16.0, 16.0);
                            p.circle_filled(k, 10.0, TAG);
                            p.add(Shape::line(vec![k + vec2(-4.0, 0.0), k + vec2(-1.0, 3.5), k + vec2(4.5, -3.5)], Stroke::new(2.0_f32, Color32::WHITE)));
                        }
                        let hold = ui.ctx().pointer_interact_pos();
                        if let (true, Some(m), Some(t)) = (q.dragged(), hold, self.thumbs.get(i.id)) {
                            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                            ui.ctx().layer_painter(LayerId::new(Order::Tooltip, Id::new("carry"))).image(t.id(), Rect::from_center_size(m, Vec2::splat(96.0)), FULL, Color32::from_white_alpha(235));
                        }
                        let dropped = q.drag_stopped() && hold.is_some_and(|m| glass.contains(m));
                        let q = if own { q } else { q.on_hover_text(i.name) };
                        let clicked = q.on_hover_cursor(CursorIcon::PointingHand).clicked();
                        if clicked || dropped {
                            if on && clicked {
                                self.s.wearing.remove(i.id);
                                self.pick = None;
                                self.ask(Cmd::TakeOff(i.id.into()));
                            } else {
                                self.pick = Some(i.id);
                                if own && !on {
                                    let c = catalog::dye(i.id).unwrap_or(1);
                                    self.s.wearing.retain(|k, _| catalog::slot(k) != catalog::slot(i.id));
                                    self.s.wearing.insert(i.id.into(), c);
                                    self.ask(Cmd::Wear(i.id.into(), c));
                                }
                            }
                        }
                    });
                }
                ui.add_space(10.0);
            }));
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

    /// Everything he's caught, newest first.
    fn kills(&mut self, ui: &mut Ui) {
        // a few pictures at a time
        let want: Vec<String> = self.s.kills.iter().rev().map(|k| k.pic.clone()).filter(|p| !self.shots.contains_key(p)).take(4).collect();
        for f in &want {
            let pic = photos::load(&photos::Src::File(save::kills().join(f)), 520).ok();
            let t = pic.map(|p| ui.ctx().load_texture(f.as_str(), ColorImage::from_rgba_unmultiplied([p.w as usize, p.h as usize], &p.rgba), TextureOptions::LINEAR));
            self.shots.insert(f.clone(), t);
        }
        if !want.is_empty() {
            ui.ctx().request_repaint();
        }
        let n = self.s.kills.len();
        if let Some(i) = self.big.filter(|i| *i < n) {
            return self.kill(ui, i);
        }
        ui.horizontal(|ui| {
            ui.label(bold("Kills", 25.0));
            ui.add_space(4.0);
            let mut by: Vec<(usize, &str)> = crate::wild::KINDS.iter().map(|k| (self.s.kills.iter().filter(|x| x.id == k.id).count(), k.name)).filter(|x| x.0 > 0).collect();
            by.sort_by(|a, b| b.0.cmp(&a.0));
            ui.label(soft(by.iter().map(|(n, name)| format!("{name} {n}")).collect::<Vec<_>>().join("   ")));
        });
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let gap = 12.0;
            let cols = ((ui.available_width() + gap - 10.0) / 222.0).floor().max(2.0) as usize;
            let w = (ui.available_width() - 10.0 - gap * (cols - 1) as f32) / cols as f32;
            let h = w * 0.8 + 34.0;
            let rows = n.div_ceil(cols);
            let (all, _) = ui.allocate_exact_size(vec2(w * cols as f32 + gap * (cols - 1) as f32, rows as f32 * (h + gap)), Sense::hover());
            for k in 0..n {
                let i = n - 1 - k;
                let r = Rect::from_min_size(all.min + vec2((k % cols) as f32 * (w + gap), (k / cols) as f32 * (h + gap)), vec2(w, h));
                if !ui.is_rect_visible(r) {
                    continue;
                }
                let kill = &self.s.kills[i];
                let q = ui.interact(r, Id::new(("kill", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                let p = ui.painter();
                let r = if q.hovered() { r.translate(vec2(0.0, -2.0)) } else { r };
                p.rect_filled(r, 12, CARD);
                p.rect_stroke(r, 12, Stroke::new(1.0_f32, if q.hovered() { TAN } else { LINE }), StrokeKind::Inside);
                let pic = Rect::from_min_size(r.min + vec2(6.0, 6.0), vec2(w - 12.0, w * 0.8 - 10.0));
                if let Some(Some(t)) = self.shots.get(&kill.pic) {
                    Image::new((t.id(), t.size_vec2())).corner_radius(8).paint_at(ui, pic);
                } else {
                    p.rect_filled(pic, 8, DIM);
                }
                let p = ui.painter();
                let base = r.left_bottom() + vec2(10.0, -16.0);
                p.text(base, Align2::LEFT_CENTER, crate::wild::get(&kill.id).map_or("Something", |k| k.name), FontId::new(15.0, FontFamily::Name("bold".into())), INK);
                p.text(r.right_bottom() + vec2(-10.0, -16.0), Align2::RIGHT_CENTER, date(&kill.day), FontId::proportional(13.0), SOFT);
                if q.clicked() {
                    self.big = Some(i);
                }
            }
        });
    }
    /// One of them, as big as it goes.
    fn kill(&mut self, ui: &mut Ui, i: usize) {
        let k = self.s.kills[i].clone();
        let n = self.s.kills.len();
        let mut to = Some(i);
        ui.horizontal(|ui| {
            if ui.button("Back").clicked() {
                to = None;
            }
            ui.add_space(6.0);
            ui.label(bold(crate::wild::get(&k.id).map_or("Something", |k| k.name), 25.0));
            ui.label(soft(format!("{} at {}:{:02}", date(&k.day), k.at / 60, k.at % 60)));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(8.0);
                if ui.add_enabled(i > 0, Button::new("Older")).clicked() {
                    to = Some(i - 1);
                }
                if ui.add_enabled(i + 1 < n, Button::new("Newer")).clicked() {
                    to = Some(i + 1);
                }
            });
        });
        let room = ui.available_size() - vec2(10.0, 10.0);
        let w = room.x.min(room.y * 1.25);
        let (r, q) = ui.allocate_exact_size(vec2(room.x, w * 0.8), Sense::click());
        if let Some(Some(t)) = self.shots.get(&k.pic) {
            Image::new((t.id(), t.size_vec2())).corner_radius(14).paint_at(ui, Rect::from_center_size(r.center(), vec2(w, w * 0.8)));
        } else {
            ui.painter().text(r.center(), Align2::CENTER_CENTER, "The picture's missing", FontId::proportional(15.0), SOFT);
        }
        ui.input(|k| {
            if k.key_pressed(Key::Escape) {
                to = None;
            }
            if k.key_pressed(Key::ArrowRight) && i > 0 {
                to = Some(i - 1);
            }
            if k.key_pressed(Key::ArrowLeft) && i + 1 < n {
                to = Some(i + 1);
            }
        });
        if q.clicked() {
            to = None;
        }
        self.big = to;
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

    /// A little desktop with him on it, as big as he'll be. Pull him bigger or smaller.
    fn stage(&mut self, ui: &mut Ui) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 262.0), Sense::hover());
        let m = mood(&self.s.settings);
        let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        p.rect_filled(r, 16, m.map_or(MOODS[1].2, |m| MOODS[m].2));
        let floor = r.bottom() - 26.0;
        // a window and a taskbar, for scale
        let win = Rect::from_min_max(pos2(r.left() + 34.0, r.top() + 54.0), pos2(r.left() + 290.0, floor - 30.0));
        p.rect_filled(win.translate(vec2(0.0, 3.0)), 9, Color32::from_black_alpha(18));
        p.rect_filled(win, 9, Color32::from_white_alpha(215));
        for k in 0..3 {
            p.circle_filled(win.left_top() + vec2(14.0 + k as f32 * 12.0, 13.0), 3.5, Color32::from_black_alpha(36));
        }
        for (k, w) in [0.62f32, 0.84, 0.74, 0.5].into_iter().enumerate() {
            p.rect_filled(Rect::from_min_size(win.left_top() + vec2(16.0, 36.0 + k as f32 * 20.0), vec2((win.width() - 32.0) * w, 8.0)), 4, Color32::from_black_alpha(20));
        }
        p.rect_filled(Rect::from_min_max(pos2(r.left(), floor), r.max), CornerRadius { nw: 0, ne: 0, sw: 16, se: 16 }, Color32::from_white_alpha(170));
        for k in 0..5 {
            p.rect_filled(Rect::from_center_size(pos2(r.center().x + (k as f32 - 2.0) * 24.0, (floor + r.bottom()) / 2.0), Vec2::splat(12.0)), 4, Color32::from_black_alpha(34));
        }
        let size = &mut self.s.settings.size;
        let z = *size * 0.70;
        let c = pos2(r.left() + r.width() * 0.62, floor + 6.0 - z / 2.0);
        let him = Rect::from_center_size(c, Vec2::splat(z));
        if let Some(t) = self.moods.get(m.unwrap_or(1)) {
            p.image(t.id(), him, FULL, Color32::WHITE);
        }
        let knob = him.center() + vec2(z * 0.36, -z * 0.44);
        let q = ui.interact(him.union(Rect::from_center_size(knob, Vec2::splat(34.0))), Id::new("size"), Sense::drag()).on_hover_cursor(CursorIcon::ResizeNeSw);
        if q.dragged() {
            let d = q.drag_delta();
            *size = (*size + (d.x - d.y) * 0.75).clamp(90.0, 290.0);
        }
        let hot = q.hovered() || q.dragged();
        p.circle(knob, if hot { 14.0 } else { 12.5 }, TAG, Stroke::new(2.0_f32, Color32::WHITE));
        let a = vec2(4.6, -4.6);
        p.line_segment([knob - a, knob + a], Stroke::new(2.0_f32, Color32::WHITE));
        for s in [1.0f32, -1.0] {
            p.line_segment([knob + a * s, knob + a * s - vec2(5.0 * s, 0.0)], Stroke::new(2.0_f32, Color32::WHITE));
            p.line_segment([knob + a * s, knob + a * s + vec2(0.0, 5.0 * s)], Stroke::new(2.0_f32, Color32::WHITE));
        }
        p.text(r.left_top() + vec2(34.0, 27.0), Align2::LEFT_CENTER, "Pull him bigger or smaller", FontId::new(16.0, FontFamily::Name("bold".into())), INK);
        let name = match *size { v if v < 122.0 => "Pocket sized", v if v < 180.0 => "Just right", v if v < 245.0 => "Big", _ => "Huge" };
        p.text(r.right_top() + vec2(-24.0, 27.0), Align2::RIGHT_CENTER, name, FontId::proportional(14.0), SOFT);
    }

    fn settings(&mut self, ui: &mut Ui) {
        let was = self.s.settings.clone();
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.set_max_width((ui.available_width() - 10.0).min(860.0));
            self.stage(ui);
            // who he is: one strip, one choice
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::hover());
            ui.painter().rect_filled(r, 14, Color32::from_rgb(236, 229, 214));
            let w = (r.width() - 8.0) / 4.0;
            let now = mood(&self.s.settings);
            for (i, m) in MOODS.iter().enumerate() {
                let k = Rect::from_min_size(r.min + vec2(4.0 + w * i as f32, 4.0), vec2(w, 50.0));
                let q = ui.interact(k, Id::new(("mood", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                let on = now == Some(i);
                let p = ui.painter();
                if on || q.hovered() {
                    p.rect_filled(k, 11, if on { CARD } else { Color32::from_white_alpha(90) });
                }
                if on {
                    p.rect_stroke(k, 11, Stroke::new(2.0_f32, TAG), StrokeKind::Inside);
                }
                p.text(k.center() - vec2(0.0, 9.0), Align2::CENTER_CENTER, m.0, FontId::new(15.0, FontFamily::Name("bold".into())), INK);
                p.text(k.center() + vec2(0.0, 10.0), Align2::CENTER_CENTER, m.1, FontId::proportional(12.5), SOFT);
                if q.clicked() {
                    let s = &mut self.s.settings;
                    [s.energy, s.mischief, s.cling, s.greed, s.brave] = m.3;
                }
            }
            ui.add_space(4.0);
            Frame::new().fill(CARD).corner_radius(16).inner_margin(Margin::symmetric(20, 8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 2.0;
                let s = &mut self.s.settings;
                // sound: slide it, or click the speaker to hush him
                let (q, r) = line(ui, "Sound", "Paws, squeaks and splashes");
                let bar = Rect::from_center_size(r.right_center() - vec2(95.0, 0.0), vec2(190.0, 30.0));
                let d = ui.interact(bar.expand2(vec2(6.0, 4.0)), q.id.with("bar"), Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
                if let Some(m) = d.interact_pointer_pos() {
                    s.sound = ((m.x - bar.left() - 10.0) / (bar.width() - 20.0)).clamp(0.0, 1.0);
                }
                let p = ui.painter();
                let track = Rect::from_center_size(bar.center(), vec2(bar.width(), 8.0));
                let x = bar.left() + 10.0 + (bar.width() - 20.0) * s.sound;
                p.rect_filled(track, 4, Color32::from_rgb(226, 217, 201));
                p.rect_filled(Rect::from_min_max(track.min, pos2(x, track.bottom())), 4, TAG);
                p.circle(pos2(x, bar.center().y), 11.0, Color32::WHITE, Stroke::new(1.5_f32, TAG));
                let c = pos2(bar.left() - 30.0, bar.center().y);
                let spk = ui.interact(Rect::from_center_size(c, Vec2::splat(34.0)), q.id.with("hush"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                if spk.clicked() {
                    s.sound = if s.sound > 0.02 { 0.0 } else { 0.5 };
                }
                let ink = if s.sound > 0.02 { TAG } else { Color32::from_rgb(150, 141, 133) };
                let c = c - vec2(4.0, 0.0);
                p.rect_filled(Rect::from_center_size(c - vec2(5.0, 0.0), vec2(6.0, 8.0)), 1, ink);
                p.add(Shape::convex_polygon(vec![c + vec2(-3.0, -4.0), c + vec2(3.0, -9.0), c + vec2(3.0, 9.0), c + vec2(-3.0, 4.0)], ink, Stroke::NONE));
                if s.sound > 0.02 {
                    for k in 0..if s.sound > 0.6 { 2 } else { 1 } {
                        p.add(Shape::line((-5..=5).map(|a| c + vec2(3.0, 0.0) + Vec2::angled(a as f32 * 0.15) * (5.5 + 4.5 * k as f32)).collect(), Stroke::new(1.8_f32, ink)));
                    }
                } else {
                    p.line_segment([c + vec2(-10.0, -10.0), c + vec2(9.0, 10.0)], Stroke::new(2.0_f32, ink));
                }
                switch(ui, &mut s.barks, "Barking", "Turn it off and he does everything else but bark");
                switch(ui, &mut s.calm, "Keep out of my way", "He stays along the bottom and leaves your cursor alone");
                let what = if s.quiet { format!("Asleep from {} to {}", hour(s.quiet_from), hour(s.quiet_to)) } else { "He sleeps when he feels like it".into() };
                switch(ui, &mut s.quiet, "Bedtime", &what);
                if s.quiet {
                    night(ui, &mut s.quiet_from, &mut s.quiet_to);
                }
                switch(ui, &mut s.autostart, "There when you start up", "Waiting for you when the computer turns on");
                if self.more {
                    switch(ui, &mut s.wild, "Wild animals", "Now and then one wanders in, and he hunts it. There is cartoon blood");
                    let v = match crate::update::build() { 0 => "This copy was built by hand, so it doesn't update".to_string(), n => format!("New versions install by themselves. You have version {n}") };
                    switch(ui, &mut s.updates, "Updates", &v);
                    switch(ui, &mut s.presents, "Bring me things", "Toys, and odd things he's found");
                    switch(ui, &mut s.hide_fullscreen, "Hide for films and games", "He slips away when something fills the screen");
                    switch(ui, &mut s.thief, "Cursor thief", "Now and then he runs off with your pointer. Shake it to get it back");
                    let mut save = !s.smooth;
                    switch(ui, &mut save, "Save battery", "He moves a little less smoothly");
                    s.smooth = !save;
                    let (_, r) = line(ui, "His birthday", "There will be cake");
                    const M: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
                    ui.allocate_new_ui(UiBuilder::new().max_rect(r).layout(Layout::right_to_left(Align::Center)), |ui| {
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
                    let (_, r) = line(ui, "Uninstall Levi", "Takes him and his things off this computer");
                    ui.allocate_new_ui(UiBuilder::new().max_rect(r).layout(Layout::right_to_left(Align::Center)), |ui| {
                        if ui.button("Uninstall").clicked() {
                            bye::ask();
                            // he asks in a window of his own
                            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                        }
                    });
                }
                ui.vertical_centered(|ui| {
                    if ui.add(Button::new(RichText::new(if self.more { "Show less" } else { "Show more" }).color(TAG)).frame(false)).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        self.more = !self.more;
                    }
                });
            });
            ui.add_space(4.0);
            ui.label(soft(if cfg!(windows) { "Need him gone this second? Ctrl+Alt+L sends him to his spot." } else { "Need him gone this second? Control+Option+L sends him to his spot." }).size(13.0));
            ui.add_space(16.0);
        });
        if self.s.settings != was {
            self.edited = Some(Instant::now());
        }
        // send once you let go
        if self.edited.is_some_and(|t| t.elapsed() > Duration::from_millis(120)) && !ui.input(|i| i.pointer.any_down()) {
            self.edited = None;
            self.ask(Cmd::Settings(self.s.settings.clone()));
        }
    }

    /// Keep in step with the desktop: tell Levi where the box is, and hear what's in your hand.
    fn link(&mut self, ctx: &Context, area: Rect) {
        if self.polled.elapsed() < Duration::from_millis(40) {
            return;
        }
        self.polled = Instant::now();
        let new = win::peek();
        if new >> 11 != self.link >> 11 {
            self.seen = None;
            self.look = Instant::now().checked_sub(Duration::from_secs(1)).unwrap_or_else(Instant::now);
        }
        if let (Some((i, true)), true) = (self.hand(), new & app::OVER == 0) {
            // it was over the box, and now it isn't in your hand: it went in
            if new & (app::OVER - 1) == 0 && new >> 11 != self.link >> 11 {
                self.moved.insert(i.id, (false, Instant::now()));
                self.fly.insert(i.id, self.hand_at);
            }
        }
        self.link = new;
        // bring something to any page and the box comes to you
        if self.hand().is_some_and(|(i, over)| over && matches!(i.cat, Cat::Toy | Cat::Home | Cat::Food)) {
            self.tab = Tab::Toys;
        }
        let (origin, gone) = ctx.input(|i| (i.viewport().inner_rect, i.viewport().minimized == Some(true)));
        let k = win::house_scale(ctx.pixels_per_point());
        let r = match origin {
            Some(o) if !gone => {
                let c = win::cursor();
                self.hand_at = pos2(c.0 as f32 / k, c.1 as f32 / k) - o.min.to_vec2();
                let a = area.translate(o.min.to_vec2());
                [a.left(), a.top(), a.right(), a.bottom()].map(|v| (v * k).round() as i32)
            }
            _ => [0; 4],
        };
        if self.told.is_none_or(|(was, t)| was != r || t.elapsed() > Duration::from_secs(3)) {
            self.told = win::send(&Cmd::Box(r, std::process::id())).then(|| (r, Instant::now()));
        }
    }
}

impl eframe::App for House {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        let t = Instant::now();
        self.update_in(ctx);
        if photos::DEV && std::env::var_os("LEVI_TRACE").is_some() {
            eprintln!("frame {:.1} {}", t.elapsed().as_secs_f32() * 1000.0, self.thumbs.len());
        }
    }
}

impl House {
    fn update_in(&mut self, ctx: &Context) {
        self.refresh();
        if self.salon.is_some() && self.tab != Tab::Salon {
            self.leave_salon();
            self.combed = Instant::now().checked_sub(Duration::from_secs(9999)).unwrap_or(self.combed);
            self.turn = 0.35;
        }
        self.pictures(ctx);
        if let Some(r) = &mut self.r {
            if self.moods.len() < MOODS.len() {
                if let Some(img) = mood_picture(r, self.moods.len()) {
                    self.moods.push(ctx.load_texture("mood", img, TextureOptions::LINEAR));
                }
                ctx.request_repaint();
            }
            if self.salon.is_none() && self.combed.elapsed() > Duration::from_secs(600) {
                self.len = crate::hair::Hair::load(r.lib().points()).len;
                r.hair(&self.len);
                self.combed = Instant::now();
            } else if !matches!(self.tab, Tab::Levi | Tab::Closet | Tab::Salon) {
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
                // nobody mentions it until there's been one
                if t == Tab::Kills && self.s.kills.is_empty() {
                    continue;
                }
                let (r, q) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
                let on = self.tab == t;
                let p = ui.painter();
                if on || q.hovered() {
                    p.rect_filled(r, 12, if on { CARD } else { Color32::from_white_alpha(90) });
                }
                let c = r.left_center() + vec2(25.0, 0.0);
                let pic = match t {
                    Tab::Levi => self.moods.get(1),
                    Tab::Toys => self.thumbs.get("old_soccer_ball"),
                    Tab::Closet => self.thumbs.get("santa_hat"),
                    Tab::Album => self.thumbs.get("find_photo_cat"),
                    _ => None,
                };
                match t {
                    Tab::Settings => gear(p, c, 11.5, Color32::from_rgb(134, 125, 118), if on { CARD } else { Color32::from_rgb(238, 231, 217) }),
                    Tab::Salon => salon::icon(p, c),
                    Tab::Kills => bone(p, c),
                    Tab::Shop => {
                        p.circle_filled(c, 12.0, Color32::from_rgb(214, 152, 32));
                        p.circle_filled(c - vec2(0.0, 0.8), 10.0, Color32::from_rgb(249, 200, 74));
                        paw(p, c, 6.5, Color32::from_rgb(214, 152, 32));
                    }
                    _ => if let Some(t) = pic {
                        p.image(t.id(), Rect::from_center_size(c, Vec2::splat(34.0)), FULL, Color32::WHITE);
                    },
                }
                let f = if on { FontId::new(15.5, FontFamily::Name("bold".into())) } else { FontId::proportional(15.5) };
                p.text(r.left_center() + vec2(50.0, 0.0), Align2::LEFT_CENTER, n, f, if on { TAG } else { INK });
                if q.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    self.tab = t;
                }
            }
        });
        let area = CentralPanel::default().frame(Frame::new().fill(BG).inner_margin(Margin { left: 24, right: 14, top: 18, bottom: 8 })).show(ctx, |ui| {
            if matches!(self.tab, Tab::Shop | Tab::Album) {
                ui.label(bold(TABS.iter().find(|t| t.0 == self.tab).unwrap().1, 25.0));
            }
            match self.tab {
                Tab::Levi => {
                    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.levi(ui));
                }
                Tab::Toys => self.toys(ui),
                Tab::Closet => self.closet(ui),
                Tab::Salon => self.salon(ui),
                Tab::Shop => self.shop(ui),
                Tab::Album => self.album(ui),
                Tab::Kills => self.kills(ui),
                Tab::Settings => self.settings(ui),
            }
        }).response.rect;
        if !self.aside {
            self.link(ctx, area);
        }
        if let Some((s, t)) = &self.toast {
            if t.elapsed() > Duration::from_secs(4) {
                self.toast = None;
            } else {
                Area::new("toast".into()).anchor(Align2::CENTER_BOTTOM, vec2(84.0, -18.0)).show(ctx, |ui| {
                    Frame::new().fill(INK).corner_radius(12).inner_margin(Margin::symmetric(16, 10)).show(ui, |ui| ui.label(RichText::new(s).color(Color32::WHITE)));
                });
            }
        }
        // quick while something's being carried, lazy the rest of the time
        let busy = win::button_down() || self.link & (app::OVER - 1) != 0;
        ctx.request_repaint_after(Duration::from_millis(if busy { 30 } else { 150 }));
    }
}
