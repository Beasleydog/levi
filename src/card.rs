//! What he says, how far along a good rub is, and the small card you get by right-clicking him.
//! Drawn once and left alone: nothing here costs anything while it isn't changing.

use crate::brain::Game;
use crate::catalog::{self, Cat, Does, Shape};
use crate::render::{Quad, Renderer, Scene, Q};
use crate::win::RECT;
use glam::Vec2;
use std::collections::HashMap;
use std::time::Instant;

const PAPER: [f32; 4] = [0.985, 0.97, 0.94, 1.0];
const TILE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
const LINE: [f32; 4] = [0.90, 0.86, 0.79, 1.0];
const HOT: [f32; 4] = [0.84, 0.92, 0.95, 1.0];
const INK: [f32; 4] = [0.14, 0.13, 0.16, 1.0];
const SOFT: [f32; 4] = [0.36, 0.34, 0.33, 1.0];
const TAG: [f32; 4] = [0.05, 0.47, 0.65, 1.0];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    Main,
    Treat,
    Play,
    Tricks,
    Hide,
}
// what the card's own buttons do; anything else is one of the menu's numbers
pub const BACK: usize = 300;
pub const TREAT: usize = 301;
pub const PLAY: usize = 302;
pub const TRICKS: usize = 303;
pub const HIDE: usize = 304;
pub const TOYBOX: usize = 305;
pub const SHOP: usize = 306;
pub const SHUT: usize = 307;

#[derive(Clone, Copy, PartialEq)]
enum Look {
    /// a picture over a name
    Tile,
    /// a picture beside a name and a line about it
    Row,
    Button,
    /// just words
    Title,
    Note,
}
struct Cell {
    id: usize,
    look: Look,
    /// left, top, width, height
    r: [f32; 4],
    pic: String,
    name: String,
    more: String,
    /// how many of five dots
    dots: Option<usize>,
}

pub struct Card {
    pub view: View,
    pub rect: RECT,
    cells: Vec<Cell>,
    pub hot: usize,
    /// what's drawn, so it's only drawn again when it's different
    pub drawn: Option<(View, usize, u64)>,
    pub near: Instant,
    /// when this side came up: the second half of a double click isn't meant for it
    pub since: Instant,
    k: f32,
    pub pics: HashMap<String, usize>,
}

fn panel(c: Vec2, h: Vec2, round: f32, col: [f32; 4]) -> Quad {
    let mut q = Quad::new(Q::Panel, c, h, col);
    q.tex = (round / h.y.max(1.0) * 1000.0).clamp(1.0, 995.0) as usize;
    q
}
pub fn width(r: &Renderer, s: &str, size: f32) -> f32 {
    r.text(s, Vec2::ZERO, size, INK).iter().map(|q| q.h.x * 2.0).sum()
}
/// As much of it as fits, centred (0) or from the left (-1).
fn words(r: &Renderer, s: &mut Scene, t: &str, at: Vec2, side: f32, size: f32, room: f32, col: [f32; 4]) {
    let mut t = t.to_string();
    if width(r, &t, size) > room {
        while !t.is_empty() && width(r, &t, size) + size * 0.7 > room {
            t.pop();
        }
        t = t.trim_end().to_string() + "...";
    }
    let w = width(r, &t, size);
    s.over.extend(r.text(&t, at - Vec2::X * side * w / 2.0, size, col));
}
/// Broken into lines no wider than `room`.
fn lines(r: &Renderer, t: &str, size: f32, room: f32) -> Vec<String> {
    let mut v = vec![String::new()];
    for w in t.split(' ') {
        let l = v.last_mut().unwrap();
        let next = if l.is_empty() { w.to_string() } else { format!("{l} {w}") };
        if !l.is_empty() && width(r, &next, size) > room {
            v.push(w.into());
        } else {
            *l = next;
        }
    }
    v
}

/// Something he's saying, with its tail at `at`. Kept inside `on`.
pub fn bubble(r: &Renderer, t: &str, at: Vec2, on: &RECT, k: f32, fade: f32, s: &mut Scene) -> RECT {
    let size = 19.0 * k;
    let l = lines(r, t, size, 270.0 * k);
    let rows = l.len() as f32;
    let wide = l.iter().map(|l| width(r, l, size)).fold(0.0, f32::max);
    let h = Vec2::new(wide / 2.0 + 15.0 * k, l.len() as f32 * size * 0.5 + 8.0 * k);
    let c = Vec2::new(at.x.clamp(on.left as f32 + h.x + 6.0, (on.right as f32 - h.x - 6.0).max(on.left as f32 + h.x + 6.0)), (at.y - h.y - 9.0 * k).max(on.top as f32 + h.y + 6.0)).round();
    let a = |mut c: [f32; 4]| {
        c[3] *= fade;
        c
    };
    let tail = Vec2::new(at.x.clamp(c.x - h.x + 16.0 * k, c.x + h.x - 16.0 * k), c.y + h.y - 1.0 * k);
    s.over.push(panel(c + Vec2::Y * 2.0 * k, h + 1.5 * k, 15.0 * k, a([0.0, 0.0, 0.0, 0.30])));
    s.over.push(Quad::new(Q::Box, tail, Vec2::splat(6.5 * k), a(TILE)).rot(std::f32::consts::FRAC_PI_4));
    s.over.push(panel(c, h, 14.0 * k, a(TILE)));
    for (i, l) in l.iter().enumerate() {
        let y = c.y + (i as f32 - (rows - 1.0) / 2.0) * size;
        s.over.extend(r.text(l, Vec2::new(c.x, y), size, a(INK)));
    }
    let m = 14.0 * k;
    RECT { left: (c.x - h.x - m) as i32, top: (c.y - h.y - m) as i32, right: (c.x + h.x + m) as i32, bottom: (c.y + h.y + m) as i32 }
}

/// A heart that fills as you rub: `f` is how full.
pub fn ring(at: Vec2, k: f32, f: f32, s: &mut Scene) -> RECT {
    let r = 21.0 * k;
    s.over.push(Quad::new(Q::Dot, at, Vec2::splat(r + 7.0 * k), [1.0, 1.0, 1.0, 0.94]));
    for i in 0..28 {
        let on = (i as f32) < f * 28.0;
        let a = (i as f32 / 28.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        s.over.push(Quad::new(Q::Dot, at + Vec2::from_angle(a) * r, Vec2::splat(if on { 3.2 } else { 2.2 } * k), if on { [0.93, 0.30, 0.42, 1.0] } else { [0.88, 0.84, 0.82, 1.0] }));
    }
    s.over.push(Quad::new(Q::Heart, at, Vec2::splat(11.0 * k * (0.75 + 0.35 * f)), [0.93, 0.30, 0.42, 1.0]));
    let m = r + 9.0 * k;
    RECT { left: (at.x - m) as i32, top: (at.y - m) as i32, right: (at.x + m) as i32 + 1, bottom: (at.y + m) as i32 + 1 }
}

impl Card {
    pub fn new(k: f32) -> Card {
        Card { view: View::Main, rect: RECT::default(), cells: vec![], hot: 0, drawn: None, near: Instant::now(), since: Instant::now(), k, pics: HashMap::new() }
    }

    /// What's on it, and where it goes: beside him, on whichever side has the room.
    pub fn lay(&mut self, g: &Game, him: &RECT, on: &RECT) {
        self.cells = cells(self.view, g);
        let (w, h) = (340.0 * self.k, self.cells.iter().map(|c| c.r[1] + c.r[3]).fold(0.0, f32::max) * self.k + 14.0 * self.k);
        let gap = 6.0;
        let fits = |x: f32| x >= on.left as f32 + 4.0 && x + w <= on.right as f32 - 4.0;
        let (l, r) = (him.left as f32 - w - gap, him.right as f32 + gap);
        let room = him.left - on.left < on.right - him.right;
        let mut x = if room { r } else { l };
        if !fits(x) {
            x = x.clamp(on.left as f32 + 4.0, (on.right as f32 - w - 4.0).max(on.left as f32 + 4.0));
        }
        // it stays put while you're using it
        if self.rect.right > self.rect.left {
            x = self.rect.left as f32;
        }
        let mid = if self.rect.bottom > self.rect.top { self.rect.bottom as f32 - h / 2.0 } else { (him.top + him.bottom) as f32 / 2.0 };
        let y = (mid - h / 2.0).clamp(on.top as f32 + 4.0, (on.bottom as f32 - h - 4.0).max(on.top as f32 + 4.0));
        self.rect = RECT { left: x as i32, top: y as i32, right: (x + w) as i32, bottom: (y + h) as i32 };
        self.drawn = None;
    }
    pub fn holds(&self, p: Vec2) -> bool {
        let r = &self.rect;
        p.x >= r.left as f32 && p.x < r.right as f32 && p.y >= r.top as f32 && p.y < r.bottom as f32
    }
    /// The button under this point.
    pub fn at(&self, p: Vec2) -> usize {
        let q = (p - Vec2::new(self.rect.left as f32, self.rect.top as f32)) / self.k;
        self.cells.iter().find(|c| c.id != 0 && q.x >= c.r[0] && q.x < c.r[0] + c.r[2] && q.y >= c.r[1] && q.y < c.r[1] + c.r[3]).map_or(0, |c| c.id)
    }
    /// The middle of a button, for checks.
    pub fn spot(&self, id: usize) -> Option<Vec2> {
        self.cells.iter().find(|c| c.id == id).map(|c| Vec2::new(self.rect.left as f32, self.rect.top as f32) + Vec2::new(c.r[0] + c.r[2] / 2.0, c.r[1] + c.r[3] / 2.0) * self.k)
    }
    /// Pictures it still wants.
    pub fn wants(&self) -> Option<String> {
        self.cells.iter().map(|c| &c.pic).find(|p| !p.is_empty() && !self.pics.contains_key(*p)).cloned()
    }

    pub fn draw(&self, r: &Renderer, s: &mut Scene) -> RECT {
        let k = self.k;
        let o = Vec2::new(self.rect.left as f32, self.rect.top as f32);
        let z = Vec2::new((self.rect.right - self.rect.left) as f32, (self.rect.bottom - self.rect.top) as f32);
        for (g, a) in [(5.0, 0.07), (3.0, 0.10), (1.0, 0.16)] {
            s.over.push(panel(o + z / 2.0 + Vec2::Y * 3.0 * k, z / 2.0 + g * k, (18.0 + g) * k, [0.0, 0.0, 0.0, a]));
        }
        s.over.push(panel(o + z / 2.0, z / 2.0, 18.0 * k, PAPER));
        for c in &self.cells {
            let (at, h) = (o + Vec2::new(c.r[0] + c.r[2] / 2.0, c.r[1] + c.r[3] / 2.0) * k, Vec2::new(c.r[2], c.r[3]) * k / 2.0);
            let hot = c.id != 0 && c.id == self.hot;
            let left = at.x - h.x;
            if matches!(c.look, Look::Tile | Look::Row | Look::Button) {
                s.over.push(panel(at, h, 11.0 * k, if hot { TAG } else { LINE }));
                s.over.push(panel(at, h - 1.3 * k, 10.0 * k, if hot || c.look == Look::Row { HOT } else { TILE }));
            }
            let mut pic = |at: Vec2, half: f32| {
                if let Some(&t) = self.pics.get(&c.pic) {
                    let mut q = Quad::new(Q::Picture, at, Vec2::splat(half * k), [1.0; 4]);
                    q.tex = t;
                    s.over.push(q);
                }
            };
            match c.look {
                Look::Tile => {
                    let low = if c.dots.is_some() || !c.more.is_empty() { 17.0 } else { 0.0 };
                    pic(at - Vec2::Y * (10.0 + low / 2.0) * k, (c.r[3] - 34.0 - low).min(c.r[2] - 12.0) / 2.0);
                    words(r, s, &c.name, at + Vec2::Y * (h.y - (15.0 + low) * k), 0.0, 16.5 * k, h.x * 2.0 - 6.0 * k, INK);
                    if let Some(n) = c.dots {
                        for d in 0..5 {
                            s.over.push(Quad::new(Q::Dot, at + Vec2::new((d as f32 - 2.0) * 10.0 * k, h.y - 13.0 * k), Vec2::splat(3.6 * k), if d < n { TAG } else { LINE }));
                        }
                    } else if low > 0.0 {
                        words(r, s, &c.more, at + Vec2::Y * (h.y - 15.0 * k), 0.0, 14.5 * k, h.x * 2.0 - 6.0 * k, SOFT);
                    }
                }
                Look::Row => {
                    pic(Vec2::new(left + 32.0 * k, at.y), 21.0);
                    let x = left + 62.0 * k;
                    let room = h.x * 2.0 - 70.0 * k;
                    words(r, s, &c.name, Vec2::new(x, at.y - 10.0 * k), -1.0, 18.5 * k, room, INK);
                    words(r, s, &c.more, Vec2::new(x, at.y + 11.0 * k), -1.0, 15.0 * k, room, SOFT);
                }
                Look::Button => words(r, s, &c.name, at, 0.0, 16.5 * k, h.x * 2.0 - 8.0 * k, INK),
                Look::Title => {
                    let mut x = left;
                    if !c.pic.is_empty() {
                        pic(Vec2::new(left + 22.0 * k, at.y), 22.0);
                        x += 54.0 * k;
                    }
                    let up = if c.more.is_empty() { 0.0 } else { 9.0 * k };
                    words(r, s, &c.name, Vec2::new(x, at.y - up), -1.0, 22.0 * k, h.x * 2.0, INK);
                    words(r, s, &c.more, Vec2::new(x, at.y + 12.0 * k), -1.0, 15.0 * k, left + h.x * 2.0 - x, SOFT);
                }
                Look::Note => {
                    let t = if self.view == View::Tricks { catalog::TRICKS.get(self.hot.wrapping_sub(60)).map_or(c.name.as_str(), |t| t.blurb) } else { &c.name };
                    for (i, l) in lines(r, t, 15.0 * k, h.x * 2.0).iter().take(2).enumerate() {
                        words(r, s, l, at + Vec2::Y * (i as f32 * 16.0 - 8.0) * k, 0.0, 15.0 * k, h.x * 2.0, SOFT);
                    }
                }
            }
        }
        let m = (10.0 * k) as i32;
        RECT { left: self.rect.left - m, top: self.rect.top - m, right: self.rect.right + m, bottom: self.rect.bottom + m }
    }
}

/// The best thing to do with him right now: (number, picture, what, why).
fn idea(g: &Game) -> (usize, &'static str, String, &'static str) {
    if g.s.needs.food < 0.35 {
        if let Some((i, f)) = catalog::of(Cat::Food).enumerate().filter(|(_, i)| g.s.has(i.id) > 0).max_by_key(|(_, i)| g.s.has(i.id)) {
            return (100 + i, f.id, format!("Give him a {}", f.name.to_lowercase()), "He's hungry");
        }
    }
    if g.s.needs.clean < 0.3 && g.s.has("kiddie_pool") > 0 {
        return (23, "kiddie_pool", "Give him a bath".into(), "He's a bit smelly");
    }
    let (i, t) = catalog::ITEMS.iter().enumerate().filter(|(_, i)| i.cat == Cat::Toy && matches!(i.shape, Shape::Ball(_)) && !matches!(i.does, Does::Laser | Does::Wand | Does::Bubbles) && g.s.has(i.id) > 0).max_by(|a, b| liking(g, a.1.id).total_cmp(&liking(g, b.1.id))).unwrap_or((0, &catalog::ITEMS[0]));
    (200 + i, t.id, "Throw his ball".into(), if g.s.needs.energy < 0.25 { "He's tired, but he won't say no" } else { "He wants to play" })
}
fn liking(g: &Game, id: &str) -> f32 {
    catalog::get(id).map_or(0.0, |i| i.joy) + g.s.fond.get(id).copied().unwrap_or(0.0)
}

fn cells(v: View, g: &Game) -> Vec<Cell> {
    let mut out = vec![];
    let mut add = |id, look, r, pic: &str, name: &str, more: &str| out.push(Cell { id, look, r, pic: pic.into(), name: name.into(), more: more.into(), dots: None });
    const W: f32 = 312.0;
    let grid = |i: usize, n: usize, top: f32, tall: f32| {
        let w = (W - 8.0 * (n - 1) as f32) / n as f32;
        [14.0 + (i % n) as f32 * (w + 8.0), top + (i / n) as f32 * (tall + 8.0), w, tall]
    };
    if v != View::Main {
        add(BACK, Look::Button, [14.0, 14.0, 62.0, 32.0], "", "Back", "");
    }
    match v {
        View::Main => {
            add(0, Look::Title, [14.0, 14.0, 250.0, 44.0], "face", "Levi", &g.doing());
            add(SHUT, Look::Button, [298.0, 14.0, 28.0, 28.0], "", "x", "");
            let (id, pic, what, why) = idea(g);
            add(id, Look::Row, [14.0, 68.0, W, 58.0], pic, &what, why);
            add(TREAT, Look::Tile, grid(0, 4, 134.0, 88.0), "biscuit", "Treat", "");
            add(PLAY, Look::Tile, grid(1, 4, 134.0, 88.0), "plush_duck", "Play", "");
            add(TRICKS, Look::Tile, grid(2, 4, 134.0, 88.0), "trick:paw", "Tricks", "");
            if g.l.parked {
                add(1, Look::Tile, grid(3, 4, 134.0, 88.0), "trick:spin", "Get up", "");
            } else {
                add(3, Look::Tile, grid(3, 4, 134.0, 88.0), "lie", "Lie down", "");
            }
            add(9, Look::Button, [14.0, 232.0, 188.0, 36.0], "", "Levi's House", "");
            add(HIDE, Look::Button, [210.0, 232.0, 116.0, 36.0], "", "Hide or quit", "");
        }
        View::Treat => {
            add(0, Look::Title, [88.0, 14.0, 230.0, 32.0], "", "Give him a treat", "");
            let mut food: Vec<_> = catalog::of(Cat::Food).enumerate().filter(|(_, i)| g.s.has(i.id) > 0).collect();
            food.sort_by_key(|(_, i)| std::cmp::Reverse(g.s.has(i.id)));
            food.truncate(6);
            for (n, (i, f)) in food.iter().enumerate() {
                add(100 + i, Look::Tile, grid(n, 3, 56.0, 104.0), f.id, f.name, &format!("{} left", g.s.has(f.id)));
            }
            let y = 56.0 + food.len().div_ceil(3) as f32 * 112.0;
            if food.is_empty() {
                add(0, Look::Note, [14.0, y, W, 40.0], "", "He's eaten the lot. There's more in the Shop.", "");
            }
            add(SHOP, Look::Button, [14.0, y + if food.is_empty() { 46.0 } else { 0.0 }, W, 36.0], "", "Get more", "");
        }
        View::Play => {
            add(0, Look::Title, [88.0, 14.0, 230.0, 32.0], "", "Play with him", "");
            let mut toys: Vec<_> = catalog::ITEMS.iter().enumerate().filter(|(_, i)| i.cat == Cat::Toy && g.s.has(i.id) > 0).collect();
            toys.sort_by(|a, b| liking(g, b.1.id).total_cmp(&liking(g, a.1.id)));
            toys.truncate(if g.has_photos { 3 } else { 4 });
            let n = toys.len();
            for (k, (i, t)) in toys.into_iter().enumerate() {
                add(200 + i, Look::Tile, grid(k, 3, 56.0, 92.0), t.id, t.name.trim_start_matches("The "), "");
            }
            add(20, Look::Tile, grid(n, 3, 56.0, 92.0), "crate_den", "Hide and seek", "");
            add(25, Look::Tile, grid(n + 1, 3, 56.0, 92.0), "dig", "Dig a hole", "");
            if g.has_photos {
                add(21, Look::Tile, grid(n + 2, 3, 56.0, 92.0), "find_photo_cat", "Fetch a photo", "");
            }
            let all = n + 2 + g.has_photos as usize;
            add(TOYBOX, Look::Button, [14.0, 56.0 + all.div_ceil(3) as f32 * 100.0, W, 36.0], "", "See all his toys", "");
        }
        View::Tricks => {
            add(0, Look::Title, [88.0, 14.0, 230.0, 32.0], "", "Ask for a trick", "");
            for (i, t) in catalog::TRICKS.iter().enumerate() {
                add(60 + i, Look::Tile, grid(i, 4, 56.0, 106.0), &format!("trick:{}", t.id), t.name, "");
            }
            add(0, Look::Note, [14.0, 284.0, W, 36.0], "", "Click one and he'll have a go. Five dots means he knows it.", "");
        }
        View::Hide => {
            add(0, Look::Title, [88.0, 14.0, 230.0, 32.0], "", "Hide or quit", "");
            let key = if cfg!(windows) { "Ctrl+Alt+L" } else { "Control+Option+L" };
            add(7, Look::Button, [14.0, 56.0, W, 40.0], "", "Hide him for an hour", "");
            add(6, Look::Button, [14.0, 104.0, W, 40.0], "", "Hide him until I call", "");
            add(10, Look::Button, [14.0, 152.0, W, 40.0], "", "Quit Levi", "");
            add(0, Look::Note, [14.0, 200.0, W, 36.0], "", &if crate::win::hotkey() { format!("{key} hides him in a hurry. Press it again and he's back.") } else { "To get him back, right-click his icon by the clock.".into() }, "");
        }
    }
    if v == View::Tricks {
        for c in &mut out {
            c.dots = c.pic.strip_prefix("trick:").map(|t| dots(g.s.tricks.get(t).copied().unwrap_or(0.0)));
        }
    }
    out
}
/// How well he knows a trick, out of five.
pub fn dots(know: f32) -> usize {
    if know >= 1.0 { 5 } else { ((know * 5.0 + 0.01) as usize).clamp((know > 0.0) as usize, 4) }
}
