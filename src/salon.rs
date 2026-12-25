//! The salon: scissors, clippers, a comb, and Levi not quite standing still.
//! There's no undo. If you slip, it has to grow back.

use super::*;
use crate::hair::{self, Hair};
use crate::sound::{Player, Snd};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tool {
    Scissors,
    Razor,
    Comb,
}
use Tool::*;
const TOOLS: [(Tool, &str, &str); 3] = [
    (Scissors, "Scissors", "Trims a bit"),
    (Razor, "Razor", "Down to the skin"),
    (Comb, "Comb", "Evens it out"),
];
impl Tool {
    /// How far round the cursor it reaches, as a share of a metre-long dog.
    fn reach(self) -> f32 {
        match self {
            Scissors => 0.060,
            Razor => 0.046,
            Comb => 0.075,
        }
    }
}

/// One point of his coat.
struct Point {
    at: V3,
    up: V3,
    bone: [u8; 4],
    share: [f32; 4],
    hairy: bool,
}
/// A bit of hair on its way to the floor.
struct Bit {
    at: Pos2,
    v: Vec2,
    rot: f32,
    spin: f32,
    size: f32,
    floor: f32,
}

pub struct Salon {
    pub hair: Hair,
    coat: Vec<Point>,
    /// where each point is on the stage this frame: across, down, towards you
    now: Vec<(V3, V3)>,
    tool: Option<Tool>,
    bits: Vec<Bit>,
    cutting: bool,
    turning: bool,
    last: Option<V3>,
    snip: f32,
    snipped: Instant,
    told: Instant,
    seed: u32,
    snd: Player,
    pub shorn: bool,
    was: f32,
    /// how he's holding himself, and when he'll next shuffle about
    fidget: (f32, f32),
    still: Instant,
    wait: f32,
}

impl Salon {
    pub fn new(r: &Renderer) -> Salon {
        let lib = r.lib();
        let coat: Vec<Point> = lib.bytes("levi").map(|(v, _)| v.chunks_exact(32).map(|b| {
            let f = |k: usize| f32::from_le_bytes(b[k * 4..k * 4 + 4].try_into().unwrap());
            Point { at: V3::new(f(0), f(1), f(2)), up: V3::new(b[12] as i8 as f32, b[13] as i8 as f32, b[14] as i8 as f32).normalize_or_zero(), bone: [b[24], b[25], b[26], b[27]], share: [b[28], b[29], b[30], b[31]].map(|w| w as f32 / 255.0), hairy: b[20] > 12 }
        }).collect()).unwrap_or_default();
        let hair = Hair::load(coat.len());
        let was = hair.mean();
        Salon { hair, coat, now: vec![], tool: None, bits: vec![], cutting: false, turning: false, last: None, snip: 0.0, snipped: Instant::now(), told: Instant::now(), seed: 7, snd: Player::new(), shorn: false, was, fidget: (0.0, 0.0), still: Instant::now(), wait: 4.0 }
    }
    fn rnd(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16_777_216.0
    }
    fn pose(&mut self, b: &Body) {
        let m = b.model();
        let bones: Vec<Mat4> = b.solved.skin.iter().map(|k| m * *k).collect();
        self.now.clear();
        self.now.extend(self.coat.iter().map(|p| {
            let (mut at, mut up) = (V3::ZERO, V3::ZERO);
            for k in 0..4 {
                if p.share[k] > 0.0 {
                    let m = &bones[p.bone[k] as usize];
                    at += m.transform_point3(p.at) * p.share[k];
                    up += m.transform_vector3(p.up) * p.share[k];
                }
            }
            (at, up)
        }));
    }
    /// What's under the cursor: `m` is where it points, in metres on the stage.
    fn find(&self, m: V2) -> Option<V3> {
        let (s, c) = cam();
        let eye = V3::new(0.0, s, c);
        let mut best: Option<(f32, V3)> = None;
        for (i, (at, up)) in self.now.iter().enumerate() {
            if !self.coat[i].hairy || up.dot(eye) < 0.0 {
                continue;
            }
            let tip = *at + *up * (self.hair.len[i] as f32 / 255.0 * 0.05);
            let d = V2::new(tip.x, tip.z * s - tip.y * c).distance(m);
            // nearest to you, and nearest to the cursor
            let score = tip.dot(eye) - d * 1.5;
            if d < 0.045 && best.is_none_or(|b| score > b.0) {
                best = Some((score, *at));
            }
        }
        best.map(|b| b.1)
    }
    /// Use the tool on one spot. Gives back how much hair came off (or grew), in whole dogs.
    fn work(&mut self, tool: Tool, c: V3, k: f32) -> f32 {
        let r = tool.reach();
        let near: Vec<(usize, f32)> = self.now.iter().enumerate().filter(|(i, _)| self.coat[*i].hairy).filter_map(|(i, n)| {
            let d = n.0.distance(c) / r;
            (d < 1.0).then_some((i, d))
        }).collect();
        let mean = near.iter().map(|n| self.hair.len[n.0] as f32).sum::<f32>() / near.len().max(1) as f32;
        let mut sum = 0.0;
        for (i, d) in near {
            let l = self.hair.len[i] as f32;
            let soft = 1.0 - d * d;
            let to = match tool {
                Scissors => (l - 58.0 * soft * (0.65 + 0.7 * self.rnd())).max(l.min(42.0)),
                Razor => if d < 0.86 { 0.0 } else { l.min(26.0) },
                Comb => l + (mean - l) * (6.0 * k * soft).min(1.0),
            };
            let to = if tool == Comb { let f = to.floor(); f + ((to - f) > self.rnd()) as u8 as f32 } else { to };
            self.hair.len[i] = to as u8;
            sum += (l - to).abs();
        }
        sum / 255.0 / self.coat.len().max(1) as f32
    }
    fn drop_hair(&mut self, at: Pos2, floor: f32, n: usize, spread: f32) {
        for _ in 0..n {
            let (a, b, c, d) = (self.rnd() - 0.5, self.rnd() - 0.5, self.rnd(), self.rnd());
            self.bits.push(Bit { at: at + vec2(a, b) * spread, v: vec2(a * 90.0, -40.0 * c), rot: c * 6.3, spin: (d - 0.5) * 9.0, size: 4.0 + 5.0 * d, floor: floor + (c - 0.5) * 34.0 });
        }
        let extra = self.bits.len().saturating_sub(420);
        self.bits.drain(..extra);
    }
    fn save(&mut self) {
        let _ = self.hair.store();
        self.told = Instant::now();
        win::send(&Cmd::Hair(false));
    }
}

fn blade(p: &Painter, c: Pos2, a: f32, len: f32, side: f32, z: f32) {
    // one half of the scissors: a tapering blade, and a ring at the other end
    let d = Vec2::angled(a);
    let n = d.rot90() * side;
    let steel = Color32::from_rgb(176, 186, 196);
    p.add(Shape::convex_polygon(vec![c - n * 2.5 * z, c + d * len, c + d * len * 0.5 + n * 5.0 * z, c + n * 4.0 * z], steel, Stroke::new(1.0_f32, Color32::from_rgb(116, 126, 138))));
    let back = c - d * len * 0.55;
    p.line_segment([c, back], Stroke::new(4.5 * z, TAG));
    p.circle_stroke(back - d * 7.5 * z + n * 3.0 * z, 8.5 * z, Stroke::new(4.0 * z, TAG));
}
/// Draw a tool with its business end at `c`. `open` works the scissors, `z` is its size.
fn tool(p: &Painter, t: Tool, c: Pos2, open: f32, z: f32) {
    let shade = Color32::from_black_alpha(40);
    match t {
        Scissors => {
            let a = -2.35;
            let pivot = c - Vec2::angled(a) * 26.0 * z;
            blade(p, pivot, a + 0.06 + 0.42 * open, 30.0 * z, 1.0, z);
            blade(p, pivot, a - 0.06 - 0.42 * open, 30.0 * z, -1.0, z);
            p.circle(pivot, 2.6 * z, Color32::from_rgb(232, 236, 240), Stroke::new(1.0_f32, Color32::from_rgb(110, 118, 128)));
        }
        Razor => {
            let d = Vec2::angled(0.85);
            let n = d.rot90();
            let q = |x: f32, y: f32| c + d * x * z + n * y * z;
            p.line_segment([q(12.0, 2.0), q(56.0, 2.0)], Stroke::new(19.0 * z, shade));
            for k in -4..=4 {
                p.line_segment([q(0.0, k as f32 * 2.7), q(8.0, k as f32 * 2.7)], Stroke::new(1.5 * z, Color32::from_rgb(150, 160, 172)));
            }
            p.line_segment([q(6.0, -11.0), q(6.0, 11.0)], Stroke::new(5.0 * z, Color32::from_rgb(196, 204, 212)));
            p.add(Shape::convex_polygon(vec![q(8.0, -11.0), q(8.0, 11.0), q(22.0, 10.0), q(54.0, 8.0), q(60.0, 4.0), q(60.0, -4.0), q(54.0, -8.0), q(22.0, -10.0)], Color32::from_rgb(52, 56, 66), Stroke::NONE));
            p.line_segment([q(24.0, 0.0), q(32.0, 0.0)], Stroke::new(5.0 * z, Color32::from_rgb(214, 88, 64)));
            p.add(Shape::line((0..14).map(|k| q(60.0 + k as f32 * 2.0, (k as f32 * 0.8).sin() * 3.0)).collect(), Stroke::new(2.0 * z, Color32::from_rgb(52, 56, 66))));
        }
        Comb => {
            let d = Vec2::angled(0.55);
            let n = d.rot90();
            let wood = Color32::from_rgb(204, 142, 78);
            let q = |x: f32, y: f32| c + d * x * z + n * y * z;
            for k in 0..13 {
                p.line_segment([q(k as f32 * 4.2 - 6.0, 0.0), q(k as f32 * 4.2 - 6.0, -17.0)], Stroke::new(1.9 * z, wood));
            }
            p.line_segment([q(-8.0, -19.0), q(66.0, -19.0)], Stroke::new(8.0 * z, wood));
            p.line_segment([q(-8.0, -21.0), q(66.0, -21.0)], Stroke::new(1.5 * z, Color32::from_white_alpha(90)));
        }
    }
}

pub fn icon(p: &Painter, c: Pos2) {
    tool(p, Scissors, c - vec2(12.0, 12.0), 0.45, 0.56);
}

impl House {
    /// Leaving: he has a good shake if a lot came off.
    pub fn leave_salon(&mut self) {
        if let Some(s) = &mut self.salon {
            if s.cutting || s.shorn {
                s.cutting = false;
                let big = s.was - s.hair.mean() > 0.25;
                let _ = s.hair.store();
                win::send(&Cmd::Hair(big));
            }
        }
        self.salon = None;
    }

    pub fn salon(&mut self, ui: &mut Ui) {
        if self.salon.is_none() {
            self.salon = self.r.as_ref().map(Salon::new);
            if let (Some(s), Some(r)) = (&self.salon, &mut self.r) {
                r.hair(&s.hair.len);
            }
            self.turn = 0.7;
        }
        // out of `self` while it's used, so the rest of the House can be borrowed too
        let Some(mut s) = self.salon.take() else { return };
        ui.label(bold("Salon", 25.0));
        let bald = s.hair.len.iter().zip(&s.coat).filter(|(l, p)| p.hairy && **l < 30).count() as f32 / s.coat.len().max(1) as f32;
        let weeks = |l: f32| match ((hair::FLUFFY as f32 - l) / hair::FLUFFY as f32 * 14.0).ceil() as u32 { 0..=1 => "tomorrow".to_string(), d => format!("in {d} days") };
        let how = match s.hair.mean() {
            _ if bald > 0.6 => format!("Oh no. He'll be fluffy again {}", weeks(0.0)),
            _ if bald > 0.004 => format!("That's a bald patch. It'll have grown out {}", weeks(0.0)),
            m if m < 1.35 => format!("Short and neat. Fluffy again {}", weeks(m * 85.0)),
            m if m < 2.35 => "Fluffy".into(),
            _ => "A proper mop. He could do with a trim".into(),
        };
        let fresh = s.hair.mean() > 1.35 && bald <= 0.004;
        let hint = soft(match s.tool {
            None => "Pick up a tool. Drag him to turn him round.",
            Some(_) if fresh => "Drag over his fur. No undo, but it grows back in about two weeks!",
            Some(_) => "Drag over his fur. Right-click to put the tool back.",
        }).size(13.0);
        if ui.available_width() < 700.0 {
            ui.label(soft(how));
            ui.label(hint);
        } else {
            ui.horizontal(|ui| {
                ui.label(soft(how));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(hint));
            });
        }
        for (k, t) in [(Key::Num1, Scissors), (Key::Num2, Razor), (Key::Num3, Comb)] {
            if ui.input(|i| i.key_pressed(k)) {
                s.tool = if s.tool == Some(t) { None } else { Some(t) };
            }
        }
        let area = ui.available_rect_before_wrap().shrink2(vec2(3.0, 4.0));
        let stage = Rect::from_min_max(area.min, pos2(area.right(), area.bottom()));
        ui.allocate_rect(area, Sense::hover());
        let p = ui.painter().with_clip_rect(area.expand(3.0));
        let floor = stage.bottom() - stage.height() * 0.15;
        p.rect_filled(stage, 16, Color32::from_rgb(222, 234, 230));
        // tiles, and a round mat for him
        let q = p.with_clip_rect(stage);
        for k in 0..((stage.width() / 46.0) as i32 + 1) {
            q.vline(stage.left() + k as f32 * 46.0, stage.top()..=floor - 40.0, Stroke::new(1.0_f32, Color32::from_white_alpha(120)));
        }
        for k in 0..((stage.height() / 46.0) as i32 + 1) {
            let y = stage.top() + k as f32 * 46.0;
            if y < floor - 40.0 {
                q.hline(stage.x_range(), y, Stroke::new(1.0_f32, Color32::from_white_alpha(120)));
            }
        }
        p.rect_filled(Rect::from_min_max(pos2(stage.left(), floor - 40.0), stage.max), CornerRadius { nw: 0, ne: 0, sw: 16, se: 16 }, Color32::from_rgb(236, 226, 206));
        let mid = pos2(stage.center().x + 40.0, stage.center().y);
        p.add(Shape::ellipse_filled(pos2(mid.x, floor), vec2(stage.height() * 0.46, stage.height() * 0.13), Color32::from_rgb(214, 170, 104)));
        p.add(Shape::ellipse_filled(pos2(mid.x, floor), vec2(stage.height() * 0.42, stage.height() * 0.112), Color32::from_rgb(228, 192, 136)));

        // ---- him
        let ppu = stage.height() / 1.42;
        let c = vec2(0.0, -0.53 * cam().1 * ppu);
        let stage_px = |m: Pos2| { let d = m - mid - vec2(0.0, stage.height() * 0.045); V2::new(d.x, d.y + c.y) / ppu };
        let (m, down, pressed) = ui.input(|i| (i.pointer.interact_pos(), i.pointer.primary_down(), i.pointer.primary_pressed()));
        let tray = Rect::from_min_size(stage.min + vec2(14.0, 14.0), vec2(106.0, stage.height() - 28.0));
        let over = m.filter(|m| stage.contains(*m) && !tray.contains(*m));
        let dt = self.drawn.elapsed().as_secs_f32().min(0.1);
        let hit = over.and_then(|m| s.find(stage_px(m)));
        if pressed && over.is_some() {
            s.last = None;
            if let (Some(_), true) = (s.tool, hit.is_some()) {
                s.cutting = true;
            } else {
                s.turning = true;
            }
        }
        if s.turning {
            self.turn += ui.input(|i| i.pointer.delta().x) * 0.011;
        }
        if !down {
            if s.cutting {
                s.cutting = false;
                s.shorn = true;
                s.save();
            }
            s.turning = false;
        }
        let vol = self.s.settings.sound.powi(2) * 2.4;
        // the tool can be carried on from the tray in one go
        if down && !s.turning && !s.cutting && s.tool.is_some() && hit.is_some() {
            s.cutting = true;
        }
        let mut changed = false;
        if let (true, Some(t), Some(h), Some(m)) = (s.cutting, s.tool, hit, over) {
            let mut got = 0.0;
            match t {
                Scissors => {
                    if s.snipped.elapsed() > Duration::from_millis(170) {
                        s.snipped = Instant::now();
                        s.snip = 1.0;
                        got = s.work(t, h, dt);
                        s.snd.play(Snd::Snip, vol);
                    }
                }
                Razor => {
                    // no gaps, however fast the hand
                    let from = s.last.filter(|l| l.distance(h) < 0.35).unwrap_or(h);
                    let n = (from.distance(h) / 0.022).ceil().max(1.0) as usize;
                    for k in 1..=n {
                        got += s.work(t, from.lerp(h, k as f32 / n as f32), dt);
                    }
                    s.snd.play(Snd::Buzz, vol);
                }
                Comb => {
                    got = s.work(t, h, dt);
                }
            }
            s.last = Some(h);
            changed = got > 0.0;
            if matches!(t, Scissors | Razor) && got > 0.00002 {
                s.drop_hair(m, floor + stage.height() * 0.06, ((got * 9000.0) as usize).clamp(1, 9), t.reach() * ppu * 1.4);
            }
        }
        if changed {
            if s.told.elapsed() > Duration::from_millis(500) {
                s.save();
            }
            if let Some(r) = &mut self.r {
                r.hair(&s.hair.len);
            }
        }

        if dt > 1.0 / 34.0 {
            self.drawn = Instant::now();
            let mut pose = rig::STAND;
            let near = s.cutting && s.last.is_some_and(|l| l.distance(self.body.joint(rig::b::HEAD)) < 0.30);
            // he's a dog. He shuffles, and looks round to see what you're doing to him
            if s.still.elapsed().as_secs_f32() > s.wait {
                let was = s.fidget;
                s.fidget = ((s.rnd() - 0.5) * 0.9, (s.rnd() - 0.5) * 0.34);
                s.still = Instant::now();
                s.wait = if s.cutting { 0.9 + 2.2 * s.rnd() } else { 2.5 + 4.0 * s.rnd() };
                if near && (was.0 - s.fidget.0).abs() < 0.3 {
                    s.fidget.0 = if was.0 > 0.0 { -0.45 } else { 0.45 };
                }
            }
            pose.wag = if s.cutting { 0.15 } else { 0.5 };
            (pose.head_y, pose.head_r) = (s.fidget.0, s.fidget.0 * 0.25);
            if s.tool == Some(Razor) && s.cutting {
                (pose.head_p, pose.lid, pose.wag) = (0.12, 0.42, 0.0);
            }
            self.body.target = pose;
            let d = crate::body::wrap(self.turn + s.fidget.1 - self.body.yaw);
            self.body.yaw += d * (dt * if s.turning { 14.0 } else { 6.0 }).min(1.0);
            self.body.replant();
            for _ in 0..((dt * 60.0) as usize).clamp(1, 4) {
                self.body.step(1.0 / 60.0);
            }
            s.pose(&self.body);
            let scale = ui.ctx().pixels_per_point();
            let side = stage.height() * 1.16;
            let px = ((side * scale) as i32 / 2) * 2;
            let k = ppu * scale;
            let mut sc = Scene::default();
            let collar = self.s.wearing.get("collar").map(|c| ("collar_tint", catalog::COLOURS[*c % catalog::COLOURS.len()].1));
            let wear: Vec<_> = collar.map(|c| if self.s.wearing["collar"] == 0 { ("collar", [1.0; 3]) } else { c }).into_iter().collect();
            app::levi_draws(&self.body, &wear, 18, 0.0, &mut sc);
            let cy = (c.y * scale) as i32;
            let q = RECT { left: -px / 2, right: px / 2, top: cy - px / 2, bottom: cy + px / 2 };
            if let Some(r) = &mut self.r {
                if r.draw(q, k, &sc, &self.body.solved.skin).is_ok() {
                    let img = ColorImage::from_rgba_unmultiplied([px as usize; 2], &r.read(px as u32, px as u32));
                    match &mut self.pic {
                        Some(t) => t.set(img, TextureOptions::LINEAR),
                        None => self.pic = Some(ui.ctx().load_texture("levi", img, TextureOptions::LINEAR)),
                    }
                }
            }
            s.snip = (s.snip - dt * 7.0).max(0.0);
            for b in &mut s.bits {
                if b.at.y < b.floor {
                    b.v.y = (b.v.y + 520.0 * dt).min(230.0);
                    b.v.x *= 1.0 - dt * 1.5;
                    b.at += b.v * dt + vec2((b.at.y * 0.05 + b.rot).sin() * 26.0 * dt, 0.0);
                    b.rot += b.spin * dt;
                }
            }
        }
        let side = stage.height() * 1.16;
        if let Some(t) = &self.pic {
            q.image(t.id(), Rect::from_center_size(mid + vec2(0.0, stage.height() * 0.045), Vec2::splat(side)), FULL, Color32::WHITE);
        }
        for b in &s.bits {
            let d = Vec2::angled(b.rot);
            let n = d.rot90();
            let l = |t: f32| b.at + d * (t - 0.5) * b.size * 1.6 + n * (t * 6.0 + b.rot).sin() * b.size * 0.32;
            q.add(Shape::line((0..=6).map(|k| l(k as f32 / 6.0)).collect(), Stroke::new(1.7_f32, Color32::from_rgb(34, 34, 38))));
        }
        if !s.bits.is_empty() && !s.cutting && s.bits.iter().all(|b| b.at.y >= b.floor) {
            let r = Rect::from_min_size(pos2(stage.right() - 116.0, stage.bottom() - 44.0), vec2(102.0, 30.0));
            if ui.put(r, Button::new("Sweep up")).clicked() {
                s.bits.clear();
            }
        }

        // ---- the rail the tools hang on
        p.rect_filled(tray, 14, Color32::from_rgb(252, 245, 230));
        p.rect_filled(Rect::from_min_size(tray.min + vec2(10.0, 12.0), vec2(tray.width() - 20.0, 5.0)), 2, WOOD);
        let step = (tray.height() - 24.0) / 3.0;
        for (k, (t, name, what)) in TOOLS.into_iter().enumerate() {
            let r = Rect::from_min_size(tray.min + vec2(4.0, 20.0 + step * k as f32), vec2(tray.width() - 8.0, step - 4.0));
            let q = ui.interact(r, Id::new(("tool", k)), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Grab);
            let mine = s.tool == Some(t);
            if q.hovered() || mine {
                p.rect_filled(r, 10, if mine { Color32::from_rgb(226, 238, 240) } else { Color32::from_white_alpha(150) });
            }
            let z = (step / 110.0).clamp(0.7, 1.35);
            let at = match t { Scissors => vec2(-23.0, -29.0), Razor => vec2(-24.0, -32.0), Comb => vec2(-14.0, -22.0) };
            if !mine {
                tool(&p, t, r.center() - vec2(0.0, 6.0) + at * z, 0.25, z);
            }
            p.text(pos2(r.center().x, r.bottom() - 14.0), Align2::CENTER_CENTER, name, FontId::proportional(13.5), if mine { TAG } else { INK });
            let q = q.on_hover_text(what);
            if q.is_pointer_button_down_on() && pressed {
                s.tool = if mine { None } else { Some(t) };
            }
        }
        if ui.input(|i| i.key_pressed(Key::Escape) || i.pointer.secondary_pressed()) {
            s.tool = None;
        }

        // ---- what's in your hand
        if let (Some(t), Some(m)) = (s.tool, m) {
            if area.expand(20.0).contains(m) {
                ui.ctx().set_cursor_icon(CursorIcon::None);
                let shake = if t == Razor && s.cutting { vec2((s.rnd() - 0.5) * 2.5, (s.rnd() - 0.5) * 2.5) } else { Vec2::ZERO };
                let top = ui.ctx().layer_painter(LayerId::new(Order::Tooltip, Id::new("in hand")));
                if hit.is_some() && over.is_some() {
                    top.circle_stroke(m, t.reach() * ppu, Stroke::new(1.5_f32, Color32::from_white_alpha(130)));
                }
                tool(&top, t, m + shake, if s.cutting { s.snip } else { 0.7 }, 1.15);
            }
        }
        ui.ctx().request_repaint_after(Duration::from_millis(if s.cutting || s.turning { 16 } else { 30 }));
        self.salon = Some(s);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::hair::FLUFFY;
    #[test]
    fn each_tool_does_its_job_where_you_point() {
        let r = Renderer::new().unwrap();
        let mut s = Salon::new(&r);
        s.hair.len.iter_mut().for_each(|l| *l = FLUFFY);
        let b = posed(rig::STAND, 0.7);
        s.pose(&b);
        // the middle of his side
        let (sn, c) = cam();
        let at = b.joint(rig::b::CHEST);
        let hit = s.find(V2::new(at.x, at.z * sn - at.y * c)).expect("he's there");
        assert!(s.find(V2::new(3.0, 0.0)).is_none());
        let shortest = |s: &Salon| s.hair.len.iter().zip(&s.coat).filter(|(_, p)| p.hairy).map(|(l, _)| *l).min().unwrap();
        for _ in 0..3 {
            s.work(Scissors, hit, 0.03);
        }
        assert!(shortest(&s) < 120 && shortest(&s) >= 42, "{}", shortest(&s));
        for _ in 0..30 {
            s.work(Scissors, hit, 0.03);
        }
        assert!(shortest(&s) >= 42, "scissors never shave him");
        s.work(Razor, hit, 0.03);
        assert_eq!(shortest(&s), 0);
        let touched = s.hair.len.iter().filter(|l| **l != FLUFFY).count();
        assert!(touched > 40 && touched < s.coat.len() / 5, "only just there: {touched}");
    }
}
