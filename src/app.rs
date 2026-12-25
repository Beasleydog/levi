//! The loop: look at the mouse, let Levi think, draw only what changed, go back to sleep.

use crate::brain::{Do, Game};
use crate::catalog::{self, Cat, Does};
use crate::photos;
use crate::render::{cam, Draw, Quad, Renderer, Scene, Result, Sprite, Stage, Q};
use crate::rig::b;
use crate::save::{self, Cmd, Save};
use crate::sound::{Player, Snd};
use crate::win::{self, Windows, RECT};
use crate::world::{Hold, World};
use glam::{Mat4, Vec2, Vec3};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

/// Things that happen to him from outside.
#[derive(Debug)]
pub enum Ev {
    Press,
    Release,
    Double,
    Right,
    Wheel(i32),
    /// the paw by the clock: the House, or the quick menu
    House,
    Menu,
    Picked(usize),
    Hotkey,
    Displays,
    Taskbar,
    Cmd(Cmd),
    Quit,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum On {
    Levi,
    Thing(u32),
    Photo(usize),
    /// one he caught earlier
    Body(u32),
}

struct App {
    wins: Windows,
    r: Renderer,
    stage: Stage,
    g: Game,
    snd: Player,
    levi: Option<Sprite>,
    levi_rect: RECT,
    order: Vec<u64>,
    over: Option<On>,
    down: Option<(On, Vec2, Instant)>,
    dragging: bool,
    menu_on: Option<On>,
    hide_until: Option<Instant>,
    veiled: bool,
    clipped: bool,
    photo_rx: Option<Receiver<Option<(photos::Src, photos::Picture)>>>,
    recent: Vec<photos::Src>,
    /// a picture that came down the line, on its way or here
    sent_rx: Option<Receiver<photos::Picture>>,
    sent: Option<(Instant, photos::Picture)>,
    saved: Instant,
    checked: Instant,
    raised: (Option<isize>, u32),
    greet: Option<f32>,
    merged: Vec<u32>,
    scene: Scene,
    skin: Vec<Mat4>,
    swap_from: Option<Instant>,
    perch_boost: Instant,
    last_set: Option<(i32, i32)>,
    toybox: Option<([i32; 4], u32)>,
    over_box: (bool, Instant),
    /// when we last looked at how long his hair is
    combed: Instant,
}

/// What the House wants to know many times a second: what's in your hand (its place in the
/// catalogue plus one), whether letting go would put it in the box, and a count of changes.
pub static LINK: AtomicU32 = AtomicU32::new(0);
pub const OVER: u32 = 1 << 10;

struct Beat {
    last: Instant,
    next: Instant,
}

fn union(a: RECT, c: RECT) -> RECT {
    RECT { left: a.left.min(c.left), top: a.top.min(c.top), right: a.right.max(c.right), bottom: a.bottom.max(c.bottom) }
}
fn size(r: &RECT) -> (u32, u32) {
    ((r.right - r.left).max(1) as u32, (r.bottom - r.top).max(1) as u32)
}

pub fn wearing(s: &Save) -> Vec<(&'static str, [f32; 3])> {
    s.wearing.iter().filter_map(|(id, c)| Some((catalog::get(id)?.mesh, catalog::COLOURS[*c % catalog::COLOURS.len()].1))).collect()
}

pub fn levi_draws(body: &crate::body::Body, wear: &[(&'static str, [f32; 3])], shells: u32, wet: f32, out: &mut Scene) {
    let mut d = Draw::new("levi", body.model());
    d.skinned = true;
    d.shells = shells;
    d.flat = wear.iter().fold(0, |f, w| f | catalog::flat(w.0));
    d.wet = wet;
    out.draws.push(d);
    for &(m, tint) in wear {
        let mut d = Draw::new(m, body.model());
        d.skinned = true;
        d.tint = tint;
        out.draws.push(d);
    }
}

/// The part of the screen he fills, wings and all.
pub fn levi_box(w: &crate::world::World, bd: &crate::body::Body, wear: &[(&'static str, [f32; 3])]) -> RECT {
    let ppu = w.ppu;
    let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN);
    let mut add = |p: Vec2, r: f32| {
        lo = lo.min(p - r * ppu);
        hi = hi.max(p + r * ppu);
    };
    for i in [b::ROOT, b::CHEST, b::NECK] {
        add(w.to_screen(bd.joint(i)), 0.33);
    }
    add(w.to_screen(bd.joint(b::HEAD)), 0.52);
    add(w.to_screen(bd.mouth().0), 0.18);
    for i in 0..4 {
        let n = if i < 2 { 2 } else { 3 };
        add(w.to_screen(bd.joint(b::LEG[i] + n)), 0.23);
        add(w.to_screen(bd.joint(b::LEG[i] + 1)), 0.18);
    }
    for &t in &b::TAIL {
        add(w.to_screen(bd.joint(t)), 0.28);
    }
    for i in wear {
        let r = catalog::room(i.0);
        if r > 0.0 {
            add(w.to_screen(bd.joint(b::CHEST)), r);
        }
    }
    let sh = w.to_screen(Vec3::new(bd.pos.x, 0.0, bd.pos.y));
    add(sh, 0.44);
    RECT { left: lo.x.floor() as i32, top: lo.y.floor() as i32, right: hi.x.ceil() as i32, bottom: hi.y.ceil() as i32 }
}

fn now_unix() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub fn run() {
    let mut only = win::only_one();
    // the old one's still packing up
    for _ in 0..100 {
        if only.is_some() || !crate::update::fresh() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
        only = win::only_one();
    }
    let Some(_only) = only else {
        // already here: call him over instead
        win::send(&Cmd::Come);
        return;
    };
    let mut app = match App::new() {
        Ok(a) => a,
        Err(e) => {
            return win::alert("Levi", &format!("Levi couldn't get onto the screen.\n\n{e}"));
        }
    };
    app.run();
}

impl App {
    fn new() -> Result<App> {
        let mut wins = Windows::new()?;
        let r = Renderer::new()?;
        let stage = Stage::new(&r, &wins)?;
        let s = Save::load();
        let screens = win::screens();
        let ppu = s.settings.size * win::scale_at(0, 0);
        let mut g = Game::new(s, now_unix() ^ 0x5DEECE66D, screens, ppu);
        g.has_photos = !photos::list().is_empty();
        let away = if g.s.last_seen == 0 { 24.0 } else { now_unix().saturating_sub(g.s.last_seen) as f32 / 3600.0 };
        wins.tray(true, "Levi");
        let past = Instant::now().checked_sub(Duration::from_secs(60)).unwrap_or_else(Instant::now);
        let mut a = App { wins, r, stage, g, snd: Player::new(), levi: None, levi_rect: RECT::default(), order: vec![], over: None, down: None, dragging: false, menu_on: None, hide_until: None, veiled: false, clipped: false, photo_rx: None, sent_rx: None, sent: None, recent: vec![], saved: Instant::now(), checked: past, raised: (None, 0), greet: Some(away), merged: vec![], scene: Scene::default(), skin: vec![], swap_from: None, perch_boost: past, last_set: None, toybox: None, over_box: (false, past), combed: past };
        a.comb();
        crate::link::want(true);
        crate::update::want(a.g.s.settings.updates);
        if crate::update::build() > 0 && std::env::var_os("LEVI_DATA").is_none() {
            win::listed(true);
            win::start_menu(true);
        }
        // he rested while you were away
        let n = &mut a.g.s.needs;
        n.energy = (n.energy + away * 0.12).min(1.0);
        n.food = (n.food - away.min(48.0) * 0.012).max(0.25);
        n.love = (n.love - away.min(48.0) * 0.01).max(0.2);
        // his own toys come out on the very first day
        if a.g.s.day.is_empty() {
            a.g.take_out("old_soccer_ball", false);
            a.g.dirty = true;
        }
        Ok(a)
    }

    fn run(&mut self) {
        let timer = win::Timer::new();
        let mut beat = Beat { last: Instant::now(), next: Instant::now() };
        while win::pool(|| {
            for e in win::events() {
                if !self.handle(e) {
                    self.save(true);
                    return false;
                }
            }
            if let Some(m) = self.wins.asked() {
                m.open(&mut || self.keep(&mut beat));
                return true;
            }
            self.keep(&mut beat);
            if self.time_to_swap() {
                self.save(true);
                if crate::update::go() {
                    return false;
                }
            }
            timer.wait(beat.next.saturating_duration_since(Instant::now()));
            true
        }) {}
    }

    /// A new version's here: when he's not in the middle of something, or you're away.
    fn time_to_swap(&mut self) -> bool {
        if !crate::update::waiting() || self.veiled || self.hide_until.is_some() || self.down.is_some() {
            self.swap_from = None;
            return false;
        }
        let since = self.swap_from.get_or_insert_with(Instant::now).elapsed().as_secs_f32();
        let g = &self.g;
        let free = !g.busy() && g.l.mouth.is_none() && !g.w.wild.iter().any(|c| c.moving()) && g.w.things.iter().all(|t| t.hold == Hold::Free);
        free && (g.l.asleep || g.user_away > 45.0 || since > 240.0 || crate::photos::DEV)
    }

    /// Take a step if it's time to.
    fn keep(&mut self, b: &mut Beat) {
        let now = Instant::now();
        if now >= b.next {
            let dt = (now - b.last).as_secs_f32();
            b.last = now;
            let fps = self.tick(dt);
            // keep to the beat, but never try to catch up
            let step = Duration::from_secs_f32(1.0 / fps.max(0.4));
            b.next = if b.next + step > now { b.next + step } else { now + step };
        }
    }

    /// One moment. Returns how many a second he needs next.
    fn tick(&mut self, dt: f32) -> f32 {
        if self.checked.elapsed() > Duration::from_millis(900) {
            self.checked = Instant::now();
            self.look_around();
        }
        if self.veiled {
            return 1.0;
        }
        let c = win::cursor();
        let px = Vec2::new(c.0 as f32, c.1 as f32);
        let moved = px - self.g.w.cursor;
        let v = moved / dt.max(1e-3);
        self.g.w.cursor_v += (v - self.g.w.cursor_v) * (1.0 - (-dt * 28.0).exp());
        self.g.w.cursor = px;
        if moved.length() > 1.5 {
            self.g.cursor_idle = 0.0;
        } else {
            self.g.cursor_idle += dt;
        }
        self.point();
        self.tell();
        if self.g.l.perch.is_some() {
            self.ride();
        }
        if let (Some(h), true) = (self.greet, self.g.cursor_idle < 1.0) {
            self.greet = None;
            let day = win::clock().3;
            self.g.hello(&day, now_unix(), h);
        }
        // a long gap (asleep at 8 a second) is still just one step for him
        let steps = (dt / 0.05).ceil().clamp(1.0, 5.0) as usize;
        for _ in 0..steps {
            self.g.update(dt.min(0.25) / steps as f32);
        }
        self.steal();
        self.errands();
        let vol = self.g.s.settings.sound;
        for s in std::mem::take(&mut self.g.snd) {
            if s == Snd::Bark && !self.g.s.settings.barks {
                continue;
            }
            self.snd.play(s, vol * vol * 2.4);
        }
        if self.r.lost() {
            self.rebuild();
        }
        if std::mem::take(&mut self.g.trim) || self.combed.elapsed() > Duration::from_secs(3600) {
            self.comb();
            self.g.l.body.motion = 1.0;
        }
        if self.draw().is_err() {
            self.rebuild();
        }
        if let Some(id) = self.g.trophy.take() {
            self.trophy(id);
        }
        self.save(false);
        let mut fps = self.g.fps() as f32;
        if self.over.is_some() || self.down.is_some() {
            fps = fps.max(30.0);
        }
        if self.dragging || self.perch_boost.elapsed() < Duration::from_millis(700) {
            fps = fps.max(60.0);
        }
        fps
    }

    /// Things worth checking about once a second.
    fn look_around(&mut self) {
        let (mins, month, day, date) = win::clock();
        self.g.clock = (mins, month, day);
        self.g.user_away = win::away();
        if self.greet.is_none() && date != self.g.s.day && self.g.user_away < 5.0 {
            self.greet = Some(8.0);
        }
        let l = &self.g.l;
        let mut at = self.g.w.to_screen(Vec3::new(l.body.pos.x, 0.3, l.body.pos.y));
        if l.peek {
            at.y = self.g.edge() - 4.0;
        }
        let here = |r: RECT| at.x > r.left as f32 && at.x < r.right as f32 && at.y > r.top as f32 && at.y < r.bottom as f32 + 40.0;
        let gone = self.hide_until.is_some_and(|t| Instant::now() < t) || (self.g.s.settings.hide_fullscreen && win::fullscreen().is_some_and(here)) || win::locked();
        if gone != self.veiled {
            self.veiled = gone;
            if gone {
                self.release();
                self.wins.catch(None);
                self.stage.arrange(&mut []);
                let _ = self.stage.commit();
                self.order.clear();
                self.save(true);
            } else {
                self.hide_until = None;
                self.g.l.body.motion = 1.0;
                self.wins.raise();
            }
        }
        if gone {
            return;
        }
        // something got on top of him. Climb back, but don't get into a fight about it
        match self.wins.covered_by(&self.levi_rect) {
            Some(h) if self.raised.0 != Some(h) || self.raised.1 < 4 => {
                self.raised = (Some(h), if self.raised.0 == Some(h) { self.raised.1 + 1 } else { 1 });
                self.wins.raise();
            }
            _ => {}
        }
        let used: Vec<&str> = self.g.w.things.iter().map(|t| t.kind.mesh).collect();
        let worn = wearing(&self.g.s);
        let beasts: Vec<&str> = self.g.w.wild.iter().map(|c| c.kind.id).collect();
        self.r.trim(|m| beasts.iter().any(|b| m.starts_with(b)) || m == "levi" || used.contains(&m) || worn.iter().any(|w| w.0 == m) || matches!(m, "rope_knot" | "butterfly_l" | "butterfly_r" | "feather" | "bowl_kibble" | "pool_water" | "jump_bar") && !used.is_empty());
    }

    /// He's sitting on a window: go where it goes.
    fn ride(&mut self) {
        let Some(p) = self.g.l.perch else { return };
        let r = win::frame(p.hwnd).filter(|r| r.top > 40 && p.dx < (r.right - r.left) as f32);
        let before = self.g.l.body.pos;
        self.g.perch_moved(r.map(|r| (r.left as f32, r.top as f32)));
        if before != self.g.l.body.pos {
            self.perch_boost = Instant::now();
        }
    }

    /// Only ever with "Cursor thief" switched on.
    fn steal(&mut self) {
        let Some(p) = self.g.steal else {
            self.last_set = None;
            return;
        };
        let c = win::cursor();
        if let Some(l) = self.last_set {
            if (c.0 - l.0).abs() + (c.1 - l.1).abs() > 30 {
                self.g.steal = None;
                self.g.l.todo.clear();
                self.last_set = None;
                return;
            }
        }
        let to = (p.x as i32, p.y as i32);
        win::set_cursor(to.0, to.1);
        self.last_set = Some(to);
    }

    /// Fetching photos and window positions when he asks for them.
    fn errands(&mut self) {
        if std::mem::take(&mut self.g.want_windows) {
            self.g.windows = win::windows();
        }
        if let Some(rx) = &self.sent_rx {
            match rx.try_recv() {
                Ok(p) => {
                    self.sent_rx = None;
                    self.sent = Some((Instant::now(), p));
                    if !self.veiled && self.hide_until.is_none() {
                        self.g.surprise("image", "");
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                _ => self.sent_rx = None,
            }
        }
        // if he couldn't go and get it, it's old news
        if self.sent.as_ref().is_some_and(|s| s.0.elapsed() > Duration::from_secs(60)) {
            self.sent = None;
        }
        if self.g.want_photo && self.photo_rx.is_none() {
            if let Some((_, i)) = self.sent.take() {
                self.g.want_photo = false;
                match self.r.add_texture(i.w, i.h, &i.rgba) {
                    Some(t) => self.g.add_photo(photos::Src::Sent, t, Vec2::new(i.w as f32, i.h as f32)),
                    None => self.g.cancel_photo(),
                }
            }
        }
        if std::mem::take(&mut self.g.want_photo) && self.photo_rx.is_none() {
            let mut all = photos::list();
            if all.len() > 14 {
                all.retain(|p| !self.recent.contains(p));
            }
            // a few to try, in case one won't open
            let mut pick = vec![];
            for _ in 0..3.min(all.len()) {
                let i = self.g.w.rng.below(all.len());
                pick.push(all.swap_remove(i));
            }
            let (tx, rx) = channel();
            std::thread::spawn(move || {
                let _ = tx.send(pick.into_iter().find_map(|p| photos::load(&p, 900).ok().map(|i| (p, i))));
            });
            self.photo_rx = Some(rx);
        }
        if let Some(rx) = &self.photo_rx {
            match rx.try_recv() {
                Ok(Some((path, i))) => {
                    self.photo_rx = None;
                    self.recent.push(path.clone());
                    if self.recent.len() > 12 {
                        self.recent.remove(0);
                    }
                    match self.r.add_texture(i.w, i.h, &i.rgba) {
                        Some(t) => self.g.add_photo(path, t, Vec2::new(i.w as f32, i.h as f32)),
                        None => self.g.cancel_photo(),
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                _ => {
                    self.photo_rx = None;
                    self.g.cancel_photo();
                }
            }
        }
        if std::mem::take(&mut self.g.snap) {
            self.snapshot();
        }
        // photos tidy themselves away
        for p in &mut self.g.w.photos {
            if p.age > 300.0 && !p.pinned && !p.hover && !p.held && !p.hauled {
                p.gone = true;
            }
            if p.gone {
                self.r.drop_texture(p.tex);
            }
        }
    }

    /// Him with what he's caught, and the bit of your desktop he's standing on. It stays on this computer.
    fn trophy(&mut self, id: u32) {
        let Some(c) = self.g.w.beast(id) else { return };
        let ppu = self.g.w.ppu;
        let (w, h) = (520u32, 416u32);
        let zoom = w as f32 / (2.0 * ppu);
        let me = self.g.w.to_screen(Vec3::new(self.g.l.body.pos.x, 0.52, self.g.l.body.pos.y));
        let (rw, rh) = ((w as f32 / zoom) as i32, (h as f32 / zoom) as i32);
        let on = self.g.w.screen_at(me).0;
        let left = (me.x as i32 - rw / 2).clamp(on.left, (on.right - rw).max(on.left));
        let top = (me.y as i32 - rh / 2).clamp(on.top, (on.bottom - rh).max(on.top));
        let seen = win::grab(RECT { left, top, right: left + rw, bottom: top + rh });
        // drawn again, bigger, exactly over himself
        let mut s = Scene::default();
        for t in &self.g.w.stains {
            t.scene(&self.g.w, &mut s);
        }
        for q in &mut s.under {
            q.c *= zoom;
            q.h *= zoom;
        }
        let bd = &self.g.l.body;
        levi_draws(bd, &wearing(&self.g.s), 24, self.g.l.wet, &mut s);
        c.draws(&mut s);
        let mut skin = bd.solved.skin.to_vec();
        c.skin(&mut skin);
        let (l, t) = ((left as f32 * zoom).round() as i32, (top as f32 * zoom).round() as i32);
        if self.r.draw(RECT { left: l, top: t, right: l + w as i32, bottom: t + h as i32 }, ppu * zoom, &s, &skin).is_err() {
            return;
        }
        let mut px = self.r.read(w, h);
        for y in 0..h as usize {
            for x in 0..w as usize {
                let i = (y * w as usize + x) * 4;
                let a = px[i + 3] as f32 / 255.0;
                let back = match &seen {
                    Some(b) => {
                        let (u, v) = (((x as f32 + 0.5) / zoom - 0.5).clamp(0.0, rw as f32 - 1.001), ((y as f32 + 0.5) / zoom - 0.5).clamp(0.0, rh as f32 - 1.001));
                        let (ix, iy, fu, fv) = (u as usize, v as usize, u.fract(), v.fract());
                        let at = |x: usize, y: usize, k: usize| b[(y * rw as usize + x) * 4 + k] as f32;
                        [0, 1, 2].map(|k| (at(ix, iy, k) * (1.0 - fu) + at(ix + 1, iy, k) * fu) * (1.0 - fv) + (at(ix, iy + 1, k) * (1.0 - fu) + at(ix + 1, iy + 1, k) * fu) * fv)
                    }
                    None => [250.0, 224.0, 170.0].map(|c: f32| c - 26.0 * y as f32 / h as f32),
                };
                for k in 0..3 {
                    px[i + k] = (px[i + k] as f32 * a + back[k] * (1.0 - a)).round() as u8;
                }
                px[i + 3] = 255;
            }
        }
        let now = win::clock();
        let kind = c.kind.id;
        let name = format!("{}-{kind}.png", now_unix());
        self.g.snd.push(Snd::Camera);
        self.g.s.kills.push(crate::save::Kill { id: kind.into(), day: now.3, at: now.0 as u32, pic: name.clone() });
        self.g.dirty = true;
        std::thread::spawn(move || {
            let d = crate::save::kills();
            let _ = std::fs::create_dir_all(&d);
            let _ = std::fs::write(d.join(name), photos::png(w, h, &px));
        });
    }

    /// A big transparent picture of him as he is right now, saved next to your photos.
    fn snapshot(&mut self) {
        let ppu = 640.0;
        let bd = &self.g.l.body;
        let c = Vec2::new(bd.pos.x * ppu, (bd.pos.y * cam().0 - (bd.y + 0.45) * cam().1) * ppu);
        let r = RECT { left: c.x as i32 - 640, top: c.y as i32 - 560, right: c.x as i32 + 640, bottom: c.y as i32 + 560 };
        let mut s = Scene::default();
        levi_draws(bd, &wearing(&self.g.s), 18, self.g.l.wet, &mut s);
        if self.r.draw(r, ppu, &s, &bd.solved.skin).is_ok() {
            self.g.snd.push(Snd::Camera);
            let px = self.r.read(1280, 1120);
            let d = photos::snaps();
            let t = win::clock();
            let f = d.join(format!("Levi {} {:02}{:02} {}.png", t.3, t.0 as u32 / 60, t.0 as u32 % 60, now_unix() % 1000));
            if std::fs::create_dir_all(&d).is_ok() && std::fs::write(&f, photos::png(1280, 1120, &px)).is_ok() {
                self.g.tell("Snap!");
                win::open(&f);
            }
        }
    }

    // ---- the mouse ----------------------------------------------------------------------------------

    fn point(&mut self) {
        let px = self.g.w.cursor;
        // the button can come up somewhere we don't hear about, like over Levi's House
        if self.down.is_some() && !win::button_down() {
            self.release();
        }
        if let Some((on, at, when)) = self.down {
            if !self.dragging && (px.distance(at) > 7.0 || when.elapsed() > Duration::from_millis(230) && on != On::Levi) {
                self.dragging = true;
                self.grab(on);
            }
            self.wins.catch(Some((px.x as i32, px.y as i32)));
            return;
        }
        let g = &self.g;
        let him = g.on_him(px);
        let thing = g.w.hit(px);
        // on top of a bed you want him, not the bed; a ball at his feet you want the ball
        let big = |id: u32| g.w.get(id).is_some_and(|t| matches!(t.kind.shape, catalog::Shape::Fixed(_)) && t.kind.does != Does::Flutter);
        let over = match thing {
            Some(t) if !him || !big(t) => Some(On::Thing(t)),
            _ if him => Some(On::Levi),
            _ if g.w.body_at(px).is_some() => g.w.body_at(px).map(On::Body),
            _ => g.w.photo_at(px).map(On::Photo),
        };
        for (i, p) in self.g.w.photos.iter_mut().enumerate() {
            let h = over == Some(On::Photo(i));
            if p.hover != h {
                p.hover = h;
                p.dirty = true;
            }
        }
        self.over = over;
        self.wins.catch(over.map(|_| (px.x as i32, px.y as i32)));
    }

    fn grab(&mut self, on: On) {
        let px = self.g.w.cursor;
        match on {
            On::Levi => self.g.pick_up(),
            On::Body(id) => {
                let at = self.g.w.hand(0.5);
                if let Some(c) = self.g.w.beast_mut(id) {
                    c.grab(at, glam::Quat::IDENTITY);
                    c.by_hand = true;
                }
            }
            On::Thing(id) => {
                let end = self.g.w.get(id).filter(|t| t.kind.does == Does::Rope).map(|t| self.g.w.rope_end(t, px));
                if self.g.l.mouth == Some(id) && end.is_none() {
                    self.g.l.mouth = None;
                }
                if let Some(t) = self.g.w.get_mut(id) {
                    t.hold = Hold::Cursor;
                    t.age = 1.0;
                    if let Some(e) = end {
                        t.hold_end = e;
                    }
                    if t.kind.does == Does::Drive {
                        t.on = 0.0;
                    }
                }
            }
            On::Photo(i) => {
                if let Some(p) = self.g.w.photos.get_mut(i) {
                    let d = Vec2::from_angle(-p.rot).rotate(px - p.c);
                    p.resizing = d.x > p.half().x - 26.0 && d.y > p.half().y - 26.0;
                    p.held = true;
                    p.hauled = false;
                    p.grab = px - p.c;
                }
            }
        }
    }

    /// Would letting go here drop it in the toy box?
    fn boxed(&self, id: u32) -> bool {
        let (Some((r, pid)), Some(t)) = (self.toybox, self.g.w.get(id)) else { return false };
        let p = self.g.w.cursor;
        let inside = p.x >= r[0] as f32 && p.x < r[2] as f32 && p.y >= r[1] as f32 && p.y < r[3] as f32;
        // a treat held out to him is for him, box or no box
        inside && !(t.kind.cat == Cat::Food && self.g.on_him(p)) && win::front_at(p.x as i32, p.y as i32) == Some(pid)
    }

    /// Tell the House what's going on.
    fn tell(&mut self) {
        let held = match self.down {
            Some((On::Thing(id), ..)) if self.dragging => self.g.w.get(id).map(|t| (id, t.kind.id)),
            _ => None,
        };
        let now = LINK.load(Ordering::Relaxed);
        let mut v = now & !(OVER * 2 - 1);
        if let Some((id, name)) = held {
            if self.over_box.1.elapsed() > Duration::from_millis(60) {
                self.over_box = (self.boxed(id), Instant::now());
            }
            v |= catalog::ITEMS.iter().position(|i| i.id == name).map_or(0, |i| i as u32 + 1) | if self.over_box.0 { OVER } else { 0 };
        }
        if v != now {
            LINK.store(v, Ordering::Relaxed);
        }
    }

    fn release(&mut self) {
        let Some((on, _, _)) = self.down.take() else { return };
        let was = std::mem::take(&mut self.dragging);
        let px = self.g.w.cursor;
        match on {
            On::Levi if was => {
                let ppu = self.g.w.ppu;
                let feet = self.g.w.to_screen(Vec3::new(self.g.l.body.pos.x, self.g.l.body.y, self.g.l.body.pos.y));
                // not on a window so high up that his head would be off the screen
                let top = self.g.w.screen_at(feet).1.top as f32 + ppu * 1.12;
                self.g.put_down(ledge(feet.x, feet.y, ppu * 0.42).filter(|l| l.2 > top));
            }
            On::Levi if self.g.l.peek => self.g.boop(),
            On::Levi => self.g.click(),
            On::Body(id) if was => {
                if let Some(c) = self.g.w.beast_mut(id).filter(|c| c.by_hand) {
                    c.by_hand = false;
                    c.drop();
                }
            }
            // that's how you tidy up
            On::Body(id) => {
                self.g.w.clean(id);
                self.g.snd.push(Snd::Pop);
            }
            On::Thing(id) if was && self.boxed(id) => {
                self.g.stow(id);
                self.save(true);
            }
            On::Thing(id) if was => self.g.w.throw(id),
            On::Thing(id) => self.g.poke(id),
            On::Photo(i) => {
                if let Some(p) = self.g.w.photos.get_mut(i) {
                    if was {
                        p.held = false;
                        p.resizing = false;
                    } else {
                        let d = Vec2::from_angle(-p.rot).rotate(px - p.c) - Vec2::new(p.half().x, -p.half().y);
                        if d.distance(Vec2::new(-16.0, 16.0)) < 15.0 {
                            p.gone = true;
                            self.r.drop_texture(p.tex);
                        } else if d.distance(Vec2::new(-46.0, 16.0)) < 15.0 {
                            p.pinned = !p.pinned;
                            p.dirty = true;
                        }
                    }
                }
            }
        }
    }

    fn handle(&mut self, e: Ev) -> bool {
        match e {
            Ev::Press => {
                if let Some(o) = self.over {
                    self.down = Some((o, self.g.w.cursor, Instant::now()));
                }
            }
            Ev::Release => self.release(),
            Ev::Double => match self.over {
                Some(On::Photo(i)) => {
                    if let Some(p) = self.g.w.photos.get(i) {
                        open_photo(&p.path);
                    }
                }
                Some(o) => self.down = Some((o, self.g.w.cursor, Instant::now())),
                None => {}
            },
            Ev::Right => self.menu(self.over),
            Ev::Wheel(_) => {}
            Ev::House => win::open_house(),
            Ev::Menu => self.menu(None),
            Ev::Picked(id) => return self.picked(id),
            Ev::Hotkey => {
                self.unhide();
                self.g.place();
            }
            Ev::Displays => self.displays(),
            Ev::Taskbar => self.wins.tray(true, "Levi"),
            Ev::Cmd(Cmd::Quit) | Ev::Quit => return false,
            Ev::Cmd(Cmd::Box(r, pid)) => self.toybox = (r[2] > r[0]).then_some((r, pid)),
            Ev::Cmd(Cmd::Away) => self.hide_until = self.hide_until.max(Some(Instant::now() + Duration::from_secs(4))),
            // checks only: hide without waiting for a full screen window
            Ev::Cmd(Cmd::Dev(d)) if d == "menu" && std::env::var_os("LEVI_DATA").is_some() => win::start_menu(true),
            Ev::Cmd(Cmd::Dev(d)) if d == "hide" && std::env::var_os("LEVI_DATA").is_some() => self.hide_until = Some(Instant::now() + Duration::from_secs(12)),
            Ev::Cmd(Cmd::Surprise(d, what)) => {
                // never pops up over a film, or when he's been sent away
                if !self.veiled && self.hide_until.is_none() {
                    if d == "image" {
                        // fetched before he sets off, so he's never left waiting
                        let (tx, rx) = channel();
                        self.sent_rx = Some(rx);
                        std::thread::spawn(move || {
                            // not everybody in the same instant
                            std::thread::sleep(Duration::from_millis(std::process::id() as u64 / 4 % 1500));
                            if let Some(p) = crate::update::small(&format!("/pic/{what}"), 6 << 20).and_then(|b| win::pics::decode(Ok(&b), 900).ok()) {
                                let _ = tx.send(p);
                            }
                        });
                    } else {
                        self.g.surprise(&d, &what);
                    }
                }
            }
            Ev::Cmd(c) => {
                if let Cmd::Settings(s) = &c {
                    crate::update::want(s.updates);
                    if s.autostart != self.g.s.settings.autostart {
                        win::autostart(s.autostart);
                    }
                }
                let held = matches!(c, Cmd::TakeOut(_, true));
                self.unhide();
                self.g.command(c);
                if held {
                    // carried straight out of the House window
                    if let Some(t) = self.g.w.things.iter().find(|t| t.hold == Hold::Cursor) {
                        self.down = Some((On::Thing(t.id), self.g.w.cursor, Instant::now()));
                        self.dragging = true;
                    }
                }
                self.rescale();
                self.save(true);
            }
        }
        true
    }

    fn unhide(&mut self) {
        if self.hide_until.take().is_some() {
            self.checked = Instant::now().checked_sub(Duration::from_secs(5)).unwrap_or_else(Instant::now);
        }
    }

    fn menu(&mut self, on: Option<On>) {
        self.menu_on = on;
        let mut m: Vec<(usize, String)> = vec![];
        let mut add = |id: usize, s: &str| m.push((id, s.into()));
        match on {
            Some(On::Thing(id)) => {
                let Some(t) = self.g.w.get(id) else { return };
                if t.loose && t.kind.cat == Cat::Find {
                    add(40, "Keep it in the collection");
                } else {
                    add(40, &format!("Put away the {}", t.kind.name.to_lowercase()));
                }
                add(41, "Put everything away");
            }
            Some(On::Photo(_)) => {
                if photos::DEV {
                    add(50, "Open the original");
                }
                add(51, "Keep it here");
                add(52, "Close");
            }
            _ => {
                if self.hide_until.is_some() {
                    add(8, "Bring Levi back");
                    add(0, "");
                }
                let parked = self.g.l.parked;
                add(1, if self.g.l.peek { "OK, out you come" } else if parked { "OK, up you get" } else { "Sit and stay" });
                add(2, "Come here");
                if !self.g.l.peek {
                    add(4, "Peek over the bottom edge");
                }
                add(3, if cfg!(windows) { "Go to your spot\tCtrl+Alt+L" } else { "Go to your spot\tControl+Option+L" });
                add(0, "");
                let food: Vec<_> = catalog::of(Cat::Food).enumerate().filter(|(_, i)| self.g.s.has(i.id) > 0).collect();
                if food.is_empty() {
                    add(9, "Buy some treats...");
                } else {
                    add(0, ">Give him a treat");
                    for (i, f) in food {
                        add(100 + i, &format!("{}  ({})", f.name, self.g.s.has(f.id)));
                    }
                    add(0, "<");
                }
                let toys: Vec<_> = catalog::ITEMS.iter().enumerate().filter(|(_, i)| matches!(i.cat, Cat::Toy | Cat::Home) && self.g.s.has(i.id) > 0).collect();
                add(0, ">Toys");
                for (i, t) in toys {
                    add(200 + i, &if self.g.w.find(t.id).is_some() { format!("{}  (out)", t.name) } else { t.name.to_string() });
                }
                add(0, "");
                add(41, "Put everything away");
                add(0, "<");
                add(0, ">Play");
                add(20, "Hide and seek");
                if self.g.has_photos {
                    add(21, "Fetch me a photo");
                }
                add(22, "Agility course");
                add(23, "Bath time");
                add(0, "<");
                add(0, ">Tricks");
                for (i, t) in catalog::TRICKS.iter().enumerate() {
                    add(60 + i, t.name);
                }
                add(0, "<");
                add(24, "Take his picture");
                add(0, "");
                add(9, "Open Levi's House");
                add(7, "Hide him for an hour");
                add(10, "Quit");
            }
        }
        self.wins.menu(m);
    }

    fn picked(&mut self, id: usize) -> bool {
        let on = self.menu_on.take();
        match (id, on) {
            (0, _) => {}
            (40, Some(On::Thing(t))) => {
                if let Some(k) = self.g.w.get(t).map(|t| t.kind.id) {
                    self.g.command(Cmd::PutAway(k.into()));
                }
            }
            (41, _) => self.g.command(Cmd::PutAllAway),
            (50..=52, Some(On::Photo(i))) => {
                if let Some(p) = self.g.w.photos.get_mut(i) {
                    match id {
                        50 => open_photo(&p.path),
                        51 => {
                            p.pinned = true;
                            p.dirty = true;
                        }
                        _ => {
                            p.gone = true;
                            self.r.drop_texture(p.tex);
                        }
                    }
                }
            }
            (1, _) => self.g.click(),
            (2, _) => self.g.come(),
            (4, _) => self.g.go_peek(),
            (3, _) => {
                if !self.g.l.parked {
                    self.g.place()
                }
            }
            (7, _) => {
                self.hide_until = Some(Instant::now() + Duration::from_secs(3600));
                self.checked = Instant::now().checked_sub(Duration::from_secs(5)).unwrap_or_else(Instant::now);
            }
            (8, _) => self.unhide(),
            (9, _) => win::open_house(),
            (10, _) => return false,
            (20, _) => self.g.command(Cmd::Seek),
            (21, _) => self.g.command(Cmd::PhotoNow),
            (22, _) => self.g.command(Cmd::Course),
            (23, _) => self.g.command(Cmd::Bath),
            (24, _) => self.g.snap = true,
            (60..=99, _) => {
                if let Some(t) = catalog::TRICKS.get(id - 60) {
                    self.g.trick(t.id);
                }
            }
            (100..=199, _) => {
                if let Some(f) = catalog::of(Cat::Food).nth(id - 100) {
                    self.g.take_out(f.id, false);
                }
            }
            (200.., _) => {
                if let Some(t) = catalog::ITEMS.get(id - 200) {
                    self.g.take_out(t.id, false);
                }
            }
            _ => {}
        }
        self.g.dirty = true;
        true
    }

    // ---- screens and saving ---------------------------------------------------------------------------

    fn displays(&mut self) {
        self.wins.fit();
        self.stage.refit(&self.wins);
        self.g.w.screens = win::screens();
        self.order.clear();
        self.rescale();
        // anyone left on a monitor that's gone gets moved onto one that isn't
        let l = &mut self.g.l;
        if l.perch.is_none() && !l.held && !l.hidden {
            l.body.pos = self.g.w.clamp(l.body.pos, 0.4, 1.0);
            if l.parked && !l.peek {
                l.body.pos.y = l.body.pos.y.min(self.g.w.bottom(l.body.pos));
            }
            l.body.replant();
            l.body.motion = 1.0;
        }
        for t in &mut self.g.w.things {
            t.drawn = None;
        }
        self.g.w.wake();
    }

    fn rescale(&mut self) {
        let s = self.g.s.settings.size.clamp(70.0, 340.0);
        let m = self.g.w.to_screen(Vec3::new(self.g.l.body.pos.x, 0.0, self.g.l.body.pos.y));
        let ppu = s * win::scale_at(m.x as i32, m.y as i32);
        if (ppu - self.g.w.ppu).abs() > 0.5 {
            let k = self.g.w.ppu / ppu;
            self.g.w.ppu = ppu;
            let l = &mut self.g.l;
            l.body.pos *= k;
            l.body.replant();
            l.body.motion = 1.0;
            let keep = l.parked || l.asleep;
            if !keep {
                l.todo.clear();
            }
            l.body.pos = self.g.w.clamp(l.body.pos, 0.4, 1.0);
            if l.parked && l.perch.is_none() {
                let bottom = self.g.w.bottom(l.body.pos);
                if l.body.pos.y > bottom - 0.8 {
                    l.body.pos.y = bottom;
                }
            }
            self.g.w.rescale(k);
        }
    }

    fn save(&mut self, now: bool) {
        let e = self.saved.elapsed().as_secs();
        if now || self.g.dirty && e >= 2 || e >= 120 {
            self.saved = Instant::now();
            self.g.dirty = false;
            self.g.s.last_seen = now_unix();
            self.g.note();
            let _ = self.g.s.store();
            // the House reads it again when this number moves. An empty hand is news at the same
            // moment, which is how it tells something put in the box from something thrown
            let keep = if self.down.is_none() { !(OVER * 2 - 1) } else { !0 };
            LINK.store((LINK.load(Ordering::Relaxed) & keep).wrapping_add(OVER * 2), Ordering::Relaxed);
        }
    }

    /// Fetch his hair as it is now: it's been cut, or it's had time to grow.
    fn comb(&mut self) {
        let n = self.r.lib().points();
        self.r.hair(&crate::hair::Hair::load(n).len);
        self.combed = Instant::now();
    }
    /// The graphics driver restarted: build it all again.
    fn rebuild(&mut self) {
        let Ok(r) = Renderer::new() else { return };
        let Ok(s) = Stage::new(&r, &self.wins) else { return };
        self.r = r;
        self.comb();
        self.stage = s;
        self.levi = None;
        self.order.clear();
        self.g.w.photos.clear();
        for t in &mut self.g.w.things {
            t.sprite = None;
            t.drawn = None;
        }
        for p in &mut self.g.w.puffs {
            p.sprite = None;
        }
        for c in &mut self.g.w.wild {
            c.sprite = None;
        }
        for p in &mut self.g.w.stains {
            p.sprite = None;
        }
        self.g.l.body.motion = 1.0;
    }

    // ---- drawing ------------------------------------------------------------------------------------------

    fn draw(&mut self) -> Result<()> {
        let o = self.wins.origin;
        let at = |r: &RECT| (r.left - o.0, r.top - o.1);
        let ppu = self.g.w.ppu;
        let lp = self.g.l.body.pos;
        let shown = !self.g.l.hidden;

        // whatever is touching him is drawn with him, so it goes behind and in front properly
        let mut merged = vec![];
        let mut stirred = false;
        for t in &mut self.g.w.things {
            let d = Vec2::new(t.pos.x, t.pos.z).distance(lp);
            let r = World::radius(t.kind);
            let near = shown && (self.g.l.mouth == Some(t.id) || d < r + if t.merged { 0.62 } else { 0.55 });
            if near {
                merged.push(t.id);
                let now = (t.pos, t.rot, t.wear + t.on.min(1.0), RECT::default());
                stirred |= t.drawn != Some(now) || t.kind.does == Does::Flutter;
                t.drawn = Some(now);
            } else if t.merged {
                t.drawn = None;
            }
            t.merged = near;
        }
        stirred |= merged != self.merged;
        self.merged = merged;

        // him
        if shown && (self.g.l.body.motion > 0.0 || stirred || self.levi.is_none()) {
            let worn = wearing(&self.g.s);
            let mut rect = levi_box(&self.g.w, &self.g.l.body, &worn);
            let mut s = std::mem::take(&mut self.scene);
            s.clear();
            let bd = &self.g.l.body;
            // one soft shadow, smaller ones under each paw
            let mid = (bd.joint(b::ROOT) + bd.joint(b::CHEST)) * 0.5;
            let along = Vec3::new(bd.dir().x, 0.0, bd.dir().y) * 0.13;
            if self.g.l.perch.is_none() && !self.g.l.peek {
                self.g.w.shadow(Vec3::new(mid.x, bd.y, mid.z) + along, 0.26, 0.26, &mut s);
                self.g.w.shadow(Vec3::new(mid.x, bd.y, mid.z) - along, 0.26, 0.26, &mut s);
            }
            for i in 0..4 {
                let p = bd.joint(b::LEG[i] + if i < 2 { 2 } else { 3 });
                self.g.w.shadow(Vec3::new(p.x, (p.y - 0.05).max(0.0), p.z), 0.09, 0.32, &mut s);
            }
            for t in self.g.w.things.iter().filter(|t| t.merged) {
                self.g.w.thing_scene(t, &mut s);
                rect = union(rect, self.g.w.thing_rect(t));
            }
            let caught = self.g.l.prey.and_then(|id| self.g.w.beast(id));
            if let Some(c) = caught {
                rect = union(rect, c.rect(&self.g.w));
                c.shadow(&self.g.w, &mut s);
            }
            // nothing below the edge he's peeking over
            if self.g.l.dip > 0.0 {
                rect.bottom = rect.bottom.min((self.g.edge() + (1.0 - self.g.l.dip) * 1.3 * ppu) as i32).max(rect.top + 2);
            }
            let shells = if ppu > 220.0 { 24 } else { 18 };
            levi_draws(bd, &worn, shells, self.g.l.wet, &mut s);
            if let Some(c) = caught {
                c.draws(&mut s);
                let mut skin = std::mem::take(&mut self.skin);
                skin.clear();
                skin.extend(bd.solved.skin);
                c.skin(&mut skin);
                self.r.draw(rect, ppu, &s, &skin)?;
                self.skin = skin;
            } else {
                self.r.draw(rect, ppu, &s, &bd.solved.skin)?;
            }
            self.scene = s;
            if self.levi.is_none() {
                self.levi = Some(self.stage.sprite()?);
            }
            self.stage.put(&self.r, self.levi.as_mut().unwrap(), at(&rect), size(&rect))?;
            self.levi_rect = rect;
        }
        // peeking out from behind a window
        if let Some(l) = &mut self.levi {
            if let Some(h) = self.g.l.hiding {
                let x = h.edge * ppu - self.levi_rect.left as f32;
                self.stage.clip(l, Some(if h.side > 0.0 { (x, -1e4, 1e5, 1e5) } else { (-1e4, -1e4, x, 1e5) }));
                self.clipped = true;
            } else if std::mem::take(&mut self.clipped) {
                self.stage.clip(l, None);
            }
        }

        // toys
        for i in 0..self.g.w.things.len() {
            let t = &self.g.w.things[i];
            if t.merged {
                continue;
            }
            let rect = self.g.w.thing_rect(t);
            let key = (t.pos, t.rot, t.wear + t.on.min(1.0), rect);
            let busy = matches!(t.kind.does, Does::Flutter) || t.hold == Hold::Cursor || t.kind.does == Does::Rope && self.g.w.phys.awake();
            if t.drawn == Some(key) && !busy && t.sprite.is_some() {
                continue;
            }
            let mut s = std::mem::take(&mut self.scene);
            s.clear();
            let mut rect = rect;
            if t.kind.does == Does::Laser && t.hold == Hold::Cursor {
                let c = self.g.w.cursor;
                let q = (ppu * 0.12) as i32;
                rect = union(rect, RECT { left: c.x as i32 - q, top: c.y as i32 - q, right: c.x as i32 + q, bottom: c.y as i32 + q });
            }
            self.g.w.thing_scene(t, &mut s);
            self.r.draw(rect, ppu, &s, &[Mat4::IDENTITY])?;
            self.scene = s;
            let t = &mut self.g.w.things[i];
            t.drawn = Some(key);
            if t.sprite.is_none() {
                t.sprite = Some(self.stage.sprite()?);
            }
            self.stage.put(&self.r, t.sprite.as_mut().unwrap(), at(&rect), size(&rect))?;
        }

        // wild animals, and the mess he makes of them
        for i in 0..self.g.w.wild.len() {
            let c = &self.g.w.wild[i];
            crate::wild::measure(c.kind, self.r.lib());
            if self.g.l.prey == Some(c.id) || !c.stale && c.sprite.is_some() {
                continue;
            }
            let rect = c.rect(&self.g.w);
            let mut s = std::mem::take(&mut self.scene);
            let mut skin = std::mem::take(&mut self.skin);
            s.clear();
            skin.clear();
            c.shadow(&self.g.w, &mut s);
            c.draws(&mut s);
            c.skin(&mut skin);
            self.r.draw(rect, ppu, &s, &skin)?;
            (self.scene, self.skin) = (s, skin);
            let c = &mut self.g.w.wild[i];
            c.stale = false;
            if c.sprite.is_none() {
                c.sprite = Some(self.stage.sprite()?);
            }
            self.stage.put(&self.r, c.sprite.as_mut().unwrap(), at(&rect), size(&rect))?;
        }
        for i in 0..self.g.w.stains.len() {
            if !self.g.w.stains[i].due() && self.g.w.stains[i].sprite.is_some() {
                continue;
            }
            let mut s = std::mem::take(&mut self.scene);
            s.clear();
            let rect = self.g.w.stains[i].scene(&self.g.w, &mut s);
            self.r.draw(rect, ppu, &s, &[])?;
            self.scene = s;
            let p = &mut self.g.w.stains[i];
            if p.sprite.is_none() {
                p.sprite = Some(self.stage.sprite()?);
            }
            self.stage.put(&self.r, p.sprite.as_mut().unwrap(), at(&rect), size(&rect))?;
        }

        // photos
        for i in 0..self.g.w.photos.len() {
            let p = &self.g.w.photos[i];
            let ext = p.half().length() + 14.0;
            let rect = RECT { left: (p.c.x - ext) as i32, top: (p.c.y - ext) as i32, right: (p.c.x + ext) as i32, bottom: (p.c.y + ext) as i32 };
            if p.dirty || p.sprite.is_none() {
                let mut s = std::mem::take(&mut self.scene);
                s.clear();
                photo_quads(p, &mut s);
                self.r.draw(rect, ppu, &s, &[Mat4::IDENTITY])?;
                self.scene = s;
                let p = &mut self.g.w.photos[i];
                p.dirty = false;
                if p.sprite.is_none() {
                    p.sprite = Some(self.stage.sprite()?);
                }
                self.stage.put(&self.r, p.sprite.as_mut().unwrap(), at(&rect), size(&rect))?;
            } else {
                self.stage.place(self.g.w.photos[i].sprite.as_mut().unwrap(), at(&rect));
            }
        }

        // sparkles, hearts, coins, water
        for i in 0..self.g.w.puffs.len() {
            let mut s = std::mem::take(&mut self.scene);
            s.clear();
            let rect = puff_quads(&self.g.w, &self.g.w.puffs[i], &self.r, &mut s);
            self.r.draw(rect, ppu, &s, &[Mat4::IDENTITY])?;
            self.scene = s;
            let p = &mut self.g.w.puffs[i];
            if p.sprite.is_none() {
                p.sprite = Some(self.stage.sprite()?);
            }
            self.stage.put(&self.r, p.sprite.as_mut().unwrap(), at(&rect), size(&rect))?;
        }

        // back to front
        let mut list: Vec<(f32, u64, &mut Sprite)> = vec![];
        let mut n = 0u64;
        for p in &mut self.g.w.photos {
            n += 1;
            let tag = 1 << 40 | p.tex as u64;
            if let Some(s) = &mut p.sprite {
                list.push((-1e6 + n as f32, tag, s));
            }
        }
        for p in &mut self.g.w.stains {
            if let Some(s) = &mut p.sprite {
                list.push((-1e5, 5 << 40 | p.id as u64, s));
            }
        }
        let prey = self.g.l.prey;
        for c in &mut self.g.w.wild {
            let z = if c.by_hand { 1e5 } else { c.at().z - if c.alive() { 0.0 } else { 0.12 } };
            if let (false, Some(s)) = (prey == Some(c.id), &mut c.sprite) {
                list.push((z, 6 << 40 | c.id as u64, s));
            }
        }
        for t in &mut self.g.w.things {
            if let (false, Some(s)) = (t.merged, &mut t.sprite) {
                let z = if t.hold == Hold::Cursor { 1e5 } else { t.pos.z - if matches!(t.kind.does, Does::Bed | Does::Pool | Does::Leaves) { 0.4 } else { 0.0 } };
                list.push((z, 2 << 40 | t.id as u64, s));
            }
        }
        if let (true, Some(s)) = (shown, &mut self.levi) {
            list.push((lp.y, 3 << 40, s));
        }
        for p in &mut self.g.w.puffs {
            if let Some(s) = &mut p.sprite {
                list.push((1e6, 4 << 40 | p.id as u64, s));
            }
        }
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        if !list.iter().map(|l| l.1).eq(self.order.iter().copied()) {
            self.order = list.iter().map(|l| l.1).collect();
            let mut v: Vec<&mut Sprite> = list.into_iter().map(|l| l.2).collect();
            self.stage.arrange(&mut v);
        }
        self.stage.commit()
    }
}

pub fn photo_quads(p: &crate::world::Photo, s: &mut Scene) {
    let h = p.half();
    let turn = |v: Vec2| p.c + Vec2::from_angle(p.rot).rotate(v);
    let bare = p.bare();
    if !bare {
        s.under.push(Quad::new(Q::Glow, p.c + Vec2::new(2.0, 7.0), h * 1.18, [0.0, 0.0, 0.0, 0.34]).rot(p.rot));
        s.under.push(Quad::new(Q::Card, p.c, h, [0.985, 0.98, 0.965, 1.0]).rot(p.rot));
    }
    let mut q = Quad::new(Q::Picture, if bare { p.c } else { turn(Vec2::new(0.0, -8.0)) }, p.size * 0.5, [1.0; 4]).rot(p.rot);
    q.tex = p.tex;
    s.under.push(q);
    if p.hover || p.held {
        s.over.push(Quad::new(Q::Close, turn(Vec2::new(h.x - 16.0, -h.y + 16.0)), Vec2::splat(12.0), [0.15, 0.15, 0.18, 0.92]).rot(p.rot));
        s.over.push(Quad::new(Q::Pin, turn(Vec2::new(h.x - 46.0, -h.y + 16.0)), Vec2::splat(12.0), if p.pinned { [0.85, 0.25, 0.22, 0.95] } else { [0.15, 0.15, 0.18, 0.92] }).rot(p.rot));
        for k in 0..3 {
            s.over.push(Quad::new(Q::Dot, turn(h - Vec2::new(6.0 + 5.0 * k as f32, 16.0 - 5.0 * k as f32)), Vec2::splat(1.7), [0.45, 0.45, 0.48, 0.9]));
        }
    } else if p.pinned {
        s.over.push(Quad::new(Q::Dot, turn(Vec2::new(0.0, -h.y + 5.0)), Vec2::splat(6.0), [0.85, 0.22, 0.2, 1.0]));
    }
}

pub fn puff_quads(w: &World, p: &crate::world::Puff, r: &Renderer, s: &mut Scene) -> RECT {
    let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN);
    for q in &p.bits {
        let c = w.to_screen(q.p);
        let k = q.size * w.ppu;
        let mut col = q.col;
        col[3] *= ((q.life - q.age) / (q.life * 0.3)).clamp(0.0, 1.0) * (q.age * 14.0 + 0.2).min(1.0);
        let mut half = Vec2::splat(k);
        if let Some(t) = &q.text {
            let px = (k * 2.0).clamp(16.0, 40.0);
            // an outline, so it reads on anything
            let dark = [0.10, 0.09, 0.13, col[3] * 0.85];
            for o in [(-1.5, 0.0), (1.5, 0.0), (0.0, -1.5), (0.0, 2.0)] {
                s.over.extend(r.text(t, c + Vec2::new(o.0, o.1), px, dark));
            }
            s.over.extend(r.text(t, c, px, col));
            half = Vec2::new(t.len() as f32 * px * 0.40 + 6.0, px * 0.7);
        } else {
            if q.kind == Q::Coin {
                // spinning
                half.x *= (q.age * 13.0).cos().abs().max(0.15);
            }
            s.over.push(Quad::new(q.kind, c, half, col).rot(q.spin * q.age));
            half = Vec2::splat(k * 1.5 + 2.0);
        }
        lo = lo.min(c - half);
        hi = hi.max(c + half);
    }
    RECT { left: lo.x.floor() as i32, top: lo.y.floor() as i32, right: hi.x.ceil() as i32, bottom: hi.y.ceil() as i32 }
}

/// The original file, which only exists while the album is being put together.
fn open_photo(p: &photos::Src) {
    if let photos::Src::File(f) = p {
        win::open(f);
    }
}

/// The top edge of a window right under this point: (window, left, top).
fn ledge(x: f32, y: f32, reach: f32) -> Option<(isize, f32, f32)> {
    let all = win::windows();
    for (i, (h, r)) in all.iter().enumerate() {
        let on = x > r.left as f32 + 20.0 && x < r.right as f32 - 20.0 && (y - r.top as f32).abs() < reach && r.top > 60;
        // nothing in front of that bit of edge
        if on && !all[..i].iter().any(|(_, a)| (a.left as f32) < x && a.right as f32 > x && a.top < r.top && a.bottom > r.top) {
            return Some((*h, r.left as f32, r.top as f32));
        }
    }
    None
}

#[allow(unused)]
fn _keep(_: Do) {
    let _ = save::path();
}
