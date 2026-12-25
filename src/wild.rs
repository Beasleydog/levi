//! The wild animals that wander across the screen now and then, and what becomes of them.
//! Each has its own small skeleton (assets/wild.txt, made by art/wild.py), moved here by hand:
//! hops, gallops, waddles and slithers, then limp once he's got it.

use crate::rag::{Hold, Rag};
use crate::render::{cam, Draw, Library, Quad, Scene, Sprite, Q};
use crate::win::RECT;
use crate::world::{Rng, World};
use glam::{Mat4, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::OnceLock;

/// The most joints any of them has.
pub const J: usize = 23;
pub type Bones = [(Vec3, Quat); J];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gait {
    Hop,
    Gallop,
    Trot,
    Bird,
    Slither,
}

pub struct Kind {
    pub id: &'static str,
    pub name: &'static str,
    eyes: &'static str,
    dead: &'static str,
    pub gait: Gait,
    pub size: f32,
    /// ambling and running for its life, units a second
    amble: f32,
    pub run: f32,
    /// how far a foot reaches, how high it hops, how high the feet lift
    sweep: f32,
    hop: f32,
    step: f32,
    /// half as thick as it is, lying down
    pub thick: f32,
    back: bool,
    /// how often this one, against the others
    pub often: f32,
    pub coins: u32,
}

#[rustfmt::skip]
pub static KINDS: [Kind; 11] = [
    Kind { id: "bunny", name: "Bunny", eyes: "bunny_eyes", dead: "bunny_dead", gait: Gait::Hop, size: 1.0, amble: 0.9, run: 2.9, sweep: 0.20, hop: 0.13, step: 0.05, thick: 0.10, back: false, often: 1.4, coins: 4 },
    Kind { id: "squirrel", name: "Squirrel", eyes: "squirrel_eyes", dead: "squirrel_dead", gait: Gait::Hop, size: 1.1, amble: 1.0, run: 3.0, sweep: 0.17, hop: 0.07, step: 0.03, thick: 0.07, back: false, often: 1.4, coins: 4 },
    Kind { id: "mouse", name: "Mouse", eyes: "mouse_eyes", dead: "mouse_dead", gait: Gait::Trot, size: 1.35, amble: 0.9, run: 2.4, sweep: 0.075, hop: 0.006, step: 0.014, thick: 0.05, back: true, often: 1.2, coins: 3 },
    Kind { id: "raccoon", name: "Raccoon", eyes: "raccoon_eyes", dead: "raccoon_dead", gait: Gait::Gallop, size: 1.0, amble: 0.7, run: 2.7, sweep: 0.26, hop: 0.05, step: 0.06, thick: 0.13, back: false, often: 0.9, coins: 5 },
    Kind { id: "skunk", name: "Skunk", eyes: "skunk_eyes", dead: "skunk_dead", gait: Gait::Trot, size: 1.05, amble: 0.5, run: 2.0, sweep: 0.15, hop: 0.012, step: 0.035, thick: 0.10, back: false, often: 0.7, coins: 5 },
    Kind { id: "fox", name: "Fox", eyes: "fox_eyes", dead: "fox_dead", gait: Gait::Gallop, size: 0.95, amble: 0.9, run: 3.3, sweep: 0.42, hop: 0.07, step: 0.09, thick: 0.10, back: false, often: 0.7, coins: 6 },
    Kind { id: "deer", name: "Deer", eyes: "deer_eyes", dead: "deer_dead", gait: Gait::Gallop, size: 0.78, amble: 1.0, run: 3.4, sweep: 0.80, hop: 0.16, step: 0.20, thick: 0.14, back: false, often: 0.5, coins: 8 },
    Kind { id: "snake", name: "Snake", eyes: "snake_eyes", dead: "snake_dead", gait: Gait::Slither, size: 1.0, amble: 0.55, run: 1.5, sweep: 1.0, hop: 0.0, step: 0.0, thick: 0.034, back: false, often: 0.9, coins: 5 },
    Kind { id: "frog", name: "Frog", eyes: "frog_eyes", dead: "frog_dead", gait: Gait::Hop, size: 1.15, amble: 0.8, run: 2.1, sweep: 0.16, hop: 0.20, step: 0.02, thick: 0.05, back: true, often: 0.9, coins: 3 },
    Kind { id: "duck", name: "Duck", eyes: "duck_eyes", dead: "duck_dead", gait: Gait::Bird, size: 1.0, amble: 0.5, run: 1.9, sweep: 0.10, hop: 0.012, step: 0.04, thick: 0.10, back: true, often: 0.9, coins: 4 },
    Kind { id: "turkey", name: "Turkey", eyes: "turkey_eyes", dead: "turkey_dead", gait: Gait::Bird, size: 0.85, amble: 0.6, run: 2.5, sweep: 0.22, hop: 0.02, step: 0.08, thick: 0.17, back: true, often: 0.6, coins: 6 },
];
impl Kind {
    /// How big it is once he's got it: small enough to carry about, whatever it was.
    fn mini(&self) -> f32 {
        let r = &rig(self).rest;
        let long = |f: fn(&Vec3) -> f32| r.iter().map(f).fold(f32::MIN, f32::max) - r.iter().map(f).fold(f32::MAX, f32::min);
        let l = long(|p| p.y).max(long(|p| p.z)) * self.size;
        self.size * ((0.18 + 0.28 * l) / l).clamp(if self.gait == Gait::Slither { 0.55 } else { 0.42 }, 0.85)
    }
    pub fn thick(&self) -> f32 {
        self.thick * self.size
    }
}
pub fn get(id: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|k| k.id == id)
}

struct Rig {
    rest: Vec<Vec3>,
    /// how far its skin goes from each joint
    reach: OnceLock<Vec<f32>>,
}
fn rig(k: &Kind) -> &'static Rig {
    static ALL: OnceLock<Vec<(String, Rig)>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        include_str!("../assets/wild.txt")
            .lines()
            .map(|l| {
                let mut w = l.split(' ');
                let name = w.next().unwrap_or("").to_string();
                let rest = w.skip(1).map(|p| { let mut f = p.split(',').map(|x| x.parse().unwrap_or(0.0)); let mut n = || f.next().unwrap_or(0.0); Vec3::new(n(), n(), n()) }).collect();
                (name, Rig { rest, reach: OnceLock::new() })
            })
            .collect()
    });
    &all.iter().find(|r| r.0 == k.id).expect("every kind has a skeleton").1
}
/// Measure it up, once, the first time one of them comes along.
pub fn measure(k: &Kind, lib: &Library) {
    let r = rig(k);
    r.reach.get_or_init(|| {
        let mut far = vec![0.02f32; r.rest.len()];
        for m in [k.id, k.eyes] {
            let Some((v, _)) = lib.bytes(m) else { continue };
            for b in v.chunks_exact(32) {
                let f = |i: usize| f32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap());
                let p = Vec3::new(f(0), f(1), f(2));
                for q in 0..4 {
                    if b[28 + q] > 60 {
                        let j = b[24 + q] as usize;
                        far[j] = far[j].max(p.distance(r.rest[j]) + b[20] as f32 / 255.0 * 0.075);
                    }
                }
            }
        }
        far
    });
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
fn rx(a: f32) -> Quat { Quat::from_rotation_x(a) }
fn ry(a: f32) -> Quat { Quat::from_rotation_y(a) }
fn rz(a: f32) -> Quat { Quat::from_rotation_z(a) }
/// Turn `a` to point along `b`.
fn arc(a: Vec3, b: Vec3) -> Quat {
    Quat::from_rotation_arc(a.normalize_or(Vec3::NEG_Y), b.normalize_or(Vec3::NEG_Y))
}

/// How it's holding itself, before the legs are worked out.
#[derive(Clone, Copy, Default)]
struct Stance {
    lift: f32,
    /// nose up, leaning over, back humped, curled sideways
    pitch: f32,
    roll: f32,
    arch: f32,
    bend: f32,
    neck: f32,
    head: f32,
    look: f32,
    /// head tipped over
    tip: f32,
    jaw: f32,
    ear: f32,
    tail: f32,
    wag: f32,
    /// wings: open, and up or down
    open: f32,
    flap: f32,
    foot: [Vec3; 4],
    toe: [f32; 4],
    /// legs just hang this way instead
    hang: Option<[Vec3; 4]>,
}

/// Bend a leg so its foot gets to where it's wanted.
fn leg(r: &[Vec3], j: usize, at: Vec3, body: Quat, foot: Vec3, toe: f32, hang: Option<Vec3>, out: &mut Bones) {
    let (a0, b0, c0) = (r[j], r[j + 1], r[j + 2]);
    let (u, v) = (b0 - a0, c0 - b0);
    if let Some(d) = hang {
        let k = |x: Vec3, s: f32| arc(x, x.normalize_or_zero().lerp(d.normalize_or_zero(), s));
        let (q1, q2) = (k(u, 0.80), k(v, 0.90));
        out[j] = (at, body * q1);
        out[j + 1] = (at + body * q1 * u, body * q2);
        out[j + 2] = (out[j + 1].0 + body * q2 * v, body * arc(Vec3::new(0.0, -0.35, 1.0), Vec3::new(0.0, -0.35, 1.0).lerp(d, 0.75)));
        return;
    }
    let (l1, l2) = (u.length(), v.length());
    let to = c0 + foot;
    let d = to - at;
    let len = d.length().clamp((l1 - l2).abs() + 1e-4, (l1 + l2) * 0.998);
    let dir = d.normalize_or(Vec3::NEG_Y);
    let straight = (c0 - a0).normalize_or(Vec3::NEG_Y);
    let pole = body * (u - straight * u.dot(straight)).normalize_or(Vec3::Z);
    let pole = (pole - dir * pole.dot(dir)).normalize_or(Vec3::Z);
    let x = (l1 * l1 - l2 * l2 + len * len) / (2.0 * len);
    let knee = at + dir * x + pole * (l1 * l1 - x * x).max(0.0).sqrt();
    let end = at + dir * len;
    out[j] = (at, arc(u, knee - at));
    out[j + 1] = (knee, arc(v, end - knee));
    out[j + 2] = (end, rx(toe));
}

fn quad(r: &[Vec3], s: &Stance) -> Bones {
    let mut o = [(Vec3::ZERO, Quat::IDENTITY); J];
    let b = rx(-s.pitch) * rz(s.roll);
    let (hips, chest) = (b * ry(-s.bend) * rx(-s.arch), b * ry(s.bend) * rx(s.arch));
    let mid = r[1] + Vec3::Y * s.lift;
    o[1] = (mid, b);
    o[0] = (mid + hips * (r[0] - r[1]), hips);
    o[2] = (mid + chest * (r[2] - r[1]), chest);
    let level = rx(-s.pitch * 0.35) * rz(s.roll * 0.4);
    let neck = level * ry(s.look * 0.45 + s.bend) * rx(s.arch * 0.3 - s.neck) * rz(s.tip * 0.5);
    o[3] = (o[2].0 + chest * (r[3] - r[2]), neck);
    let head = level * ry(s.look + s.bend) * rx(s.arch * 0.2 - s.neck * 0.35 - s.head) * rz(s.tip);
    o[4] = (o[3].0 + neck * (r[4] - r[3]), head);
    o[5] = (o[4].0 + head * (r[5] - r[4]), head * rx(s.jaw));
    for (i, e) in [(6, 1.0), (7, -1.0f32)] {
        o[i] = (o[4].0 + head * (r[i] - r[4]), head * rx(-s.ear) * rz(-e * s.ear * 0.25));
    }
    let mut q = hips * rx(s.pitch.min(0.0) * 0.5);
    for i in 8..11 {
        let (p, from) = if i == 8 { (0, hips) } else { (i - 1, q) };
        q = q * rx(s.tail * 0.5) * ry(s.wag * 0.5);
        o[i] = (o[p].0 + from * (r[i] - r[p]), q);
    }
    for i in 0..4 {
        let j = 11 + i * 3;
        let (p, q) = if i < 2 { (2, chest) } else { (0, hips) };
        leg(r, j, o[p].0 + q * (r[j] - r[p]), b, s.foot[i], s.toe[i], s.hang.map(|h| h[i]), &mut o);
    }
    o
}

fn bird(r: &[Vec3], s: &Stance) -> Bones {
    let mut o = [(Vec3::ZERO, Quat::IDENTITY); J];
    let b = rx(-s.pitch) * rz(s.roll);
    o[0] = (r[0] + Vec3::Y * s.lift, b);
    let at = |o: &Bones, p: usize, i: usize| o[p].0 + o[p].1 * (r[i] - r[p]);
    let level = rx(-s.pitch * 0.2);
    o[1] = (at(&o, 0, 1), level * rx(s.neck) * ry(s.look * 0.3));
    o[2] = (at(&o, 1, 2), level * rx(s.neck * 0.3 - s.head * 0.5) * ry(s.look * 0.6));
    o[3] = (at(&o, 2, 3), level * rx(-s.head) * ry(s.look));
    o[4] = (at(&o, 0, 4), b * rx(s.tail) * ry(s.wag));
    for (i, e) in [(5, 1.0f32), (7, -1.0)] {
        let q = b * rz(e * s.flap) * ry(-e * s.open) ;
        o[i] = (at(&o, 0, i), q);
        o[i + 1] = (at(&o, i, i + 1), q * rz(e * s.flap * 0.6) * ry(-e * s.open * 0.25));
    }
    for i in 0..2 {
        let j = 9 + i * 3;
        let p = at(&o, 0, j);
        leg(r, j, p, b, s.foot[i], s.toe[i], s.hang.map(|h| h[i]), &mut o);
    }
    o
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Is {
    /// trotting along, minding its own business
    Ambling,
    Looking,
    Running,
    /// in his mouth, or in your hand
    Held,
    Down,
}

pub struct Critter {
    pub id: u32,
    pub kind: &'static Kind,
    pub is: Is,
    pub pos: Vec2,
    pub y: f32,
    pub yaw: f32,
    pub vel: Vec2,
    phase: f32,
    t: f32,
    pub age: f32,
    /// places it means to go, the last one off the screen
    way: Vec<Vec2>,
    /// he's about to land on it
    pub frozen: f32,
    look: f32,
    /// where a snake's head has been, newest last, and how far it had gone
    trail: Vec<(Vec2, f32)>,
    gone_far: f32,
    grip: (Vec3, Quat),
    rag: Option<Box<Rag>>,
    /// 0 to 1 as it goes from full size to pocket size
    shrunk: f32,
    bones: Bones,
    from: Bones,
    blend: f32,
    pub by_hand: bool,
    pub sprite: Option<Sprite>,
    pub stale: bool,
    pub gone: bool,
}

impl Critter {
    fn new(id: u32, kind: &'static Kind, way: Vec<Vec2>, rng: &mut Rng) -> Critter {
        let (a, b) = (way[0], way[1]);
        let d = (b - a).normalize_or(Vec2::X);
        let mut c = Critter { id, kind, is: Is::Ambling, pos: a, y: 0.0, yaw: d.x.atan2(d.y), vel: Vec2::ZERO, phase: rng.f(), t: 0.0, age: 0.0, way: way[1..].to_vec(), frozen: 0.0, look: 0.0, trail: vec![], gone_far: 0.0, grip: (Vec3::ZERO, Quat::IDENTITY), rag: None, shrunk: 0.0, bones: [(Vec3::ZERO, Quat::IDENTITY); J], from: [(Vec3::ZERO, Quat::IDENTITY); J], blend: 1.0, by_hand: false, sprite: None, stale: true, gone: false };
        c.trail = (0..2).map(|i| (a - d * 2.4 * (1 - i) as f32, 2.4 * i as f32)).collect();
        c.gone_far = 2.4;
        c.pose();
        c
    }
    /// One standing for its picture: going this fast, or with him having got it.
    pub fn sat(kind: &'static Kind, is: Is, speed: f32, phase: f32, yaw: f32) -> Critter {
        let d = Vec2::new(yaw.sin(), yaw.cos());
        let mut c = Critter::new(1, kind, vec![Vec2::ZERO, d * 9.0], &mut Rng(7));
        (c.is, c.phase, c.yaw, c.vel, c.gone_far) = (is, phase, yaw, d * speed, 2.4);
        c.trail = (0..60).map(|i| { let s = i as f32 * 0.041; (d * (s - 2.4) + Vec2::new(d.y, -d.x) * (s * TAU / 0.62).sin() * 0.105, s) }).collect();
        if !c.alive() {
            c.is = Is::Ambling;
            c.vel = Vec2::ZERO;
            c.pose();
            c.grab(Vec3::new(0.0, 0.62, 0.0), ry(yaw - FRAC_PI_2));
            c.settle(1.5);
            if is == Is::Down {
                c.drop();
                c.settle(3.0);
            }
        }
        c.pose();
        c
    }
    fn settle(&mut self, s: f32) {
        for _ in 0..(s * 60.0) as usize {
            self.step(1.0 / 60.0, Vec2::ZERO, false, &mut Rng(1));
        }
    }
    /// Hanging still from here, for pictures.
    pub fn hung(kind: &'static Kind, at: Vec3, turn: Quat) -> Critter {
        let mut c = Critter::sat(kind, Is::Looking, 0.0, 0.3, 0.0);
        c.grab(at, turn);
        c.settle(2.0);
        c
    }
    /// How big it is right now.
    fn z(&self) -> f32 {
        self.kind.size + (self.kind.mini() - self.kind.size) * ease(self.shrunk)
    }
    pub fn alive(&self) -> bool {
        !matches!(self.is, Is::Held | Is::Down)
    }
    pub fn moving(&self) -> bool {
        self.is != Is::Down || self.blend < 1.0 || self.rag.as_ref().is_some_and(|r| !r.asleep)
    }
    /// The middle of it.
    pub fn at(&self) -> Vec3 {
        self.bones[match self.kind.gait { Gait::Bird => 0, Gait::Slither => 6, _ => 1 }].0
    }
    fn become_(&mut self, is: Is) {
        (self.is, self.t, self.from, self.blend) = (is, 0.0, self.bones, 0.0);
        self.stale = true;
    }
    /// Got it.
    pub fn grab(&mut self, at: Vec3, turn: Quat) {
        let v = Vec3::new(self.vel.x, 0.0, self.vel.y);
        self.become_(Is::Held);
        let r = self.rag.get_or_insert_with(|| Box::new(Rag::new(self.kind, &rig(self.kind).rest, &self.bones, v)));
        r.grab();
        self.grip = (at, turn);
        self.vel = Vec2::ZERO;
    }
    /// Whatever has hold of it is here now, facing this way.
    pub fn carry(&mut self, at: Vec3, turn: Quat) {
        self.grip = (at, turn);
    }
    pub fn drop(&mut self) {
        if let Some(r) = &mut self.rag {
            r.let_go();
        }
        let m = self.at();
        self.pos = Vec2::new(m.x, m.z);
        (self.is, self.t, self.stale) = (Is::Down, 0.0, true);
    }

    fn step(&mut self, dt: f32, levi: Vec2, chased: bool, rng: &mut Rng) {
        self.t += dt;
        self.age += dt;
        self.blend = (self.blend + dt / 0.16).min(1.0);
        match self.is {
            Is::Held | Is::Down => {
                self.shrunk = (self.shrunk + dt / 0.4).min(1.0);
                let (z, k) = (self.z(), self.kind);
                let to = (self.is == Is::Held).then_some(Hold { at: self.grip.0, turn: self.grip.1, by_hand: self.by_hand });
                let Some(r) = &mut self.rag else { return };
                if r.asleep && to.is_none() && self.blend >= 1.0 {
                    return;
                }
                r.step(k, &rig(k).rest, z, to, dt);
                self.pose();
                let m = self.at();
                self.pos = Vec2::new(m.x, m.z);
                return;
            }
            _ => {
                let near = self.pos.distance(levi);
                if self.is != Is::Running && chased && near < 2.3 {
                    // straight for the way out
                    self.is = Is::Running;
                    self.t = 0.0;
                    let out = *self.way.last().unwrap();
                    self.way = vec![out];
                }
                let to = self.way[0] - self.pos;
                let top = match self.is {
                    Is::Running => self.kind.run,
                    Is::Looking => 0.0,
                    _ => self.kind.amble * if self.age < 1.5 { 1.4 } else { 1.0 },
                };
                self.frozen = (self.frozen - dt).max(0.0);
                let top = if self.frozen > 0.0 { top * 0.25 } else { top };
                let mut want = to.x.atan2(to.y);
                if self.is == Is::Running {
                    // zigzags, and leans away from him
                    want += (self.t * 3.4 + self.phase).sin() * 0.45;
                }
                let turn = crate::body::wrap(want - self.yaw);
                self.yaw += turn.clamp(-6.0 * dt, 6.0 * dt) * (1.0 - (-dt * 60.0).exp()).max(0.6);
                let sp = self.vel.length();
                let sp = sp + (top * (1.0 - turn.abs() * 0.25).max(0.3) - sp).clamp(-9.0 * dt, 7.0 * dt);
                // frogs and the like only get anywhere while they're in the air
                let surge = if self.kind.id == "frog" { if (0.28..0.72).contains(&self.phase) { 1.9 } else { 0.18 } } else { 1.0 };
                let dir = Vec2::new(self.yaw.sin(), self.yaw.cos());
                self.vel = dir * sp;
                self.pos += dir * sp * surge * dt;
                let far = sp * dt;
                let duty = self.duty(sp);
                let hz = if sp < 0.05 { 0.0 } else { (sp * duty / (self.kind.sweep * self.kind.size)).clamp(1.1, 6.5) };
                self.phase = (self.phase + hz * dt).fract();
                if self.kind.gait == Gait::Slither {
                    self.gone_far += far;
                    let wig = (self.gone_far * TAU / 0.62).sin() * 0.105;
                    self.trail.push((self.pos + Vec2::new(dir.y, -dir.x) * wig, self.gone_far));
                    let keep = self.gone_far - 2.0;
                    while self.trail.len() > 3 && self.trail[1].1 < keep {
                        self.trail.remove(0);
                    }
                }
                let look = if self.is == Is::Looking { ((self.t * 1.7).sin() + (self.t * 0.6 + 1.0).sin()) * 0.45 } else { 0.0 };
                self.look += (look - self.look) * (1.0 - (-dt * 7.0).exp());
                if self.is == Is::Looking && self.t > 1.3 + self.phase * 1.4 {
                    (self.is, self.t) = (Is::Ambling, 0.0);
                } else if to.length() < 0.25 {
                    if self.way.len() > 1 {
                        self.way.remove(0);
                        if rng.chance(0.8) {
                            (self.is, self.t) = (Is::Looking, 0.0);
                        }
                    } else {
                        self.gone = true;
                    }
                }
            }
        }
        self.pose();
    }

    /// The part of each stride a foot spends on the floor.
    fn duty(&self, sp: f32) -> f32 {
        let fast = ease((sp / self.kind.run - 0.25) / 0.5);
        match self.kind.gait {
            Gait::Hop => 0.34,
            Gait::Gallop => 0.60 - 0.28 * fast,
            _ => 0.62 - 0.12 * fast,
        }
    }

    fn stance(&self) -> Stance {
        let k = self.kind;
        let sp = self.vel.length();
        let go = ease(sp / (k.amble * 0.6));
        let fast = ease((sp / k.run - 0.25) / 0.5);
        let p = self.phase;
        let duty = self.duty(sp);
        let mut s = Stance { look: self.look, ..Default::default() };
        let hop = k.gait == Gait::Hop;
        let bound = hop || k.gait == Gait::Gallop && fast > 0.0;
        let gallop = if hop { 1.0 } else { fast };
        for i in 0..4 {
            // where in the stride each foot is: bounding, or one pair of corners at a time
            let g = match k.gait {
                Gait::Hop => [0.50, 0.57, 0.0, 0.04][i],
                Gait::Gallop => {
                    let (a, b) = ([0.42, 0.53, 0.0, 0.11][i], [0.0, 0.5, 0.62, 0.12][i]);
                    a * fast + b * (1.0 - fast)
                }
                Gait::Bird => [0.0, 0.5, 0.0, 0.0][i],
                _ => [0.0, 0.5, 0.5, 0.0][i],
            };
            let q = (p - g).rem_euclid(1.0);
            let (z, y, toe) = if q < duty {
                let u = q / duty;
                (0.5 - u, 0.0, 0.55 * ease((u - 0.65) / 0.35))
            } else {
                let u = (q - duty) / (1.0 - duty);
                (ease(u) - 0.5, (u * PI).sin(), 0.55 * (1.0 - ease(u * 2.2)) + 0.75 * (u * PI).sin() * (1.0 - u))
            };
            s.foot[i] = Vec3::new(0.0, (y * k.step) * (0.6 + 0.4 * fast), z * k.sweep) * go;
            s.toe[i] = toe * go;
        }
        if bound {
            let w = p * TAU;
            let air = (w - 0.55 * PI).sin().max(0.0).powf(0.8);
            s.lift = k.hop * air * go * gallop;
            for f in &mut s.foot {
                f.y += s.lift * 0.75;
            }
            s.pitch = (w - 0.12 * PI).sin() * 0.20 * go * gallop;
            s.arch = (w.cos() * 0.26 - 0.02) * go * gallop;
            s.ear = (0.5 * fast + 0.18 * (w + 0.8).sin()) * go * if k.id == "bunny" { 1.0 } else { 0.5 };
            s.head = -s.pitch * 0.4;
            s.tail = (w - 0.8).sin() * 0.16 * go;
        }
        if k.gait == Gait::Trot || k.gait == Gait::Gallop {
            let calm = 1.0 - gallop;
            s.lift += (p * TAU * 2.0).cos().abs() * k.hop * 0.5 * go * calm;
            s.roll = (p * TAU).sin() * if k.id == "skunk" { 0.11 } else { 0.04 } * go * calm;
            s.bend = (p * TAU).cos() * 0.07 * go * calm;
            s.wag = (p * TAU + 0.8).sin() * 0.22 * go;
        }
        // standing about: breathing, sniffing, twitching
        let idle = 1.0 - go;
        let t = self.age;
        s.lift += (t * 5.0).sin() * 0.002 * idle;
        s.head += ((t * 13.0).sin() * 0.03 + 0.05) * idle;
        s.ear += ((t * 2.3).sin() * (t * 7.9).sin()).max(0.0) * 0.35 * idle;
        s.wag += (t * 2.1).sin() * 0.15 * idle;
        match k.id {
            "squirrel" => s.tail += (t * 9.0).sin().max(0.0) * 0.16 * idle,
            "deer" => {
                s.neck += 0.22 * fast - 0.03;
                s.tail += 1.1 * fast;
            }
            "fox" => s.neck -= 0.28 * fast,
            "skunk" => s.tail += 0.12 * (p * TAU * 2.0).sin() * go,
            _ => {}
        }
        if k.gait == Gait::Bird {
            // the head stays put while the body catches it up
            let u = (p * 2.0).fract();
            let bob = if u < 0.7 { 0.5 - u / 0.7 } else { ease((u - 0.7) / 0.3) - 0.5 };
            s.neck = bob * 0.42 * go + 0.20 * fast;
            s.roll = (p * TAU).sin() * if k.id == "duck" { 0.13 } else { 0.05 } * go;
            s.pitch = -0.16 * fast;
            s.lift = (p * TAU * 2.0).cos().abs() * k.hop * go;
            s.open = 1.25 * fast + 0.02;
            s.flap = (t * 25.0).sin() * 0.85 * fast + 0.25 * fast;
            s.wag = (t * 11.0).sin() * 0.10 * (1.0 - fast);
            s.tail = 0.12 * fast;
        }
        s
    }

    fn pose(&mut self) {
        let k = self.kind;
        let r = &rig(k).rest;
        let z = k.size;
        let mut o = [(Vec3::ZERO, Quat::IDENTITY); J];
        // local bones, turned by `w` about `pivot`, which goes to `at`
        let put = |l: &Bones, w: Quat, pivot: Vec3, at: Vec3, o: &mut Bones| {
            for i in 0..r.len().min(J) {
                o[i] = (at + w * ((l[i].0 - pivot) * z), w * l[i].1);
            }
        };
        if let Some(g) = self.rag.as_ref().filter(|_| !self.alive()) {
            g.bones(k, r, &mut o);
        } else if k.gait == Gait::Slither {
            self.snake(r, &mut o);
        } else {
            let body = |s: &Stance| if k.gait == Gait::Bird { bird(r, s) } else { quad(r, s) };
            let l = body(&self.stance());
            put(&l, ry(self.yaw), Vec3::ZERO, Vec3::new(self.pos.x, self.y, self.pos.y), &mut o);
        }
        if self.blend < 1.0 {
            let u = ease(self.blend);
            for i in 0..J {
                // the joints are already where they should be: only the turning is eased
                o[i].1 = self.from[i].1.slerp(o[i].1, u);
            }
        }
        self.bones = o;
        self.stale = true;
    }

    fn snake(&self, r: &[Vec3], o: &mut Bones) {
        const N: usize = 18;
        let seg = r[0].z - r[1].z;
        let mut p = [Vec3::ZERO; N];
        let sp = self.vel.length();
        let up = (1.0 - ease(sp / 0.35)) * 0.16 + 0.015;
        let mut j = self.trail.len() - 1;
        for (i, p) in p.iter_mut().enumerate() {
            let s = self.gone_far - i as f32 * seg * 0.97;
            while j > 1 && self.trail[j - 1].1 > s {
                j -= 1;
            }
            let (a, b) = (self.trail[j - 1], self.trail[j]);
            let q = a.0.lerp(b.0, ((s - a.1) / (b.1 - a.1).max(1e-5)).clamp(-9.0, 1.0));
            let h = up * (1.0 - i as f32 / 4.0).max(0.0).powi(2);
            *p = Vec3::new(q.x, 0.034 + h, q.y);
        }
        for i in 0..N {
            let d = p[i.saturating_sub(1)] - p[(i + 1).min(N - 1)];
            let d = d.normalize_or(Vec3::Z);
            o[i] = (p[i], ry(d.x.atan2(d.z)) * rx(-d.y.clamp(-1.0, 1.0).asin()));
        }
        let f = ry(self.yaw + self.look).slerp(o[0].1, 0.65);
        o[18] = (p[0] + o[0].1 * (r[18] - r[0]), f);
        // in and out goes the tongue
        let flick = (((self.age * 1.3).fract() - 0.55) * 9.0).clamp(0.0, 1.0) * (0.75 + 0.25 * (self.age * 46.0).sin());
        o[19] = (o[18].0 + f * (r[19] - r[18] - Vec3::Z * 0.105 * (1.0 - flick)), f * rx((self.age * 46.0).sin() * 0.25));
    }

    pub fn draws(&self, out: &mut Scene) {
        let shells = if self.kind.gait == Gait::Slither || self.kind.id == "frog" { 0 } else { 14 };
        for (m, n) in [(self.kind.id, shells), (if self.alive() { self.kind.eyes } else { self.kind.dead }, 0)] {
            let mut d = Draw::new(m, Mat4::IDENTITY);
            d.shells = n;
            d.wild = true;
            out.draws.push(d);
        }
    }
    /// Its bones, for the renderer.
    pub fn skin(&self, out: &mut Vec<Mat4>) {
        let r = &rig(self.kind).rest;
        out.resize(crate::render::WILD, Mat4::IDENTITY);
        let z = Vec3::splat(self.z());
        for (i, r) in r.iter().enumerate().take(J) {
            out.push(Mat4::from_scale_rotation_translation(z, self.bones[i].1, self.bones[i].0) * Mat4::from_translation(-*r));
        }
    }
    #[cfg(test)]
    pub fn stretched(&self) -> f32 {
        self.rag.as_ref().filter(|_| self.shrunk >= 1.0).map_or(0.0, |r| r.stretched(&rig(self.kind).rest, self.z()))
    }
    fn joints(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        let r = rig(self.kind);
        let far = r.reach.get();
        let z = self.z();
        (0..r.rest.len().min(J)).map(move |i| (self.bones[i].0, far.map_or(0.15, |f| f[i]) * z))
    }
    pub fn rect(&self, w: &World) -> RECT {
        let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN);
        for (p, r) in self.joints() {
            let c = w.to_screen(p);
            lo = lo.min(c - r * w.ppu);
            hi = hi.max(c + r * w.ppu);
            let c = w.to_screen(Vec3::new(p.x, 0.0, p.z));
            lo = lo.min(c - 0.10 * w.ppu);
            hi = hi.max(c + 0.10 * w.ppu);
        }
        RECT { left: lo.x.floor() as i32 - 2, top: lo.y.floor() as i32 - 2, right: hi.x.ceil() as i32 + 2, bottom: hi.y.ceil() as i32 + 2 }
    }
    pub fn shadow(&self, w: &World, out: &mut Scene) {
        let every = if self.kind.gait == Gait::Slither { 2 } else { 1 };
        let n = match self.kind.gait { Gait::Slither => 18, Gait::Bird => 1, _ => 3 };
        for i in (0..n).step_by(every) {
            let p = self.bones[i].0;
            let r = if n == 18 { 0.085 } else { (self.kind.thick * self.z() * 1.7).max(0.05) };
            let up = if !self.alive() { (p.y - self.kind.thick * self.z()).max(0.0) } else { (p.y - rig(self.kind).rest[i].y * self.kind.size).max(0.0) };
            w.shadow(Vec3::new(p.x, up, p.z), r, if n == 3 { 0.24 } else { 0.36 }, out);
        }
    }
    pub fn hit(&self, w: &World, px: Vec2) -> bool {
        self.joints().any(|(p, r)| w.to_screen(p).distance(px) < (r * 0.75).clamp(0.05, 0.16) * w.ppu)
    }
}

/// A patch of cartoon blood on the floor.
pub struct Stain {
    pub id: u32,
    pub whose: u32,
    /// where, how big, which way round, and when it landed
    pub spots: Vec<(Vec2, f32, f32, f32)>,
    pub age: f32,
    pub sprite: Option<Sprite>,
    drawn: f32,
    pub gone: bool,
}
const STAYS: f32 = 50.0;
pub const RED: [f32; 4] = [0.86, 0.07, 0.10, 1.0];

impl Stain {
    fn fade(&self) -> f32 {
        ((STAYS - self.age) / 6.0).clamp(0.0, 1.0)
    }
    /// Does it look any different from last time?
    pub fn due(&mut self) -> bool {
        let young = self.spots.iter().any(|s| self.age - s.3 < 0.3);
        let f = (self.fade() * 20.0).round() + self.spots.len() as f32 * 100.0;
        young | (std::mem::replace(&mut self.drawn, f) != f)
    }
    pub fn scene(&self, w: &World, out: &mut Scene) -> RECT {
        let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN);
        for &(p, r, rot, born) in &self.spots {
            let c = w.to_screen(Vec3::new(p.x, 0.0, p.y));
            let k = ease((self.age - born) / 0.14 + 0.3) * r * w.ppu;
            let h = Vec2::new(k, k * 0.62);
            let mut q = Quad::new(Q::Splat, c, h, [RED[0] * 0.86, RED[1], RED[2], 0.92 * self.fade()]);
            q.uv = [rot, 0.0, rot + 1.0, 1.0];
            out.under.push(q);
            lo = lo.min(c - h);
            hi = hi.max(c + h);
        }
        RECT { left: lo.x.floor() as i32 - 1, top: lo.y.floor() as i32 - 1, right: hi.x.ceil() as i32 + 1, bottom: hi.y.ceil() as i32 + 1 }
    }
}

impl World {
    /// Something comes in from one side of the screen, meaning to leave by the other.
    pub fn stray(&mut self, kind: &'static Kind, near: Vec2) -> u32 {
        let px = Vec2::new(near.x, near.y * cam().0) * self.ppu;
        let r = self.screen_at(px).1;
        let (l, rt) = (r.left as f32 / self.ppu - 1.0, r.right as f32 / self.ppu + 1.0);
        // from the side he isn't on
        let from_left = near.x > (l + rt) / 2.0;
        let (a, b) = if from_left { (l, rt) } else { (rt, l) };
        let tall = if kind.id == "deer" { 1.35 } else { 0.8 };
        let mut spot = |w: &mut World, x: f32| {
            let (hi, lo) = (w.top(near, tall), w.bottom(near));
            Vec2::new(x, w.rng.range(hi + (lo - hi) * 0.25, lo - 0.1))
        };
        let mut way = vec![spot(self, a)];
        for i in 1..3 {
            let x = a + (b - a) * (i as f32 * 0.33 + self.rng.range(-0.08, 0.08));
            way.push(spot(self, x));
        }
        way.push(spot(self, b));
        let id = self.fresh();
        let c = Critter::new(id, kind, way, &mut self.rng);
        self.wild.push(c);
        id
    }
    /// Is this bit of floor on a screen?
    pub fn shows(&self, p: Vec2) -> bool {
        let c = self.to_screen(Vec3::new(p.x, 0.0, p.y));
        self.screens.iter().any(|s| c.x > s.0.left as f32 + 20.0 && c.x < s.0.right as f32 - 20.0)
    }
    /// The animal under the cursor that he's finished with.
    pub fn body_at(&self, px: Vec2) -> Option<u32> {
        self.wild.iter().rev().find(|c| c.is == Is::Down && c.hit(self, px)).map(|c| c.id)
    }
    pub fn beast(&self, id: u32) -> Option<&Critter> {
        self.wild.iter().find(|c| c.id == id && !c.gone)
    }
    pub fn beast_mut(&mut self, id: u32) -> Option<&mut Critter> {
        self.wild.iter_mut().find(|c| c.id == id && !c.gone)
    }
    /// Blood on the floor here.
    pub fn stain(&mut self, whose: u32, p: Vec2, r: f32) {
        let rot = (self.rng.f() * 40.0).floor();
        let near = self.stains.iter_mut().find(|s| s.whose == whose && !s.gone && s.fade() >= 1.0 && s.spots.len() < 40 && s.spots[0].0.distance(p) < 1.1);
        match near {
            Some(s) => s.spots.push((p, r, rot, s.age)),
            None => {
                let id = self.fresh();
                self.stains.push(Stain { id, whose, spots: vec![(p, r, rot, 0.0)], age: 0.0, sprite: None, drawn: -1.0, gone: false });
            }
        }
    }
    /// A spurt of it.
    pub fn bleed(&mut self, whose: u32, at: Vec3, n: usize, speed: f32) {
        self.burst(at, n, Q::Drop, RED, 0.030, speed);
        for _ in 0..n.div_ceil(4) {
            let a = self.rng.range(0.0, TAU);
            let d = Vec2::from_angle(a) * self.rng.range(0.05, 0.16 + speed * 0.14);
            let r = self.rng.range(0.03, 0.085);
            self.stain(whose, Vec2::new(at.x, at.z) + d, r);
        }
    }
    /// Clear one away, and its mess.
    pub fn clean(&mut self, id: u32) {
        let Some(c) = self.beast_mut(id) else { return };
        c.gone = true;
        let at = c.at();
        let n = if c.kind.size * c.kind.thick > 0.08 { 16 } else { 10 };
        self.burst(at, n, Q::Glow, [0.93, 0.93, 0.96, 0.8], 0.09, 0.9);
        self.burst(at, 6, Q::Sparkle, [1.0, 0.95, 0.6, 1.0], 0.03, 1.1);
        for s in self.stains.iter_mut().filter(|s| s.whose == id) {
            s.age = s.age.max(STAYS - 0.6);
        }
    }
    pub fn step_wild(&mut self, dt: f32, levi: Vec2, chasing: Option<u32>) {
        for c in &mut self.wild {
            c.step(dt, levi, chasing == Some(c.id), &mut self.rng);
            if c.rag.as_ref().is_some_and(|r| r.thud) {
                self.noises.push(crate::world::Noise::Thud);
            }
        }
        for s in &mut self.stains {
            s.age += dt;
            s.gone |= s.age > STAYS;
        }
        self.wild.retain(|c| !c.gone);
        self.stains.retain(|s| !s.gone);
        // only so many lying about: the oldest goes by itself
        let down = self.wild.iter().filter(|c| c.is == Is::Down).count();
        if down > 8 {
            if let Some(id) = self.wild.iter().find(|c| c.is == Is::Down).map(|c| c.id) {
                self.clean(id);
            }
        }
    }
}
