//! What gets drawn: meshes out of the packs, flat quads, and the maths that puts them on the
//! desktop. The drawing itself is win/gpu.rs (Direct3D) and mac/gpu.rs (Metal).

pub use crate::win::gpu::{Renderer, Result, Sprite, Stage};
use crate::win::RECT;
use glam::{Mat4, Vec2, Vec3};
use crate::hair;
use std::borrow::Cow;
use std::collections::HashMap;

/// How far the camera looks down, radians. The screen is a floor seen from here.
pub const PITCH: f32 = 0.50;
pub fn cam() -> (f32, f32) {
    (PITCH.sin(), PITCH.cos())
}

static LEVI: &[u8] = include_bytes!("../assets/levi.pack");
static WEAR: &[u8] = include_bytes!("../assets/wear.pack");
static TOYS: &[u8] = include_bytes!("../assets/toys.pack");
static BEASTS: &[u8] = include_bytes!("../assets/wild.pack");
/// Where a wild animal's bones go in the list: straight after all of his.
pub const WILD: usize = crate::rig::N;

#[derive(Clone, Copy)]
struct Entry {
    data: &'static [u8],
    verts: usize,
    nv: usize,
    ni: usize,
    lo: Vec3,
    hi: Vec3,
}

/// Where every mesh sits in the packs built by art/*.py.
pub struct Library(HashMap<&'static str, Entry>, Vec<u8>, Worn);
/// what he has on, and how far it presses his hair down at each point of him
type Worn = (Vec<&'static str>, Vec<u8>);

impl Library {
    pub fn new() -> Library {
        let mut map = HashMap::new();
        // art tools can try out a freshly built pack without recompiling
        let from_disk = |var: &str, built_in: &'static [u8]| -> &'static [u8] {
            match std::env::var_os(var).and_then(|p| std::fs::read(p).ok()) {
                Some(d) => Box::leak(d.into_boxed_slice()),
                None => built_in,
            }
        };
        for data in [from_disk("LEVI_PACK", LEVI), from_disk("LEVI_WEAR", WEAR), from_disk("LEVI_TOYS", TOYS), from_disk("LEVI_WILD", BEASTS)] {
            let u32_at = |p: usize| u32::from_le_bytes(data[p..p + 4].try_into().unwrap()) as usize;
            let mut p = 8;
            for _ in 0..u32_at(4) {
                let n = u16::from_le_bytes([data[p], data[p + 1]]) as usize;
                let name = std::str::from_utf8(&data[p + 2..p + 2 + n]).unwrap();
                p += 2 + n;
                let (nv, ni) = (u32_at(p), u32_at(p + 4));
                p += 8;
                let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
                // nobody asks how big clothes or animals are, so they stay on disk until they're wanted
                for i in 0..if data.as_ptr() == WEAR.as_ptr() || data.as_ptr() == BEASTS.as_ptr() { 0 } else { nv } {
                    let f = |k: usize| f32::from_le_bytes(data[p + i * 32 + k * 4..p + i * 32 + k * 4 + 4].try_into().unwrap());
                    let v = Vec3::new(f(0), f(1), f(2));
                    lo = lo.min(v);
                    hi = hi.max(v);
                }
                map.insert(name, Entry { data, verts: p, nv, ni, lo, hi });
                p += nv * 32 + ni * 2;
            }
        }
        Library(map, hair::from_env().unwrap_or_default(), Default::default())
    }
    /// Every mesh worn in this scene; true if it's not what he had on last time.
    pub fn dress(&mut self, draws: &[Draw]) -> bool {
        if !draws.iter().any(|d| d.mesh == "levi") {
            return false;
        }
        let on: Vec<_> = draws.iter().filter(|d| d.skinned && d.mesh != "levi").map(|d| d.mesh).collect();
        if on == self.2.0 {
            return false;
        }
        let him = self.0["levi"];
        let press = hair::pressed(&him.data[him.verts..him.verts + him.nv * 32], &on.iter().filter_map(|m| self.bytes(m)).collect::<Vec<_>>());
        self.2 = (on, press);
        true
    }
    pub fn points(&self) -> usize {
        self.0.get("levi").map_or(0, |e| e.nv)
    }
    /// How long his hair is at each point of him; empty is fluffy all over.
    pub fn hair(&mut self, len: &[u8]) {
        if hair::from_env().is_none() {
            self.1 = len.to_vec();
        }
    }
    pub fn bounds(&self, name: &str) -> (Vec3, Vec3) {
        self.0.get(name).map_or((Vec3::ZERO, Vec3::ZERO), |e| (e.lo, e.hi))
    }
    /// A mesh's (vertices, triangles) as they go to the graphics card.
    pub fn bytes(&self, name: &str) -> Option<(Cow<'static, [u8]>, &'static [u8])> {
        let e = self.0.get(name)?;
        let i = e.verts + e.nv * 32;
        let mut v = Cow::Borrowed(&e.data[e.verts..i]);
        if name == "levi" {
            for (k, p) in v.to_mut().chunks_exact_mut(32).enumerate() {
                p[19] = self.1.get(k).copied().unwrap_or(hair::FLUFFY);
                if p[20] > 4 {
                    p[22] = self.2.1.get(k).copied().unwrap_or(0);
                }
            }
        }
        Some((v, &e.data[i..i + e.ni * 2]))
    }
    pub fn has(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }
}

#[derive(Clone)]
pub struct Draw {
    pub mesh: &'static str,
    pub model: Mat4,
    pub tint: [f32; 3],
    pub alpha: f32,
    /// drawn with Levi's skeleton
    pub skinned: bool,
    /// drawn with a wild animal's
    pub wild: bool,
    /// layers of fur
    pub shells: u32,
    /// where something snug presses his fur flat: catalog::flat
    pub flat: u8,
    pub wet: f32,
}

impl Draw {
    pub fn new(mesh: &'static str, model: Mat4) -> Draw {
        Draw { mesh, model, tint: [1.0; 3], alpha: 1.0, skinned: false, wild: false, shells: 0, flat: 0, wet: 0.0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuadV {
    pub p: [f32; 2],
    pub uv: [f32; 2],
    pub c: [f32; 4],
    pub k: [f32; 2],
}

/// Flat shapes the pixel shader draws (see qps in shader.hlsl).
#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u8)]
pub enum Q {
    Shadow = 0,
    Picture = 1,
    Heart = 2,
    Sparkle = 3,
    Bubble = 4,
    Dot = 5,
    Box = 6,
    Glow = 7,
    Zed = 8,
    Close = 9,
    Pin = 10,
    Coin = 11,
    Text = 12,
    Card = 13,
    Drop = 14,
    Splat = 15,
    /// rounded corners of any size: `tex` is how round, in thousandths of half its height
    Panel = 16,
}

#[derive(Clone, Copy)]
pub struct Quad {
    pub kind: Q,
    /// centre and half size, pixels on the desktop
    pub c: Vec2,
    pub h: Vec2,
    pub rot: f32,
    pub col: [f32; 4],
    pub uv: [f32; 4],
    /// which picture (index into the renderer's textures) for Picture
    pub tex: usize,
}

impl Quad {
    pub fn new(kind: Q, c: Vec2, h: Vec2, col: [f32; 4]) -> Quad {
        Quad { kind, c, h, rot: 0.0, col, uv: [0.0, 0.0, 1.0, 1.0], tex: 0 }
    }
    pub fn rot(mut self, r: f32) -> Quad {
        self.rot = r;
        self
    }
}

#[derive(Default)]
pub struct Scene {
    /// under everything solid
    pub under: Vec<Quad>,
    pub draws: Vec<Draw>,
    pub over: Vec<Quad>,
    /// ready-made triangles, already where they go in the picture, and the texture they use: rip.rs
    pub loose: Vec<QuadV>,
    pub loose_tex: usize,
}

impl Scene {
    pub fn clear(&mut self) {
        self.under.clear();
        self.draws.clear();
        self.over.clear();
        self.loose.clear();
    }
}

#[repr(C)]
pub struct FrameCb {
    pub vp: Mat4,
    pub view: [f32; 4],
    pub info: [f32; 4],
}
#[repr(C)]
pub struct ObjCb {
    pub model: Mat4,
    pub tint: [f32; 4],
    pub opt: [f32; 4],
}


impl FrameCb {
    /// `rect` is the piece of desktop (pixels) being drawn, `ppu` pixels per world unit.
    pub fn new(rect: RECT, ppu: f32) -> FrameCb {
        let (w, h) = ((rect.right - rect.left).max(1), (rect.bottom - rect.top).max(1));
        let (sp, cp) = cam();
        // world -> pixels on the desktop -> this rect -> clip space; nearer things get smaller z
        let (cx, cy) = (rect.left as f32, rect.top as f32);
        let depth_mid = (cy + h as f32 * 0.5) / ppu / sp; // roughly the middle of what's in view
        let near = 24.0;
        let kx = 2.0 / w as f32;
        let ky = 2.0 / h as f32;
        let vp = Mat4::from_cols_array(&[
            ppu * kx, 0.0, 0.0, 0.0, //
            0.0, ppu * cp * ky, -sp / near, 0.0, //
            0.0, -ppu * sp * ky, -cp / near, 0.0, //
            -cx * kx - 1.0, cy * ky + 1.0, 0.5 + cp * depth_mid / near, 1.0,
        ]);
        FrameCb { vp, view: [0.0, sp, cp, 0.0], info: [ppu, 0.0, 2.0 / w as f32, 2.0 / h as f32] }
    }
}
impl ObjCb {
    pub fn new(d: &Draw) -> ObjCb {
        ObjCb { model: d.model, tint: [d.tint[0], d.tint[1], d.tint[2], d.flat as f32], opt: [if d.wild { 2.0 } else { d.skinned as u8 as f32 }, d.shells as f32, d.alpha, d.wet] }
    }
}
/// Bones as three rows each, the way the shader reads them.
pub fn bone_rows(bones: &[Mat4]) -> [[f32; 4]; 168] {
    let mut rows = [[0f32; 4]; 168];
    for (i, m) in bones.iter().enumerate().take(56) {
        let t = m.transpose().to_cols_array_2d();
        rows[i * 3..i * 3 + 3].copy_from_slice(&t[..3]);
    }
    rows
}

/// The most flat shapes in one picture.
pub const QUADS: usize = 512;
pub fn quad_verts(rect: RECT, quads: &[Quad]) -> Vec<QuadV> {
    let mut v: Vec<QuadV> = Vec::with_capacity(quads.len() * 6);
    for q in quads.iter().take(QUADS) {
        let (s, c) = q.rot.sin_cos();
        let at = |sx: f32, sy: f32| {
            let (x, y) = (sx * q.h.x, sy * q.h.y);
            QuadV {
                p: [q.c.x + x * c - y * s - rect.left as f32, q.c.y + x * s + y * c - rect.top as f32],
                uv: [if sx < 0.0 { q.uv[0] } else { q.uv[2] }, if sy < 0.0 { q.uv[1] } else { q.uv[3] }],
                c: q.col,
                k: [q.kind as u8 as f32 + if q.kind == Q::Panel { q.tex as f32 / 1000.0 } else { 0.0 }, q.h.x / q.h.y.max(1e-3)],
            }
        };
        let (a, b, d, e) = (at(-1.0, -1.0), at(1.0, -1.0), at(-1.0, 1.0), at(1.0, 1.0));
        v.extend([a, b, d, d, b, e]);
    }
    v
}
/// Runs of quads that share a texture: (0 for letters or 1 + slot, first, end).
pub fn quad_runs(quads: &[Quad]) -> Vec<(usize, usize, usize)> {
    let tex_of = |q: &Quad| if q.kind == Q::Picture { 1 + q.tex } else { 0 };
    let n = quads.len().min(QUADS);
    let (mut v, mut i) = (vec![], 0);
    while i < n {
        let t = tex_of(&quads[i]);
        let j = (i..n).find(|&j| tex_of(&quads[j]) != t).unwrap_or(n);
        v.push((t, i, j));
        i = j;
    }
    v
}

/// A picture, and it at half and a quarter of the size: (width, bytes).
pub fn halved(first: Vec<u8>, w: usize, h: usize, n: usize) -> Vec<(usize, Vec<u8>)> {
    let mut v = vec![(w, first)];
    for i in 1..3 {
        let (pw, p) = &v[i - 1];
        let (w, h) = ((pw / 2).max(1), h >> i);
        let mut o = vec![0u8; w * h * n];
        for y in 0..h {
            for x in 0..w {
                for k in 0..n {
                    let at = |x: usize, y: usize| p[(y * pw + x) * n + k] as u32;
                    o[(y * w + x) * n + k] = ((at(x * 2, y * 2) + at(x * 2 + 1, y * 2) + at(x * 2, y * 2 + 1) + at(x * 2 + 1, y * 2 + 1) + 2) / 4) as u8;
                }
            }
        }
        v.push((w, o));
    }
    v
}

/// Where each letter sits in the strip of letters: (left, width). '\0' holds the strip's width.
pub type Glyphs = HashMap<char, (f32, f32)>;
pub const FONT_H: i32 = 48;

impl Renderer {
    /// Letters as quads, centred on `at`. `size` is the text height in pixels.
    pub fn text(&self, s: &str, at: Vec2, size: f32, col: [f32; 4]) -> Vec<Quad> {
        let k = size / FONT_H as f32;
        let aw = self.glyphs.get(&'\0').map_or(1.0, |g| g.0);
        let width: f32 = s.chars().filter_map(|c| self.glyphs.get(&c)).map(|g| g.1 * k).sum();
        let mut x = at.x - width / 2.0;
        let mut out = Vec::new();
        for g in s.chars().filter_map(|c| self.glyphs.get(&c)) {
            let w = g.1 * k;
            let mut q = Quad::new(Q::Text, Vec2::new(x + w / 2.0, at.y), Vec2::new(w / 2.0, size / 2.0), col);
            q.uv = [g.0 / aw, 0.0, (g.0 + g.1) / aw, 1.0];
            out.push(q);
            x += w;
        }
        out
    }

}
