//! The holes he tears in your screen: cloth bent back round the edge, stuffing coming out, and
//! stitches when you click one shut. Each is made up afresh from a number, so no two match.
//!
//! Tear space: u right, v up the screen, w out at you; 1 is his height. It's all worked out here
//! and handed over as one back-to-front list of triangles, so once a rip stops moving it's only a picture.

use crate::render::{cam, QuadV, Sprite};
use crate::win::RECT;
use crate::world::{Rng, World};
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// tufts in a sheet of five by two, brightness and cover: art/rip/bake.py
static FLUFF: &[u8] = include_bytes!("../assets/fluff.bin");
const TILE: usize = 128;
/// a rip nobody clicks mends itself after this long
const STAYS: f32 = 300.0;
const MEND: f32 = 1.35;
const FADE: f32 = 2.6;
/// points along the foot of a flap
const K: usize = 30;
const TILT: f32 = 0.52;
const RED: [f32; 3] = [0.78, 0.28, 0.25];

type Rgb = [f32; 3];
const CLOTH: f32 = 17.0;
const TUFT: f32 = 18.0;
const SHADE: f32 = 19.0;
const PLAIN: f32 = 20.0;

/// The sheet of tufts, ready for the graphics card.
pub fn sheet() -> (u32, u32, Vec<u8>) {
    let mut px = Vec::with_capacity(FLUFF.len() * 2);
    for p in FLUFF.chunks_exact(2) {
        let t = p[0] as f32 / 255.0;
        let t = t * (1.25 - 0.25 * t);
        for (a, b) in [(0.50, 1.0), (0.545, 0.992), (0.64, 0.975)] {
            px.push(((a + (b - a) * t) * 255.0) as u8);
        }
        px.push(p[1]);
    }
    (TILE as u32 * 5, TILE as u32 * 2, px)
}

fn sm(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// up to 1 with a little too much enthusiasm
fn pop(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.4 * x * x * x + 1.4 * x * x
}
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}
fn gauss(r: &mut Rng) -> f32 {
    (-2.0 * r.f().max(1e-6).ln()).sqrt() * (TAU * r.f()).cos()
}
/// a smooth wobble of n points, about -1 to 1, with k bumps in it
fn noise(r: &mut Rng, n: usize, k: usize) -> Vec<f32> {
    let g: Vec<f32> = (0..k + 3).map(|_| gauss(r)).collect();
    (0..n).map(|i| {
        let x = k as f32 * i as f32 / (n - 1) as f32;
        let t = sm(x.fract());
        (g[x as usize] * (1.0 - t) + g[x as usize + 1] * t) * 0.8
    }).collect()
}
/// a ripped edge: uneven saw teeth with little bites
fn jag(r: &mut Rng, teeth: usize, deep: f32) -> Vec<f32> {
    let mut x: Vec<f32> = (0..teeth * 2 - 1).map(|_| r.f()).collect();
    x.extend([0.0, 1.0]);
    x.sort_by(f32::total_cmp);
    let y: Vec<f32> = (0..x.len()).map(|i| if i % 2 == 1 { 1.0 - r.range(0.0, 0.3) } else { 1.0 - deep * r.range(0.5, 1.0) }).collect();
    (0..K).map(|i| {
        let s = i as f32 / (K - 1) as f32;
        let j = x.iter().rposition(|&a| a <= s).unwrap_or(0).min(x.len() - 2);
        y[j] + (y[j + 1] - y[j]) * ((s - x[j]) / (x[j + 1] - x[j]).max(1e-4)).clamp(0.0, 1.0) + gauss(r) * 0.018
    }).collect()
}

struct Cloth {
    /// 0 twill, 1 linen, 2 vinyl, 3 felt
    weave: f32,
    /// 0 plain, 1 checks, 2 spots, 3 stripes
    print: f32,
    back: Rgb,
    face: Rgb,
    edge: Rgb,
    gloss: f32,
    frays: f32,
}

struct Fray {
    at: usize,
    off: Vec3,
    curl: Vec3,
    long: f32,
    light: f32,
}

/// A torn piece, hinged along a bit of the edge, that lifts and curls back over it.
struct Flap {
    from: f32,
    to: f32,
    len: Vec<f32>,
    most: f32,
    /// which way it lay before it tore; None is straight in
    way: Option<Vec2>,
    turn: f32,
    roll: f32,
    soft: f32,
    wob: [Vec<f32>; 3],
    nt: usize,
    born: f32,
    /// how far open, and how fast it's opening
    a: f32,
    v: f32,
    front: bool,
    frays: Vec<Fray>,
}

struct Hole {
    off: Vec2,
    ang: f32,
    /// the edge, all the way round, and which way is out
    rim: Vec<(Vec2, Vec2)>,
    half: f32,
    high: f32,
    crease: Vec<f32>,
    /// opens from here to here in the tearing
    from: f32,
    till: f32,
    /// only a scratch
    mark: bool,
    flaps: Vec<Flap>,
}

struct Tuft {
    hole: usize,
    pic: usize,
    p: Vec2,
    w: f32,
    size: f32,
    rot: f32,
    tint: f32,
    cool: f32,
    shade: f32,
    born: f32,
    /// 0 down inside, 1 heaped up, 2 on top of the front flaps
    layer: u8,
}

/// A bit that's come away.
struct Loose {
    p: Vec3,
    v: Vec3,
    pic: usize,
    size: f32,
    rot: f32,
    spin: f32,
    down: bool,
    age: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Is {
    Torn,
    /// being stitched up, for this long
    Mending(f32),
    Mended(f32),
}

pub struct Rip {
    pub id: u32,
    /// where on the floor
    pub at: Vec2,
    pub is: Is,
    pub size: f32,
    pub gone: bool,
    flip: f32,
    cloth: Cloth,
    foam: bool,
    holes: Vec<Hole>,
    tufts: Vec<Tuft>,
    loose: Vec<Loose>,
    rng: Rng,
    /// how torn, how fast, and how torn he means it to be
    p: f32,
    v: f32,
    goal: f32,
    age: f32,
    pub moving: bool,
    drawn: bool,
    area: [Option<(f32, RECT)>; 2],
    /// on the screen, and flying over it
    pub sprites: [Option<Sprite>; 2],
}

fn lens(r: &mut Rng, l: f32, h: f32, lean: f32) -> Vec<(Vec2, Vec2)> {
    const N: usize = 34;
    let (a, b) = (noise(r, N, 5), noise(r, N, 5));
    let ph = r.range(0.0, 6.0);
    let side = |i: usize, up: f32, w: &[f32]| {
        let s = i as f32 / (N - 1) as f32;
        let p = (PI * s).sin().max(0.0).powf(0.72);
        Vec2::new((s - 0.5) * l, h * 0.15 * (s * 5.0 + ph).sin() * p + lean * (s - 0.5) + up * h * p * (1.0 + 0.12 * w[i]))
    };
    let pts: Vec<Vec2> = (0..N).map(|i| side(i, 1.0, &a)).chain((0..N).rev().map(|i| side(i, -1.0, &b))).collect();
    let n = pts.len();
    (0..n).map(|i| {
        let up = if i < N { 1.0 } else { -1.0 };
        let s = (pts[i].x / l * 2.0).clamp(-1.0, 1.0);
        (pts[i], Vec2::new(s * s * s * 1.4, up * (1.0 - s * s * 0.8)).normalize_or(Vec2::Y))
    }).collect()
}
fn round(r: &mut Rng, pts: &[Vec2]) -> Vec<(Vec2, Vec2)> {
    const N: usize = 72;
    let g: Vec<(f32, f32)> = (2..7).map(|k| (gauss(r) * 0.055 / (k as f32).sqrt(), k as f32 * 1.0)).collect();
    let ph: Vec<f32> = g.iter().map(|_| r.range(0.0, TAU)).collect();
    let v: Vec<Vec2> = (0..N).map(|i| {
        let a = i as f32 / N as f32;
        let p = if pts.len() == 1 {
            Vec2::from_angle(a * TAU) * pts[0]
        } else {
            // a smooth line through the points
            let x = a * pts.len() as f32;
            let at = |k: usize| pts[(x as usize + pts.len() + k - 1) % pts.len()];
            let (t, p0, p1, p2, p3) = (x.fract(), at(0), at(1), at(2), at(3));
            0.5 * (2.0 * p1 + (p2 - p0) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t * t * t)
        };
        p * (1.0 + g.iter().zip(&ph).map(|(g, h)| g.0 * (g.1 * a * TAU + h).sin()).sum::<f32>())
    }).collect();
    // anticlockwise, so out is to the right of the way round
    let cw = (0..N).map(|i| v[i].perp_dot(v[(i + 1) % N])).sum::<f32>() < 0.0;
    (0..N).map(|i| {
        let d = v[(i + 1) % N] - v[(i + N - 1) % N];
        let n = Vec2::new(d.y, -d.x).normalize_or(Vec2::Y);
        (v[i], if cw { -n } else { n })
    }).collect()
}

impl Hole {
    fn new(r: &mut Rng, rim: Vec<(Vec2, Vec2)>, from: f32, till: f32) -> Hole {
        let (mut half, mut high) = (0f32, 0f32);
        for (p, _) in &rim {
            half = half.max(p.x.abs());
            high = high.max(p.y.abs());
        }
        let crease = noise(r, rim.len(), 26);
        Hole { off: Vec2::ZERO, ang: 0.0, rim, half, high, crease, from, till, mark: false, flaps: vec![] }
    }
    fn flap(&mut self, r: &mut Rng, c: &Cloth, from: f32, to: f32, len: Vec<f32>, way: Option<Vec2>, turn: f32, roll: f32, soft: f32, wob: f32, nt: usize) {
        let w = |r: &mut Rng, k, m: f32| noise(r, K, k).into_iter().map(|x| x * m).collect::<Vec<f32>>();
        let wob = [w(r, 3, wob * 0.5), w(r, 5, wob * 0.6), w(r, 4, 0.05)];
        let most = len.iter().copied().fold(0.0, f32::max);
        let n = ((to - from) * 0.10 * c.frays * most.min(0.4) * 8.0) as usize;
        let frays = (0..n.min(14)).map(|_| Fray { at: 1 + r.below(K - 2), off: Vec3::new(gauss(r), gauss(r), gauss(r)) * 0.45, curl: Vec3::new(gauss(r), gauss(r), gauss(r)) * 0.38, long: r.range(0.02, 0.085) * if r.chance(0.15) { 2.0 } else { 1.0 }, light: r.range(0.85, 1.12) }).collect();
        let mid = self.rim[((from + to) * 0.5) as usize % self.rim.len()].1;
        let front = Vec2::from_angle(self.ang).rotate(mid).y < 0.0;
        self.flaps.push(Flap { from, to, len, most, way, turn, roll, soft, wob, nt, born: r.range(0.18, 0.72), a: 0.0, v: 0.0, front, frays });
    }
    /// how open at this much torn: along it, across it
    fn open(&self, p: f32) -> Option<(f32, f32, f32)> {
        let q = (p - self.from) / (self.till - self.from);
        (q > 0.0).then(|| (0.30 + 0.70 * sm(q * 1.7), if self.mark { 1.0 } else { 0.05 + 0.95 * q.min(1.08).powf(1.25) }, q))
    }
}

/// How much of the hole is still open here, with the needle at z.
fn shut(x: f32, z: Option<f32>) -> f32 {
    z.map_or(1.0, |z| sm((x - z + 0.03) / 0.46) * 0.98 + 0.012)
}

impl Rip {
    pub fn new(id: u32, at: Vec2, flip: f32, seed: u64) -> Rip {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..4 {
            rng.f();
        }
        let r = &mut rng;
        let look = r.below(4);
        // mostly the cloth that suits it
        let weave = if r.chance(0.55) { look } else { r.below(4) };
        const C: [&[u32]; 4] = [
            &[0x6d7789, 0x3f5c86, 0x9a4a44, 0x4f7a5c, 0x7a5a8c, 0xb8863f],
            &[0xb5a68b, 0xc98f8f, 0x8fa583, 0x8aa7be, 0xc7a55c, 0xa892b8],
            &[0x2b2f39, 0x6b1f2a, 0x15505a, 0x2f3a7a, 0x8a2f5c, 0xb4452c],
            &[0x957340, 0x2f7f7a, 0x8c3348, 0x5f7a35, 0xb85c2e, 0x4a5fa0],
        ];
        let h = C[weave][r.below(6)];
        let back = [16, 8, 0].map(|s| ((h >> s) & 255) as f32 / 255.0);
        let print = if weave != 2 && r.chance(0.45) { 1 + r.below(3) } else { 0 };
        let cloth = Cloth {
            weave: weave as f32,
            print: print as f32,
            back,
            face: if weave == 2 { mix(back, [0.10, 0.11, 0.13], 0.4) } else { mix(back, [0.25, 0.27, 0.32], 0.72) },
            edge: mix(back, [1.0, 0.96, 0.88], 0.55),
            gloss: [0.13, 0.08, 0.88, 0.06][weave],
            frays: [1.0, 1.2, 0.0, 1.3][weave],
        };
        let mut holes: Vec<Hole> = vec![];
        let mut heap = vec![]; // hole, how many, how high, how big
        match look {
            0 => {
                let l = r.range(1.45, 1.8);
                let tall = r.range(0.20, 0.26);
                let lean = r.range(-0.2, 0.2);
                let rim = lens(r, l, tall, lean);
                let mut h = Hole::new(r, rim, 0.0, 1.0);
                h.ang = r.range(-0.42, 0.42);
                for low in [false, true] {
                    let n = 3 + r.below(3);
                    lips(r, &cloth, &mut h, low, n, tall * 1.6, 2.7, 0.42, 0.055);
                }
                holes.push(h);
                heap.push((0, 17, 0.15, 0.36));
            }
            1 => {
                let size = Vec2::new(r.range(0.52, 0.64), r.range(0.36, 0.44));
                let rim = round(r, &[size]);
                let mut h = Hole::new(r, rim, 0.16, 1.0);
                h.ang = r.range(-0.35, 0.35);
                let n = 5 + r.below(5);
                let reach = 0.50 * (8.0 / n as f32).powf(0.35);
                let turn = r.range(0.0, 72.0);
                let mut cut: Vec<f32> = (0..n).map(|i| turn + (i as f32 + r.range(-0.3, 0.3)) * 72.0 / n as f32).collect();
                cut.push(cut[0] + 72.0);
                for i in 0..n {
                    let peak = r.range(0.35, 0.65);
                    let long = reach * r.range(0.72, 1.2);
                    let len = jag(r, 6, 0.30).iter().enumerate().map(|(i, j)| long * tooth(i, peak, 0.85) * j + 0.002).collect();
                    h.flap(r, &cloth, cut[i] + 0.2, cut[i + 1] - 0.2, len, None, 2.6, 0.75, 0.07, 0.45, 14);
                }
                holes.push(h);
                heap.push((0, 19, 0.20, 0.38));
            }
            2 => {
                const P: [(f32, f32); 11] = [(-0.78, -0.10), (-0.52, 0.12), (-0.20, 0.24), (0.16, 0.36), (0.50, 0.34), (0.72, 0.12), (0.60, -0.12), (0.34, -0.30), (0.0, -0.34), (-0.34, -0.30), (-0.60, -0.24)];
                let k = r.range(0.85, 1.0);
                let tall = k * r.range(0.9, 1.15);
                let pts: Vec<Vec2> = P.iter().map(|p| Vec2::new((p.0 + r.range(-0.04, 0.04)) * k, (p.1 + r.range(-0.03, 0.03)) * tall)).collect();
                let rim = round(r, &pts);
                let mut h = Hole::new(r, rim, 0.16, 1.0);
                h.ang = r.range(-0.25, 0.25);
                // one great sheet of it folded right back
                let long = r.range(0.72, 0.92);
                let len = (0..K).map(|i| i as f32 / (K - 1) as f32).map(|s| long * (PI * s).sin().max(0.0).powf(0.42) * (1.0 + 0.05 * (s * 19.0).sin() + 0.03 * (s * 43.0).sin()) + 0.002).collect();
                let way = Vec2::new(r.range(-0.6, -0.1), -0.85).normalize();
                let roll = r.range(1.3, 1.75);
                h.flap(r, &cloth, 14.5, 36.5, len, Some(way), 2.3, roll, 0.10, 0.12, 26);
                for (a, b, l) in [(6.5, 13.5, 0.17), (37.5, 43.6, 0.20), (44.5, 51.5, 0.26), (52.0, 58.5, 0.19), (59.0, 68.0, 0.28)] {
                    let peak = r.range(0.35, 0.65);
                    let l = l * r.range(0.7, 1.3);
                    let len = (0..K).map(|i| l * tooth(i, peak, 0.8) + 0.002).collect();
                    h.flap(r, &cloth, a, b, len, None, 2.35, 0.3, 0.05, 0.25, 12);
                }
                holes.push(h);
                heap.push((0, 17, 0.18, 0.37));
            }
            _ => {
                let a = r.range(0.75, 1.25);
                let n = 3 + r.chance(0.3) as usize;
                let gap = 1.45 / n as f32;
                for i in 0..n {
                    let mid = 1.0 - ((i as f32 - (n - 1) as f32 * 0.5) / (n as f32 * 0.5)).abs();
                    let tall = (0.10 + 0.08 * mid) * r.range(0.9, 1.1);
                    let l = (0.95 + 0.42 * mid) * r.range(0.9, 1.1);
                    let lean = r.range(-0.08, 0.08);
                    let rim = lens(r, l, tall, lean);
                    let from = i as f32 * 0.5 / n as f32;
                    let mut h = Hole::new(r, rim, from, from + 0.5);
                    h.ang = a + r.range(-0.07, 0.07);
                    h.off = Vec2::new((i as f32 - (n - 1) as f32 * 0.5) * gap, r.range(-0.07, 0.07));
                    for low in [false, true] {
                        lips(r, &cloth, &mut h, low, 3, tall * 1.9, 2.6, 0.4, 0.04);
                    }
                    holes.push(h);
                    heap.push((i, 9 + (6.0 * mid) as usize, 0.07, 0.22 + 0.09 * mid));
                }
            }
        }
        let mut tufts = vec![];
        for &(k, n, high, size) in &heap {
            stuff(r, &holes[k], k, n, high, size, &mut tufts);
        }
        // the first scratches, before it gives
        if look == 1 || look == 2 {
            for i in 0..3 {
                let l = r.range(0.40, 0.60);
                let rim = lens(r, l, 0.022, 0.0);
                let mut h = Hole::new(r, rim, i as f32 * 0.05, i as f32 * 0.05 + 0.10);
                h.ang = 1.05 + r.range(-0.1, 0.1);
                h.off = Vec2::new((i as f32 - 1.0) * 0.20 - 0.22, r.range(-0.05, 0.05));
                h.mark = true;
                holes.insert(0, h);
            }
            tufts.iter_mut().for_each(|t| t.hole += 3);
        }
        let size = r.range(0.84, 1.12);
        let foam = look == 2 || r.chance(0.2);
        Rip { id, at, is: Is::Torn, size, gone: false, flip, cloth, foam, holes, tufts, loose: vec![], rng, p: 0.0, v: 0.0, goal: 0.0, age: 0.0, moving: true, drawn: false, area: [None, None], sprites: [None, None] }
    }

    /// Half as wide as it'll be.
    pub fn reach(&self) -> f32 {
        self.holes.iter().map(|h| (h.off.x.abs() + h.half * h.ang.cos().abs() + h.high * h.ang.sin().abs()) * self.size).fold(0.0, f32::max)
    }

    /// Tear it this far, 0 to 1. True if that was another good rip.
    pub fn tear(&mut self, to: f32) -> bool {
        if to <= self.goal || self.is != Is::Torn {
            return false;
        }
        self.goal = to;
        self.age = 0.0;
        let r = &mut self.rng;
        for _ in 0..if to < 0.3 { 1 } else { 1 + r.below(3) } {
            if self.loose.len() >= 13 {
                break;
            }
            let a = r.range(0.0, TAU);
            let s = r.range(0.7, 1.7);
            let p = Vec3::new(r.range(-0.35, 0.35) * to, 0.10, r.range(-0.2, 0.2) * to);
            let v = Vec3::new(a.cos() * s, r.range(1.3, 2.5), a.sin() * s * 0.9 + 0.25);
            self.loose.push(Loose { p, v, pic: [5, 6, 7, 8, 9][r.below(5)], size: r.range(0.15, 0.36), rot: r.range(0.0, TAU), spin: r.range(-2.5, 2.5), down: false, age: 0.0 });
        }
        true
    }
    pub fn mend(&mut self) -> bool {
        let ok = self.is == Is::Torn;
        if ok {
            self.is = Is::Mending(0.0);
            self.goal = self.p.min(self.goal);
        }
        ok
    }

    pub fn step(&mut self, dt: f32) {
        self.age += dt;
        let was = self.moving;
        self.moving = false;
        match &mut self.is {
            Is::Torn => {
                if self.age > if self.goal < 0.4 { 15.0 } else { STAYS } {
                    self.mend();
                }
            }
            Is::Mending(t) => {
                *t += dt;
                if *t > MEND + 0.12 * (self.holes.len() - 1) as f32 {
                    self.is = Is::Mended(0.0);
                    self.loose.clear();
                }
                self.moving = true;
            }
            Is::Mended(t) => {
                *t += dt;
                self.gone = *t > FADE;
                self.moving = true;
            }
        }
        let n = (dt / 0.009).ceil().max(1.0);
        let h = dt / n;
        for _ in 0..n as usize {
            self.v += ((self.goal - self.p) * 190.0 - self.v * 19.0) * h;
            self.p += self.v * h;
            for o in &mut self.holes {
                let q = (self.p - o.from) / (o.till - o.from);
                for f in &mut o.flaps {
                    let to = if q > f.born { 1.0 } else { 0.10 * sm(q * 3.0) };
                    f.v += ((to - f.a) * 130.0 - f.v * 9.5) * h;
                    f.a += f.v * h;
                }
            }
        }
        self.moving |= (self.goal - self.p).abs() + self.v.abs() > 0.004 || self.holes.iter().any(|o| o.flaps.iter().any(|f| f.v.abs() > 0.02));
        for l in self.loose.iter_mut().filter(|l| !l.down) {
            l.age += dt;
            // so light the air nearly stops it
            l.v.y -= 5.5 * dt;
            l.v.y *= (-dt * if l.v.y > 0.0 { 1.5 } else { 5.5 }).exp();
            (l.v.x, l.v.z) = (l.v.x * (-dt * 1.3).exp(), l.v.z * (-dt * 1.3).exp());
            l.p += l.v * dt;
            l.p.x += (l.age * 3.1 + l.size * 40.0).sin() * 0.22 * dt;
            l.rot += l.spin * dt * (-l.age * 0.7).exp();
            l.down = l.p.y < 0.0;
            l.p.y = l.p.y.max(0.0);
            self.moving = true;
        }
        // and once more, to draw it where it stopped
        self.drawn &= !(was || self.moving);
    }

    /// Does it need drawing again?
    pub fn due(&mut self) -> bool {
        !std::mem::replace(&mut self.drawn, true) || self.sprites[0].is_none()
    }
    pub fn stale(&mut self) {
        self.drawn = false;
        self.area = [None, None];
    }
    pub fn flying(&self) -> bool {
        self.loose.iter().any(|l| !l.down) && self.is == Is::Torn
    }

    pub fn hit(&self, w: &World, px: Vec2) -> bool {
        if self.is != Is::Torn || self.p < 0.12 {
            return false;
        }
        let d = (px - w.to_screen(Vec3::new(self.at.x, 0.0, self.at.y))) / (w.ppu * self.size);
        let d = Vec2::new(d.x * self.flip, -d.y / 0.852);
        self.holes.iter().filter(|h| !h.mark || self.p < 0.3).any(|h| {
            let Some((ax, ay, _)) = h.open(self.p) else { return false };
            let q = Vec2::from_angle(-h.ang).rotate(d - h.off) / Vec2::new(h.half * ax + 0.10, h.high * ay + 0.16);
            q.length_squared() < 1.0
        })
    }

    /// Every triangle of it, back to front, and the bit of desktop they cover.
    pub fn scene(&mut self, w: &World, out: &mut Vec<QuadV>, air: bool) -> RECT {
        let c = w.to_screen(Vec3::new(self.at.x, 0.0, self.at.y));
        let mut o = Pen { v: std::mem::take(out), flip: self.flip, k: w.ppu * self.size, a: 1.0, tris: vec![], order: vec![], lamp: Lamp::new(self.flip) };
        o.v.clear();
        if air {
            for l in self.loose.iter().filter(|l| !l.down) {
                o.tuft(l.pic, o.floor(l.p), l.size, l.rot, [1.0; 3], sm(l.age / 0.12) * 0.97);
            }
        } else {
            self.lay(&mut o);
        }
        let (mut lo, mut hi) = (Vec2::splat(-1.0), Vec2::splat(1.0));
        for v in &o.v {
            lo = lo.min(v.p.into());
            hi = hi.max(v.p.into());
        }
        let (lo, hi) = (lo + c, hi + c);
        let mut r = RECT { left: lo.x.floor() as i32 - 2, top: lo.y.floor() as i32 - 2, right: hi.x.ceil() as i32 + 2, bottom: hi.y.ceil() as i32 + 2 };
        {
            // only ever bigger, so the picture's memory isn't made afresh all the time
            if let Some((_, a)) = self.area[air as usize].filter(|a| a.0 == w.ppu) {
                r = RECT { left: r.left.min(a.left), top: r.top.min(a.top), right: r.right.max(a.right), bottom: r.bottom.max(a.bottom) };
            }
            self.area[air as usize] = Some((w.ppu, r));
        }
        for v in &mut o.v {
            v.p = [v.p[0] + c.x - r.left as f32, v.p[1] + c.y - r.top as f32];
        }
        *out = o.v;
        r
    }

    fn lay(&self, o: &mut Pen) {
        let t = if let Is::Mending(t) = self.is { Some(t) } else { None };
        let healed = if let Is::Mended(t) = self.is { Some(t) } else { None };
        o.a = healed.map_or(1.0, |t| 1.0 - sm((t - 0.5) / (FADE - 0.5)));
        // where the needle's got to in each
        let n = self.holes.iter().filter(|h| !h.mark).count();
        let needle = |k: usize, h: &Hole| {
            let k = k.saturating_sub(self.holes.len() - n);
            let ax = h.open(self.p).map_or(0.3, |o| o.0);
            match (t, healed) {
                (Some(t), _) => Some(-h.half * ax - 0.46 + (h.half * ax * 2.0 + 0.50) * sm(((t - 0.12 * k as f32) / MEND).max(0.0)) ),
                (_, Some(_)) => Some(h.half * ax + 0.04),
                _ => None,
            }
        };
        let main = |h: &&Hole| !h.mark;
        let mut shapes = vec![];
        for (k, h) in self.holes.iter().enumerate() {
            let Some((ax, ay, q)) = h.open(self.p) else { continue };
            if h.mark && (self.p > 0.62 || t.is_some() && self.p > 0.35 || healed.is_some()) {
                continue;
            }
            shapes.push((k, h, ax, ay, q, needle(k, h)));
        }
        let put = |h: &Hole, ax: f32, ay: f32, z: Option<f32>, p: Vec2| {
            let x = p.x * ax;
            Vec2::from_angle(h.ang).rotate(Vec2::new(x, p.y * ay * shut(x, z))) + h.off
        };
        // the screen round it puffs up like a cushion, and creases towards the tear
        for &(_, h, ax, ay, q, z) in &shapes {
            const D: [f32; 8] = [0.0, 0.018, 0.04, 0.07, 0.11, 0.16, 0.22, 0.30];
            let shape: [[f32; 3]; 8] = D.map(|d| [(-(d / 0.114).powf(1.5)).exp(), 0.030 * (-(d / 0.10).powf(1.3)).exp() * 1.3 * (d / 0.10 + 0.05).powf(0.3) / 0.10, (-(d / 0.24).powi(2)).exp()]);
            let n = h.rim.len();
            let k = (0.4 + 0.6 * sm(q)) * if h.mark { 0.5 } else if self.holes.len() > 1 && h.half < 0.75 { 0.75 } else { 1.0 };
            let ring: Vec<[(Vec2, [f32; 4]); 8]> = (0..n).map(|i| {
                let p = put(h, ax, ay, z, h.rim[i].0);
                let g = 0.45 + 0.55 * shut(h.rim[i].0.x * ax, z);
                let nrm = Vec2::from_angle(h.ang).rotate(h.rim[i].1);
                let cr = |j: usize| h.crease[j % n];
                let (c, dc) = (cr(i), (cr(i + 1) - cr(i + n - 1)) * 0.5 * n as f32 / (TAU * 0.5));
                std::array::from_fn(|j| {
                    let d = D[j];
                    let [e, up, far] = shape[j];
                    let up = up + 0.0055 * c * e * if d < 0.03 { 10.0 } else { -4.0 };
                    let round = 0.0055 * dc * e * (d / 0.03).min(1.0) / (d + 0.25);
                    // towards the light is up and to the left; on the screen, whichever way it's flipped
                    let s = nrm * up + nrm.perp() * round;
                    let lit = (s.x * self.flip * 0.55 - s.y * 0.70) * far * k * g * if j == 7 { 0.0 } else { 1.0 };
                    let a = if lit > 0.0 { (lit * 0.9).min(0.34) } else { (-lit).min(0.42) } * o.a;
                    (p + nrm * d, if lit > 0.0 { [a, a, a, a] } else { [0.02 * a, 0.03 * a, 0.07 * a, a] })
                })
            }).collect();
            for i in 0..n {
                let (a, b) = (&ring[i], &ring[(i + 1) % n]);
                for j in 0..7 {
                    o.quad([a[j], b[j], a[j + 1], b[j + 1]].map(|(p, c)| (p.extend(0.0), c)));
                }
            }
        }
        // what the flaps shade
        for &(_, h, ax, ay, q, z) in shapes.iter().filter(|s| main(&s.1)) {
            for f in &h.flaps {
                let mid = h.rim[((f.from + f.to) * 0.5) as usize % h.rim.len()];
                let g = shut(mid.0.x * ax, z);
                let a = (f.a * ay * g).clamp(0.0, 1.0) * 0.17;
                if a < 0.01 || q < 0.05 {
                    continue;
                }
                let s = f.most * 0.62;
                for e in [0.18, 0.34, 0.5, 0.66, 0.82] {
                    let p = h.rim[(f.from + (f.to - f.from) * e) as usize % h.rim.len()];
                    let c = put(h, ax, ay, z, p.0) + Vec2::from_angle(h.ang).rotate(p.1) * s * 0.30 + Vec2::new(0.03 * self.flip, -0.05);
                    o.blob(c, Vec2::splat(s * 0.62 + 0.05), a);
                }
            }
        }
        // in we go
        for &(_, h, ax, ay, _, z) in &shapes {
            let n = h.rim.len();
            let mid = put(h, ax, ay, z, Vec2::ZERO);
            let deep = [0.043, 0.047, 0.07];
            let foam = self.foam && !h.mark;
            let al = o.a;
            let f = |c: Rgb| [c[0] * al, c[1] * al, c[2] * al, al];
            let at = |i: usize, k: f32| {
                let (p, nn) = h.rim[i % n];
                let e = put(h, ax, ay, z, p);
                (e.lerp(put(h, ax, ay, z, p * Vec2::new(k, k)), 1.0).extend(0.0), Vec2::from_angle(h.ang).rotate(nn).y)
            };
            for i in 0..n {
                let ((a, ay), (b, by)) = (at(i, 1.0), at(i + 1, 1.0));
                let wall = |y: f32| f(mix(deep, [0.23, 0.215, 0.21], y.clamp(0.0, 1.0)));
                let (mut a, mut b) = ((a, wall(ay)), (b, wall(by)));
                if foam {
                    let k = |i: usize| 0.86 + 0.035 * h.crease[i % n];
                    let (c, d) = (at(i, k(i)).0, at(i + 1, k(i + 1)).0);
                    let (hi, lo) = ([0.83, 0.78, 0.66], [0.60, 0.53, 0.40]);
                    o.cloth([(a.0, hi), (b.0, hi), (c, lo), (d, lo)], 3.0);
                    a = (c, f([0.13, 0.11, 0.10]));
                    b = (d, a.1);
                }
                let (c, d) = (a.0.lerp(mid.extend(0.0), 0.22), b.0.lerp(mid.extend(0.0), 0.22));
                o.quad([a, b, (c, f(deep)), (d, f(deep))]);
                o.tri([(c, f(deep)), (d, f(deep)), (mid.extend(0.0), f(deep))]);
            }
        }
        let flaps = |o: &mut Pen, front: bool| {
            for &(_, h, ax, ay, _, z) in shapes.iter().filter(|s| main(&s.1)) {
                let mut order: Vec<(&Flap, f32)> = h.flaps.iter().filter(|f| f.front == front).map(|f| (f, put(h, ax, ay, z, h.rim[((f.from + f.to) * 0.5) as usize % h.rim.len()].0).y)).collect();
                order.sort_by(|a, b| b.1.total_cmp(&a.1));
                for (f, _) in order {
                    self.bend(o, h, f, &|p| put(h, ax, ay, z, p), ax, ay, z);
                }
            }
        };
        let fluff = |o: &mut Pen, layer: u8| {
            for t in self.tufts.iter().filter(|t| t.layer == layer) {
                let Some(&(_, h, ax, ay, q, z)) = shapes.iter().find(|s| s.0 == t.hole) else { continue };
                let g = shut(t.p.x * ax, z);
                let k = pop((q - t.born) / 0.22) * ((g - 0.05) / 0.6).clamp(0.0, 1.0);
                if q < t.born || k < 0.03 {
                    continue;
                }
                let p = put(h, ax, ay.min(1.0), z, t.p).extend(t.w * k * ay.min(1.0));
                let s = t.size * (0.35 + 0.65 * k);
                if t.shade > 0.0 {
                    o.shade(t.pic, p, s, t.rot, t.shade);
                }
                o.tuft(t.pic, p, s, t.rot, [t.tint * (1.0 - 0.16 * t.cool), t.tint * (1.0 - 0.10 * t.cool), t.tint], k.min(1.0));
            }
        };
        if healed.is_none() {
            flaps(o, false);
            fluff(o, 0);
            fluff(o, 1);
            flaps(o, true);
            fluff(o, 2);
        }
        // stitches behind the needle
        for &(_, h, ax, ay, _, z) in shapes.iter().filter(|s| main(&s.1)) {
            let Some(z) = z else { continue };
            let end = h.half * ax;
            let seam = |x: f32| put(h, ax, ay, Some(z), Vec2::new(x / ax, 0.0));
            let along = Vec2::from_angle(h.ang);
            let mut x = -end + 0.05;
            let mut i = 0;
            while x < (z - 0.02).min(end - 0.03) {
                let tight = sm((z - x) / 0.10);
                let half = (0.050 + 0.008 * ((i * 7 % 5) as f32 - 2.0) * 0.5) * tight;
                let (a, b) = (seam(x - 0.018) + along.perp() * half, seam(x + 0.018) - along.perp() * half);
                o.line(a + Vec2::new(0.006 * self.flip, -0.010), b + Vec2::new(0.006 * self.flip, -0.010), 0.010, [0.02, 0.02, 0.04], 0.35);
                o.line(a, b, 0.0085, [0.55, 0.17, 0.16], 1.0);
                o.line(a + Vec2::Y * 0.002, b + Vec2::Y * 0.002, 0.0045, [0.90, 0.42, 0.36], 1.0);
                x += 0.068;
                i += 1;
            }
            if healed.is_none() && z > -end && z < end + 0.03 {
                // it dips in and out as it goes
                let s = (z * TAU / 0.136).sin();
                let from = seam(z.min(end));
                let tip = from + along * 0.15 + along.perp() * (0.10 * s + 0.05) + Vec2::Y * 0.07;
                let eye = tip - (along * 0.24 + along.perp() * 0.11 * s);
                let eye = eye + Vec2::Y * 0.05;
                let sag = (from + eye) * 0.5 - Vec2::Y * 0.09;
                let mut a = from;
                for j in 1..=7 {
                    let t = j as f32 / 7.0;
                    let b = from.lerp(sag, t).lerp(sag.lerp(eye, t), t);
                    o.line(a, b, 0.0065, RED, 1.0);
                    a = b;
                }
                o.line(eye + Vec2::new(0.02, -0.04), tip + Vec2::new(0.02, -0.04), 0.014, [0.02, 0.02, 0.05], 0.22);
                o.spike(eye, tip, 0.013, [0.62, 0.66, 0.72]);
                o.spike(eye.lerp(tip, 0.05) + Vec2::Y * 0.003, tip, 0.005, [0.97, 0.98, 1.0]);
            }
        }
        // bits lying about, until they're sucked back in
        if healed.is_none() {
            for (i, l) in self.loose.iter().enumerate().filter(|l| l.1.down || t.is_some()) {
                let k = t.map_or(0.0, |t| sm((t - i as f32 * 0.035) / 0.55));
                let p = o.floor(l.p);
                let p = p.lerp(Vec3::new(0.0, 0.0, 0.05), k) + Vec3::Z * (k * PI).sin() * 0.25;
                let s = l.size * (1.0 - k).powf(0.4);
                if s > 0.02 {
                    o.shade(l.pic, p, s, l.rot, 0.34);
                    o.tuft(l.pic, p, s, l.rot + k * 3.0, [1.0; 3], 0.97);
                }
            }
        }
    }

    fn bend(&self, o: &mut Pen, h: &Hole, f: &Flap, put: &dyn Fn(Vec2) -> Vec2, ax: f32, ay: f32, z: Option<f32>) {
        let n = h.rim.len();
        let turn = Vec2::from_angle(h.ang);
        let foot = |x: f32| {
            let (i, t) = (x.floor() as usize, x.fract());
            let (a, b) = (h.rim[i % n], h.rim[(i + 1) % n]);
            (a.0.lerp(b.0, t), a.1.lerp(b.1, t))
        };
        let mid = foot((f.from + f.to) * 0.5);
        let g = shut(mid.0.x * ax, z);
        if g < 0.06 || f.a < 0.004 {
            return;
        }
        let open = f.a * sm(g * 1.4);
        let k = ay.min(1.05).max(0.0).sqrt() * g;
        let inward = f.way.unwrap_or_else(|| if h.high > 0.3 { -mid.0.normalize_or(Vec2::Y) } else { -mid.1 });
        // half the rows will do while it's moving; the torn outline is always all there
        let nt = if self.moving { f.nt.div_ceil(2) + 1 } else { f.nt };
        let mut p = vec![Vec3::ZERO; K * nt];
        let mut uv = vec![Vec2::ZERO; K * nt];
        let mut an = vec![Vec3::ZERO; K * nt];
        for i in 0..K {
            let s = i as f32 / (K - 1) as f32;
            let (base, nrm) = foot(f.from + (f.to - f.from) * s);
            let d = if f.way.is_some() { inward } else { (inward * 0.75 - nrm * 0.25).normalize_or(inward) };
            let (d, b) = (turn.rotate(d), put(base));
            let side = d.perp();
            let l = f.len[i] * k;
            let (mut x, mut y) = (0.0, 0.0);
            for j in 0..nt {
                let a = l * j as f32 / (nt - 1) as f32;
                let r = a / (f.most * k).max(1e-4);
                let th = open * (f.turn * (1.0 + f.wob[0][i]) * sm(a / (f.soft * 2.2)) + f.roll * (1.0 + f.wob[1][i]) * { let r = r.clamp(0.0, 1.0); r * r.sqrt() } * 2.0);
                let (sin, cos) = th.sin_cos();
                if j > 0 {
                    x += cos * l / (nt - 1) as f32;
                    y += sin * l / (nt - 1) as f32;
                }
                let q = b + d * x + side * f.wob[2][i] * r * r.sqrt() * open;
                p[i * nt + j] = q.extend(y + 0.004 + 0.012 * (s * 6.0 + f.born * 9.0).sin() * r * open);
                uv[i * nt + j] = base + inward * a;
                an[i * nt + j] = (d * -sin).extend(cos);
            }
        }
        let c = &self.cloth;
        let see = Vec3::new(0.0, -0.523, 0.852);
        // both sides of every corner, lit
        let shade: Vec<[Rgb; 2]> = (0..K * nt).map(|q| {
            let (i, j) = (q / nt, q % nt);
            let gs = p[(i + 1).min(K - 1) * nt + j] - p[i.saturating_sub(1) * nt + j];
            let gt = p[i * nt + (j + 1).min(nt - 1)] - p[i * nt + j.saturating_sub(1)];
            let mut m = gt.cross(gs).normalize_or(an[q]);
            if m.dot(an[q]) < 0.0 {
                m = -m;
            }
            // pointed ends of it are too thin to know which way they face
            let m = m.lerp(an[q], if f.len[i] < 0.02 { 1.0 } else { 0.25 }).normalize_or(Vec3::Z);
            let a = f.len[i] * k * j as f32 / (nt - 1) as f32;
            let dark = 0.50 + 0.50 * sm(a / (f.soft * 2.6)) + 0.10 * sm((j as f32 / (nt - 1) as f32 - 0.8) / 0.2);
            // near the fold both sides are wanted; elsewhere only the one that shows
            let e = an[q].dot(see);
            [if e > -0.35 { o.light(m, c.face.map(|x| x * dark), c.gloss.max(0.23)) } else { [0.0; 3] }, if e < 0.35 { o.light(-m, c.back.map(|x| x * dark), c.gloss) } else { [0.0; 3] }]
        }).collect();
        for i in 0..K - 1 {
            for j in 0..nt - 1 {
                let q = i * nt + j;
                for t in [[q, q + nt, q + 1], [q + nt, q + nt + 1, q + 1]] {
                    let e = t.map(|q| an[q].dot(see));
                    let b = (e[0] + e[1] + e[2] < 0.0) as usize;
                    let shade = |q: usize| if shade[q][b] == [0.0; 3] { shade[q][1 - b] } else { shade[q][b] };
                    let kind = c.weave * 8.0 + if b == 1 { c.print } else { 0.0 };
                    o.keep([0, 1, 2].map(|e: usize| (p[t[e]], uv[t[e]], shade(t[e]))), kind, 0.0);
                }
            }
        }
        // the torn edge has some thickness
        let thick = if c.weave == 2.0 { 0.017 } else { 0.013 };
        let edge: Vec<_> = (0..K).map(|i| {
            let q = i * nt + nt - 1;
            let out = (p[q] - p[q - 1]).normalize_or(Vec3::Z);
                let l = o.light((out + see * 0.6).normalize(), c.edge, c.gloss);
            (p[q] - an[q] * thick * 0.5, p[q] + an[q] * thick * 0.5 + out * thick * 0.3, uv[q], l)
        }).collect();
        for e in edge.windows(2) {
            let (a, b) = (e[0], e[1]);
            o.keep([(a.0, a.2, a.3), (b.0, b.2, b.3), (a.1, a.2, a.3)], c.weave * 8.0, 0.02);
            o.keep([(b.0, b.2, b.3), (b.1, b.2, b.3), (a.1, a.2, a.3)], c.weave * 8.0, 0.02);
        }
        for t in &f.frays {
            let q = t.at * nt + nt - 1;
            let mut d = ((p[q] - p[q - 1]).normalize_or(Vec3::Z) + t.off).normalize_or(Vec3::Z);
            let mut a = p[q];
            let col = o.light(see, mix(c.edge, [1.0; 3], 0.25).map(|x| x * t.light), 0.1);
            for j in 0..5 {
                let b = a + d * t.long * k / 5.0;
                let (w0, w1) = (0.0045 * (1.0 - j as f32 * 0.14), 0.0045 * (0.86 - j as f32 * 0.14));
                let flat = |v: Vec3| Vec2::new(v.x, v.y * 0.852 + v.z * 0.523);
                let s = (flat(b) - flat(a)).normalize_or(Vec2::X).perp();
                let (s0, s1) = ((s * w0).extend(0.0), (s * w1).extend(0.0));
                o.keep([(a - s0, uv[q], col), (a + s0, uv[q], col), (b - s1, uv[q], col)], 16.0, 0.03);
                o.keep([(a + s0, uv[q], col), (b + s1, uv[q], col), (b - s1, uv[q], col)], 16.0, 0.03);
                d = (d + t.curl.cross(d)).normalize_or(d);
                a = b;
            }
        }
        o.flush();
    }
}

fn tooth(i: usize, peak: f32, sharp: f32) -> f32 {
    let s = i as f32 / (K - 1) as f32;
    if s < peak { s / peak } else { (1.0 - s) / (1.0 - peak) }.max(0.0).powf(sharp)
}
/// cloth along one edge of a slash, in a few pieces
fn lips(r: &mut Rng, c: &Cloth, h: &mut Hole, low: bool, n: usize, reach: f32, turn: f32, roll: f32, soft: f32) {
    let m = h.rim.len() as f32 / 2.0;
    let mut cut: Vec<f32> = (0..=n).map(|i| 0.03 + 0.94 * i as f32 / n as f32 + if i > 0 && i < n { r.range(-0.07, 0.07) } else { 0.0 }).collect();
    cut.sort_by(f32::total_cmp);
    for i in 0..n {
        let mid = (cut[i] + cut[i + 1]) * 0.5;
        let long = reach * (0.55 + 0.45 * (PI * mid).sin()) * r.range(0.8, 1.2);
        let peak = r.range(0.35, 0.65);
        let len = jag(r, 5, 0.28).iter().enumerate().map(|(i, j)| long * tooth(i, peak, 0.7) * j + 0.002).collect();
        let at = if low { m } else { 0.0 };
        h.flap(r, c, at + cut[i] * (m - 1.0), at + cut[i + 1] * (m - 1.0), len, None, turn, roll, soft, 0.25, if h.half < 0.72 { 9 } else { 13 });
    }
}
/// Where the stuffing sits: some down inside in the shade, the rest heaped up in the middle.
fn stuff(r: &mut Rng, h: &Hole, hole: usize, n: usize, high: f32, size: f32, out: &mut Vec<Tuft>) {
    // the hole's top and bottom at x
    let span = |x: f32| {
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for i in 0..h.rim.len() {
            let (a, b) = (h.rim[i].0, h.rim[(i + 1) % h.rim.len()].0);
            if (a.x <= x) != (b.x <= x) {
                let y = a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x);
                lo = lo.min(y);
                hi = hi.max(y);
            }
        }
        if lo > hi { (0.0, 0.0) } else { (lo, hi) }
    };
    let start = out.len();
    for (layer, n, k) in [(0u8, n * 2 / 3, 0.90), (1, n, 0.70)] {
        let gap = (h.half * h.high * 3.0 / n as f32).sqrt() * 0.62;
        let mut at: Vec<Vec2> = vec![];
        for _ in 0..n * 50 {
            if at.len() >= n {
                break;
            }
            let x = r.range(-h.half, h.half) * 0.90;
            let (lo, hi) = span(x);
            let (m, s) = ((lo + hi) * 0.5, (hi - lo) * 0.5 * k);
            let p = Vec2::new(x, m + s * r.range(-1.0, 1.0));
            if s > 0.02 && at.iter().all(|q| q.distance(p) > gap) {
                at.push(p);
            }
        }
        for p in at {
            let (lo, hi) = span(p.x);
            let d = (p.y - lo).min(hi - p.y).min(h.half - p.x.abs()).max(0.0);
            let e = (d / (h.high * 0.9)).clamp(0.0, 1.0);
            let w = if layer == 0 { -0.02 } else { high * (1.0 - (1.0 - e).powi(2)).powf(0.7) * r.range(0.82, 1.12) - 0.02 };
            // no bigger than there's room for at the ends of a slash
            let room = ((hi - lo) / (size * 1.1)).clamp(0.55, 1.0);
            out.push(Tuft {
                hole, pic: r.below(5), p, w, layer,
                size: size * room * if layer == 0 { r.range(0.8, 1.15) } else { r.range(0.75, 1.25) * (0.72 + 0.38 * e) },
                rot: r.range(-0.8, 0.8) + if r.chance(0.5) { PI } else { 0.0 } * (layer == 0) as u8 as f32,
                tint: if layer == 0 { 0.46 * r.range(0.85, 1.1) } else { 0.91 + 0.08 * e + r.range(-0.035, 0.025) },
                cool: if layer == 0 { 0.6 } else { 0.5 * (1.0 - e) },
                shade: if layer == 0 { 0.0 } else { 0.16 },
                born: if layer == 0 { r.range(0.05, 0.4) } else { r.range(0.12, 0.75) },
            });
        }
    }
    let up = |t: &Tuft| Vec2::from_angle(h.ang).rotate(t.p).y - t.w * 1.1;
    out[start..].sort_by(|a, b| up(b).total_cmp(&up(a)));
    // a bit spilling over the front, and wisps caught on the lips
    for i in 0..if h.half > 0.7 || h.high > 0.3 { 2 } else { 1 } {
        let a = -PI * r.range(0.25, 0.75) - h.ang;
        out.push(Tuft { hole, pic: r.below(5), p: Vec2::from_angle(a) * Vec2::new(h.half * 0.62, h.high * 0.80), w: 0.09, size: size * r.range(0.62, 0.85), rot: r.range(-0.8, 0.8), tint: 0.99, cool: 0.0, shade: 0.24, born: 0.6 + 0.1 * i as f32, layer: 2 });
    }
    for _ in 0..n / 4 {
        let p = h.rim[r.below(h.rim.len())].0 * r.range(0.92, 1.1);
        out.push(Tuft { hole, pic: 6 + r.below(4), p, w: 0.05, size: r.range(0.13, 0.24), rot: r.range(0.0, TAU), tint: 1.0, cool: 0.0, shade: 0.18, born: r.range(0.3, 0.8), layer: 2 });
    }
}

/// The same light the rest of him is in.
#[derive(Clone, Copy)]
struct Lamp {
    flip: f32,
    tilt: (f32, f32),
    v: Vec3,
    l: Vec3,
    f: Vec3,
    h: Vec3,
}
impl Lamp {
    fn new(flip: f32) -> Lamp {
        let (sp, cp) = cam();
        let v = Vec3::new(0.0, sp, cp);
        let l = Vec3::new(-0.45, 0.85, 0.55).normalize();
        Lamp { flip, tilt: TILT.sin_cos(), v, l, f: Vec3::new(0.8, 0.25, 0.5).normalize(), h: (l + v).normalize() }
    }
    fn light(&self, n: Vec3, c: Rgb, gloss: f32) -> Rgb {
        // tear space turned to face the room, in one go
        let (nx, ny) = (n.x * self.flip, n.z * self.tilt.1 + n.y * self.tilt.0);
        let n = Vec3::new(nx, ny, n.z * self.tilt.0 - n.y * self.tilt.1);
        let Lamp { v, l, f, h, .. } = *self;
        let nl = (n.dot(l) * 0.6 + 0.4).clamp(0.0, 1.0);
        let e = n.y * 0.5 + 0.5;
        let nh = n.dot(h).clamp(0.0, 1.0);
        let fres = (1.0 - n.dot(v).clamp(0.0, 1.0)).powi(3);
        let shine = if nh < 0.5 { 0.0 } else { nh.powf(8.0 + 152.0 * gloss * gloss) * gloss * (0.10 + gloss * gloss) };
        let col = c.map(|x| x * x);
        let dark = 1.0 - ((col[0] * 0.4 + col[1] * 0.5 + col[2] * 0.1) * 5.0).clamp(0.0, 1.0);
        let rim = fres * (0.10 + 0.30 * dark + 0.35 * gloss * gloss) * (0.45 + 0.55 * (n.y + 0.4).clamp(0.0, 1.0));
        let (lo, hi, sun, fill, sky) = ([0.30, 0.29, 0.30], [0.62, 0.66, 0.74], [1.30, 1.22, 1.10], [0.16, 0.19, 0.26], [0.50, 0.60, 0.80]);
        [0, 1, 2].map(|i| (col[i] * ((lo[i] + (hi[i] - lo[i]) * e) * 0.85 + nl * nl * sun[i] + n.dot(f).clamp(0.0, 1.0) * fill[i]) + shine + rim * sky[i]).clamp(0.0, 1.0).sqrt())
    }
}

/// Puts tear space on the screen, relative to the middle of the rip.
struct Pen {
    v: Vec<QuadV>,
    flip: f32,
    k: f32,
    a: f32,
    /// cloth waiting to be put in order, nearest last
    tris: Vec<[QuadV; 3]>,
    order: Vec<(f32, u32)>,
    lamp: Lamp,
}
impl Pen {
    fn at(&self, p: Vec3) -> [f32; 2] {
        [p.x * self.flip * self.k, -(p.y * 0.852 + p.z * 0.523) * self.k]
    }
    /// A place over the floor, in tear space.
    fn floor(&self, p: Vec3) -> Vec3 {
        let (s, c) = cam();
        Vec3::new(p.x * self.flip, (p.y * c - p.z * s) / 0.852, 0.0)
    }
    fn light(&self, n: Vec3, c: Rgb, gloss: f32) -> Rgb {
        self.lamp.light(n, c, gloss)
    }
    /// colours here are already multiplied by how solid they are
    fn tri(&mut self, p: [(Vec3, [f32; 4]); 3]) {
        for (q, c) in p {
            let p = self.at(q);
            self.v.push(QuadV { p, uv: [0.0; 2], c, k: [PLAIN, 0.0] });
        }
    }
    fn quad(&mut self, p: [(Vec3, [f32; 4]); 4]) {
        self.tri([p[0], p[1], p[2]]);
        self.tri([p[2], p[1], p[3]]);
    }
    fn cloth(&mut self, p: [(Vec3, Rgb); 4], weave: f32) {
        for i in [0, 1, 2, 2, 1, 3] {
            let (q, c) = p[i];
            let v = QuadV { p: self.at(q), uv: [q.x, q.y], c: [c[0], c[1], c[2], self.a], k: [CLOTH, weave * 8.0] };
            self.v.push(v);
        }
    }
    /// a bit of flap: weave 16 is bare thread
    fn keep(&mut self, t: [(Vec3, Vec2, Rgb); 3], kind: f32, nearer: f32) {
        let z = t.iter().map(|q| q.0.z * 0.852 - q.0.y * 0.523).sum::<f32>() / 3.0 + nearer;
        let v = t.map(|(q, uv, c)| QuadV { p: self.at(q), uv: uv.into(), c: [c[0], c[1], c[2], self.a], k: [CLOTH, kind] });
        self.order.push((z, self.tris.len() as u32));
        self.tris.push(v);
    }
    fn flush(&mut self) {
        self.order.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        self.v.reserve(self.order.len() * 3);
        for (_, i) in self.order.drain(..) {
            self.v.extend_from_slice(&self.tris[i as usize]);
        }
        self.tris.clear();
    }
    fn stamp(&mut self, c: [f32; 2], h: Vec2, rot: f32, uv: [f32; 4], col: [f32; 4], k: [f32; 2]) {
        let (s, t) = rot.sin_cos();
        let at = |x: f32, y: f32| {
            let (a, b) = (x * h.x, y * h.y);
            QuadV { p: [c[0] + a * t - b * s, c[1] + a * s + b * t], uv: [if x < 0.0 { uv[0] } else { uv[2] }, if y < 0.0 { uv[1] } else { uv[3] }], c: col, k }
        };
        let (a, b, d, e) = (at(-1.0, -1.0), at(1.0, -1.0), at(-1.0, 1.0), at(1.0, 1.0));
        self.v.extend([a, b, d, d, b, e]);
    }
    fn blob(&mut self, c: Vec2, h: Vec2, a: f32) {
        self.stamp(self.at(c.extend(0.0)), h * self.k, 0.0, [0.0, 0.0, 1.0, 1.0], [0.02, 0.025, 0.05, a * self.a], [0.0, 1.0]);
    }
    fn sheet(pic: usize) -> [f32; 4] {
        let (x, y) = ((pic % 5) as f32 / 5.0, (pic / 5) as f32 / 2.0);
        [x, y, x + 0.2, y + 0.5]
    }
    /// the light on them comes from up and to the left, so they only ever tilt so far
    fn tuft(&mut self, pic: usize, p: Vec3, size: f32, rot: f32, c: Rgb, a: f32) {
        self.stamp(self.at(p), Vec2::splat(size * 0.5 * self.k), rot, Self::sheet(pic), [c[0], c[1], c[2], a * self.a], [TUFT, 1.0]);
    }
    fn shade(&mut self, pic: usize, p: Vec3, size: f32, rot: f32, a: f32) {
        let c = self.at(p);
        let s = size * self.k;
        self.stamp([c[0] + s * 0.045, c[1] + s * 0.075], Vec2::splat(s * 0.52), rot, Self::sheet(pic), [0.10, 0.12, 0.20, a * self.a], [SHADE, 1.0]);
    }
    fn line(&mut self, a: Vec2, b: Vec2, w: f32, c: Rgb, al: f32) {
        let (a, b) = (Vec2::from(self.at(a.extend(0.0))), Vec2::from(self.at(b.extend(0.0))));
        // never too thin to see
        let w = (w * self.k).max(0.7);
        let d = b - a;
        let h = Vec2::new(d.length() * 0.5 + w, w);
        self.stamp(((a + b) * 0.5).into(), h, d.y.atan2(d.x), [0.0, 0.0, 1.0, 1.0], [c[0], c[1], c[2], al * self.a], [16.99, h.x / h.y]);
    }
    /// round at one end, sharp at the other
    fn spike(&mut self, a: Vec2, b: Vec2, w: f32, c: Rgb) {
        let s = (b - a).normalize_or(Vec2::X).perp() * w;
        let m = a.lerp(b, 0.6);
        let f = [c[0] * self.a, c[1] * self.a, c[2] * self.a, self.a];
        let q = |p: Vec2| (p.extend(0.0), f);
        let e = a - (b - a).normalize_or(Vec2::X) * w;
        self.tri([q(e), q(a + s), q(a - s)]);
        self.quad([q(a + s), q(a - s), q(m + s * 0.8), q(m - s * 0.8)]);
        self.tri([q(m + s * 0.8), q(m - s * 0.8), q(b)]);
    }
}

impl World {
    pub fn rip_at(&self, px: Vec2) -> Option<u32> {
        self.rips.iter().rev().find(|r| r.hit(self, px)).map(|r| r.id)
    }
    pub fn rip_mut(&mut self, id: u32) -> Option<&mut Rip> {
        self.rips.iter_mut().find(|r| r.id == id)
    }
    /// Somewhere a rip this wide fits on the screen, and where he'd stand to dig it: (middle, him).
    pub fn rip_spot(&mut self, near: Vec2, reach: f32) -> Option<(Vec2, Vec2)> {
        let px = Vec2::new(near.x, near.y * cam().0) * self.ppu;
        let r = self.screen_at(px).1;
        let u = self.ppu;
        let (l, rt) = (r.left as f32 + (reach + 0.30) * u, r.right as f32 - (reach + 0.30) * u);
        let (t, b) = (r.top as f32 + 1.0 * u, r.bottom as f32 - 0.62 * u);
        if l >= rt || t >= b {
            return None;
        }
        for _ in 0..24 {
            let want = near.lerp(self.random_spot(near), 0.45);
            let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let c = Vec2::new((want.x + side * 0.9) * u, want.y * cam().0 * u).clamp(Vec2::new(l, t), Vec2::new(rt, b));
            let at = self.to_floor(c);
            let him = at - Vec2::new(side * (reach * 0.66 + 0.30), 0.10);
            let apart = self.rips.iter().all(|r| self.to_screen(Vec3::new(r.at.x, 0.0, r.at.y)).distance(c) > (r.reach() + reach + 0.2) * u);
            if apart && self.clamp(him, 0.42, 1.0).distance(him) < 0.02 {
                return Some((at, him));
            }
        }
        None
    }
    pub fn step_rips(&mut self, dt: f32) {
        for r in &mut self.rips {
            r.step(dt);
        }
        self.rips.retain(|r| !r.gone);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tears_settles_and_mends() {
        let mut w = World::new(1);
        for seed in 0..60 {
            let mut r = Rip::new(1, Vec2::new(5.0, 8.0), if seed % 2 == 0 { 1.0 } else { -1.0 }, seed);
            let mut v = vec![];
            let mut most = 0;
            let mut look = |r: &mut Rip| {
                for air in [false, true] {
                    let q = r.scene(&w, &mut v, air);
                    most = most.max(v.len());
                    assert!(v.iter().all(|v| v.p.iter().chain(&v.c).all(|x| x.is_finite())), "{seed}");
                    assert!(q.right - q.left < 900 && q.bottom - q.top < 700, "{seed}: {} by {}", q.right - q.left, q.bottom - q.top);
                }
            };
            for i in 0..1200 {
                if i < 240 {
                    r.tear((i / 30 + 1) as f32 / 8.0);
                }
                r.step(1.0 / 60.0);
                if i % 41 == 0 {
                    look(&mut r);
                }
            }
            assert!(!r.moving && !r.flying(), "{seed} never settles");
            r.due();
            r.step(1.0 / 60.0);
            assert!(r.drawn, "{seed} is drawn again for nothing");
            let c = w.to_screen(Vec3::new(5.0, 0.0, 8.0));
            assert!(r.hit(&w, c) && !r.hit(&w, c + Vec2::X * 400.0));
            assert!(r.mend() && !r.mend() && !r.hit(&w, c));
            for i in 0..400 {
                r.step(1.0 / 60.0);
                if i % 23 == 0 && !r.gone {
                    look(&mut r);
                }
            }
            assert!(r.gone);
            assert!(most < 60_000, "{seed}: {most}");
            w.rips.clear();
        }
        assert_eq!(FLUFF.len(), TILE * TILE * 20);
    }
}

#[cfg(test)]
mod speed {
    use super::*;
    /// cargo test --profile fast how_long -- --nocapture
    #[test]
    fn how_long() {
        let w = World::new(1);
        let mut v = vec![];
        for seed in [3, 4, 7, 11] {
            let mut r = Rip::new(1, Vec2::new(5.0, 8.0), 1.0, seed);
            for i in 0..100 {
                r.tear(i as f32 / 100.0);
                r.step(1.0 / 60.0);
            }
            let t = std::time::Instant::now();
            r.moving = true;
            for _ in 0..100 {
                r.scene(&w, &mut v, false);
            }
            println!("{seed}: {:.2} ms, {} corners", t.elapsed().as_secs_f32() * 10.0, v.len());
        }
    }
}
