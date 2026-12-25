//! The desktop as Levi sees it: a floor with things on it. Items, physics, particles and
//! the photos he drags in all live here. World units: 1.0 is Levi's standing height,
//! x runs right, z towards the bottom of the screen, y up.

use crate::catalog::{self, Cat, Does, Item, Shape};
use crate::render::{cam, Draw, Quad, Scene, Sprite, Q};
use glam::{Mat4, Quat, Vec2, Vec3};
use rapier3d::prelude as r;
use rapier3d::prelude::{nalgebra as na, RigidBodyHandle};
use std::f32::consts::TAU;
use crate::win::RECT;

pub const G: f32 = 11.0;
/// Room he needs above his paws so no part of him goes off the top: ears, mop and wagging tail.
pub const TALL: f32 = 1.32;

/// A small fast random source.
pub struct Rng(pub u64);
impl Rng {
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
    pub fn below(&mut self, n: usize) -> usize {
        ((self.f() * n as f32) as usize).min(n.saturating_sub(1))
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hold {
    Free,
    Cursor,
    Levi,
}

pub struct Thing {
    pub id: u32,
    pub kind: &'static Item,
    pub pos: Vec3,
    pub rot: Quat,
    pub body: Option<RigidBodyHandle>,
    /// the rope's beads
    pub chain: Vec<RigidBodyHandle>,
    pub hold: Hold,
    pub hold_end: usize,
    /// where along the rope Levi has it
    pub bite: usize,
    pub age: f32,
    /// time left doing its thing: wound up, driving, spraying
    pub on: f32,
    pub phase: f32,
    /// bites taken, tears in a plush
    pub wear: f32,
    pub thrown: f32,
    /// where the throw started, on screen
    pub from: Vec2,
    pub throw_dir: Vec2,
    pub bounces: u32,
    /// it isn't in the toy box (he found it, or it fell out of something)
    pub loose: bool,
    pub heading: f32,
    pub sprite: Option<Sprite>,
    pub drawn: Option<(Vec3, Quat, f32, RECT)>,
    pub merged: bool,
    pub gone: bool,
}

pub struct Bit {
    pub p: Vec3,
    pub v: Vec3,
    pub kind: Q,
    pub size: f32,
    pub grow: f32,
    pub col: [f32; 4],
    pub life: f32,
    pub age: f32,
    pub g: f32,
    pub spin: f32,
    pub text: Option<String>,
}

/// A burst of particles with its own small sprite.
pub struct Puff {
    pub id: u32,
    pub bits: Vec<Bit>,
    pub sprite: Option<Sprite>,
    pub bubbles: bool,
}

pub struct Photo {
    pub path: crate::photos::Src,
    pub tex: usize,
    /// picture size, pixels
    pub size: Vec2,
    /// middle of the card, desktop pixels
    pub c: Vec2,
    pub v: Vec2,
    pub rot: f32,
    pub spin: f32,
    pub held: bool,
    pub grab: Vec2,
    pub resizing: bool,
    pub hauled: bool,
    pub pinned: bool,
    pub age: f32,
    pub hover: bool,
    pub seen: bool,
    pub gone: bool,
    pub sprite: Option<Sprite>,
    pub dirty: bool,
}

impl Photo {
    pub fn bare(&self) -> bool {
        self.path == crate::photos::Src::Sent
    }
    /// half size of the white card, or of the picture if it hasn't got one
    pub fn half(&self) -> Vec2 {
        if self.bare() {
            return self.size * 0.5;
        }
        self.size * 0.5 + Vec2::new(9.0, 9.0) + Vec2::new(0.0, 8.0)
    }
}

pub enum Noise {
    Bounce(f32),
    Squeak,
    Honk,
    Splash,
    Pop,
    Thud,
}

pub struct Physics {
    pub bodies: r::RigidBodySet,
    pub cols: r::ColliderSet,
    pipeline: r::PhysicsPipeline,
    islands: r::IslandManager,
    broad: r::DefaultBroadPhase,
    narrow: r::NarrowPhase,
    pub joints: r::ImpulseJointSet,
    multi: r::MultibodyJointSet,
    ccd: r::CCDSolver,
    params: r::IntegrationParameters,
    levi: RigidBodyHandle,
}

pub fn v3(v: Vec3) -> na::Vector3<f32> {
    na::Vector3::new(v.x, v.y, v.z)
}
fn g3(v: &na::Vector3<f32>) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}
fn gq(q: &na::UnitQuaternion<f32>) -> Quat {
    Quat::from_xyzw(q.i, q.j, q.k, q.w)
}

impl Physics {
    fn new() -> Physics {
        let mut bodies = r::RigidBodySet::new();
        let mut cols = r::ColliderSet::new();
        cols.insert(r::ColliderBuilder::halfspace(na::Vector3::y_axis()).friction(0.9).restitution(0.5).build());
        // Levi, as far as a ball is concerned
        let levi = bodies.insert(r::RigidBodyBuilder::kinematic_position_based().translation(v3(Vec3::new(0.0, -5.0, 0.0))).build());
        cols.insert_with_parent(r::ColliderBuilder::capsule_z(0.24, 0.15).translation(v3(Vec3::new(0.0, 0.42, 0.0))).friction(0.4).build(), levi, &mut bodies);
        cols.insert_with_parent(r::ColliderBuilder::cuboid(0.12, 0.16, 0.24).translation(v3(Vec3::new(0.0, 0.16, 0.0))).friction(0.2).build(), levi, &mut bodies);
        let mut params = r::IntegrationParameters::default();
        params.dt = 1.0 / 60.0;
        Physics { bodies, cols, pipeline: r::PhysicsPipeline::new(), islands: r::IslandManager::new(), broad: r::DefaultBroadPhase::new(), narrow: r::NarrowPhase::new(), joints: r::ImpulseJointSet::new(), multi: r::MultibodyJointSet::new(), ccd: r::CCDSolver::new(), params, levi }
    }
    fn step(&mut self) {
        self.pipeline.step(&na::Vector3::new(0.0, -G, 0.0), &self.params, &mut self.islands, &mut self.broad, &mut self.narrow, &mut self.bodies, &mut self.cols, &mut self.joints, &mut self.multi, &mut self.ccd, None, &(), &());
    }
    fn remove(&mut self, h: RigidBodyHandle) {
        self.bodies.remove(h, &mut self.islands, &mut self.cols, &mut self.joints, &mut self.multi, true);
    }
    pub fn vel(&self, h: RigidBodyHandle) -> Vec3 {
        self.bodies.get(h).map_or(Vec3::ZERO, |b| g3(b.linvel()))
    }
    pub fn awake(&self) -> bool {
        self.bodies.iter().any(|(_, b)| b.is_dynamic() && !b.is_sleeping())
    }
}

pub struct World {
    pub ppu: f32,
    /// every monitor, and the part of each not under the taskbar, in desktop pixels
    pub screens: Vec<(RECT, RECT)>,
    pub things: Vec<Thing>,
    pub puffs: Vec<Puff>,
    pub photos: Vec<Photo>,
    pub wild: Vec<crate::wild::Critter>,
    pub stains: Vec<crate::wild::Stain>,
    pub rips: Vec<crate::rip::Rip>,
    pub phys: Physics,
    pub rng: Rng,
    pub noises: Vec<Noise>,
    pub coins_popped: Vec<(Vec3, u32)>,
    pub time: f32,
    next: u32,
    pub cursor: Vec2,
    pub cursor_v: Vec2,
    pub treats: Vec<Vec3>,
}

pub const ROPE_N: usize = 9;
const BEAD: f32 = 0.066;

impl World {
    pub fn new(seed: u64) -> World {
        World { ppu: 150.0, screens: vec![], things: vec![], puffs: vec![], photos: vec![], wild: vec![], stains: vec![], rips: vec![], phys: Physics::new(), rng: Rng(seed | 1), noises: vec![], coins_popped: vec![], time: 0.0, next: 1, cursor: Vec2::ZERO, cursor_v: Vec2::ZERO, treats: vec![] }
    }

    pub fn fresh(&mut self) -> u32 {
        self.next += 1;
        self.next - 1
    }

    // ---- where things are on screen ------------------------------------------------------------
    pub fn to_screen(&self, p: Vec3) -> Vec2 {
        let (s, c) = cam();
        Vec2::new(p.x * self.ppu, (p.z * s - p.y * c) * self.ppu)
    }
    /// The floor under a pixel.
    pub fn to_floor(&self, px: Vec2) -> Vec2 {
        Vec2::new(px.x / self.ppu, px.y / (self.ppu * cam().0))
    }
    /// The monitor nearest a pixel: (all of it, without the taskbar).
    pub fn screen_at(&self, px: Vec2) -> (RECT, RECT) {
        let d = |q: &RECT| {
            let dx = (q.left as f32 - px.x).max(px.x - q.right as f32).max(0.0);
            let dy = (q.top as f32 - px.y).max(px.y - q.bottom as f32).max(0.0);
            dx * dx + dy * dy
        };
        self.screens.iter().copied().min_by(|a, b| d(&a.0).total_cmp(&d(&b.0))).unwrap_or((RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, RECT { left: 0, top: 0, right: 1920, bottom: 1032 }))
    }
    /// The nearest spot on the floor that's properly on screen. `m` keeps that far from the sides.
    pub fn clamp(&self, p: Vec2, m: f32, tall: f32) -> Vec2 {
        let (s, c) = cam();
        let px = Vec2::new(p.x * self.ppu, p.y * self.ppu * s);
        let (_, w) = self.screen_at(px);
        let x = p.x.clamp(w.left as f32 / self.ppu + m, (w.right as f32 / self.ppu - m).max(w.left as f32 / self.ppu + m));
        let top = (w.top as f32 / self.ppu + tall * c) / s;
        let bot = (w.bottom as f32 / self.ppu) / s - m * 0.6;
        Vec2::new(x, p.y.clamp(top.min(bot), bot))
    }
    /// The furthest up the screen he can stand and still be all there.
    pub fn top(&self, p: Vec2, tall: f32) -> f32 {
        let (s, c) = cam();
        let px = Vec2::new(p.x, p.y * s) * self.ppu;
        (self.screen_at(px).1.top as f32 / self.ppu + tall * c) / s
    }
    /// The bottom edge of the screen he's on, as a floor z.
    pub fn bottom(&self, p: Vec2) -> f32 {
        let px = Vec2::new(p.x, p.y * cam().0) * self.ppu;
        (self.screen_at(px).1.bottom as f32 / self.ppu) / cam().0 - 0.24
    }
    pub fn random_spot(&mut self, near: Vec2) -> Vec2 {
        let px = Vec2::new(near.x, near.y * cam().0) * self.ppu;
        let w = self.screen_at(px).1;
        let p = Vec2::new(self.rng.range(w.left as f32, w.right as f32), self.rng.range(w.top as f32, w.bottom as f32));
        self.clamp(self.to_floor(p), 0.5, TALL)
    }

    // ---- things ----------------------------------------------------------------------------------
    pub fn get(&self, id: u32) -> Option<&Thing> {
        self.things.iter().find(|t| t.id == id && !t.gone)
    }
    pub fn get_mut(&mut self, id: u32) -> Option<&mut Thing> {
        self.things.iter_mut().find(|t| t.id == id && !t.gone)
    }
    pub fn find(&self, kind: &str) -> Option<u32> {
        self.things.iter().find(|t| t.kind.id == kind && !t.gone).map(|t| t.id)
    }
    pub fn having(&self, d: Does) -> Option<u32> {
        self.things.iter().find(|t| t.kind.does == d && !t.gone).map(|t| t.id)
    }
    pub fn radius(k: &Item) -> f32 {
        match k.shape {
            Shape::Ball(r) => r,
            Shape::Box(x, y, z) => x.max(y).max(z),
            Shape::Cap(h, r) => h + r,
            Shape::Disc(r, _) => r,
            Shape::Fixed(r) => r,
        }
    }

    pub fn spawn(&mut self, kind: &'static Item, at: Vec3) -> u32 {
        let id = self.next;
        self.next += 1;
        let mut t = Thing { id, kind, pos: at, rot: Quat::from_rotation_y(self.rng.range(-0.6, 0.6)), body: None, chain: vec![], hold: Hold::Free, hold_end: 0, bite: ROPE_N / 2, age: 0.0, on: 0.0, phase: self.rng.f() * TAU, wear: 0.0, thrown: 0.0, from: Vec2::ZERO, throw_dir: Vec2::ZERO, bounces: 0, loose: false, heading: 0.0, sprite: None, drawn: None, merged: false, gone: false };
        let col = match kind.shape {
            Shape::Ball(q) => Some(r::ColliderBuilder::ball(q)),
            Shape::Box(x, y, z) => Some(r::ColliderBuilder::round_cuboid((x - 0.006).max(0.003), (y - 0.006).max(0.003), (z - 0.006).max(0.003), 0.006)),
            Shape::Cap(h, q) => Some(r::ColliderBuilder::capsule_x(h, q)),
            Shape::Disc(q, h) => Some(r::ColliderBuilder::cylinder(h, q)),
            Shape::Fixed(_) => None,
        };
        if kind.does == Does::Rope {
            let mut last: Option<RigidBodyHandle> = None;
            for i in 0..ROPE_N {
                let p = at + Vec3::new((i as f32 - (ROPE_N - 1) as f32 / 2.0) * BEAD, 0.04, 0.0);
                let h = self.phys.bodies.insert(r::RigidBodyBuilder::dynamic().translation(v3(p)).linear_damping(0.9).angular_damping(2.5).ccd_enabled(true).build());
                self.phys.cols.insert_with_parent(r::ColliderBuilder::ball(0.028).friction(0.9).restitution(0.1).mass(0.09).collision_groups(r::InteractionGroups::new(r::Group::GROUP_2, r::Group::GROUP_1)).build(), h, &mut self.phys.bodies);
                if let Some(l) = last {
                    self.phys.joints.insert(l, h, r::SphericalJointBuilder::new().local_anchor1(na::Point3::new(BEAD / 2.0, 0.0, 0.0)).local_anchor2(na::Point3::new(-BEAD / 2.0, 0.0, 0.0)), true);
                }
                last = Some(h);
                t.chain.push(h);
            }
        } else if let Some(c) = col {
            let h = self.phys.bodies.insert(r::RigidBodyBuilder::dynamic().translation(v3(at)).rotation(v3(Vec3::Y * 0.3)).linear_damping(kind.drag).angular_damping(kind.drag * 1.6 + 0.3).ccd_enabled(true).build());
            self.phys.cols.insert_with_parent(c.mass(kind.mass).friction(if kind.does == Does::Melt { 0.03 } else { 0.7 }).restitution(kind.bounce).restitution_combine_rule(r::CoefficientCombineRule::Max).build(), h, &mut self.phys.bodies);
            t.body = Some(h);
        } else {
            t.pos.y = 0.0;
            t.rot = Quat::IDENTITY;
        }
        self.things.push(t);
        id
    }

    pub fn remove(&mut self, id: u32) {
        if let Some(t) = self.things.iter_mut().find(|t| t.id == id) {
            t.gone = true;
        }
    }
    fn sweep(&mut self) {
        let phys = &mut self.phys;
        self.things.retain(|t| {
            if t.gone {
                for &h in t.body.iter().chain(&t.chain) {
                    phys.remove(h);
                }
            }
            !t.gone
        });
        self.photos.retain(|p| !p.gone);
    }

    /// Everything falls into place again after the screen changes shape.
    pub fn wake(&mut self) {
        for t in &self.things {
            for &h in t.body.iter().chain(&t.chain) {
                if let Some(b) = self.phys.bodies.get_mut(h) {
                    b.wake_up(true);
                }
            }
        }
        for i in 0..self.things.len() {
            if self.things[i].body.is_none() && self.things[i].chain.is_empty() {
                let (p, r) = (self.things[i].pos, Self::radius(self.things[i].kind));
                let c = self.clamp(Vec2::new(p.x, p.z), r, TALL * 0.8);
                self.things[i].pos = Vec3::new(c.x, p.y, c.y);
            }
        }
    }
    /// He's a different size: keep things where they are on screen.
    pub fn rescale(&mut self, k: f32) {
        for r in &mut self.rips {
            r.at *= k;
            r.stale();
        }
        for t in &mut self.things {
            t.pos.x *= k;
            t.pos.z *= k;
            t.drawn = None;
            // a chain moves as one piece, or it would be stretched
            let mid = t.chain.get(ROPE_N / 2).and_then(|&h| self.phys.bodies.get(h)).map(|b| g3(b.translation()));
            for &h in t.body.iter().chain(&t.chain) {
                if let Some(b) = self.phys.bodies.get_mut(h) {
                    let p = g3(b.translation());
                    let about = mid.unwrap_or(p);
                    b.set_translation(v3(Vec3::new(p.x + about.x * (k - 1.0), p.y, p.z + about.z * (k - 1.0))), true);
                }
            }
        }
        self.wake();
    }

    /// How far a throw has come, as a share of the screen's width (so his size makes no odds).
    pub fn flown(&self, t: &Thing) -> f32 {
        let at = self.to_screen(t.pos);
        let r = self.screen_at(at).1;
        at.distance(t.from) / (r.right - r.left).max(1) as f32
    }

    /// Put it exactly here.
    pub fn shove(&mut self, id: u32, to: Vec3) {
        let Some(t) = self.things.iter_mut().find(|t| t.id == id) else { return };
        for (n, &h) in t.body.iter().chain(&t.chain).enumerate() {
            self.phys.bodies[h].set_translation(v3(to + Vec3::X * n as f32 * 0.03), true);
        }
        t.pos = to;
    }
    /// Give it a shove.
    pub fn kick(&mut self, id: u32, v: Vec3, spin: Vec3) {
        let at = self.get(id).map(|t| self.to_screen(t.pos)).unwrap_or_default();
        let Some(t) = self.things.iter_mut().find(|t| t.id == id) else { return };
        t.thrown = 6.0;
        t.from = at;
        t.throw_dir = Vec2::new(v.x, v.z).normalize_or_zero();
        t.bounces = 0;
        for &h in t.body.iter().chain(&t.chain) {
            if let Some(b) = self.phys.bodies.get_mut(h) {
                b.set_linvel(v3(v), true);
                b.set_angvel(v3(spin), true);
            }
        }
    }
    pub fn speed(&self, t: &Thing) -> f32 {
        t.body.or(t.chain.first().copied()).map_or(0.0, |h| self.phys.vel(h).length())
    }

    /// Where a grabbed thing hangs: a little above the floor, under the cursor.
    pub fn hand(&self, lift: f32) -> Vec3 {
        let (s, c) = cam();
        let z = (self.cursor.y / self.ppu + lift * c) / s;
        Vec3::new(self.cursor.x / self.ppu, lift, z)
    }

    /// Let go, with the hand's real speed. Sideways goes sideways; up the screen goes away and up.
    pub fn throw(&mut self, id: u32) {
        let v = self.cursor_v / self.ppu;
        let speed = v.length();
        let Some(t) = self.get_mut(id) else { return };
        t.hold = Hold::Free;
        if t.body.is_none() && t.chain.is_empty() {
            return;
        }
        let glide = matches!(t.kind.does, Does::Glide | Does::Return);
        let k = if glide { 0.8 } else { 0.62 };
        let vel = Vec3::new(v.x * k, (speed * 0.24 + (-v.y).max(0.0) * 0.22).min(if glide { 2.2 } else { 6.5 }), v.y * k * 1.5).clamp_length_max(17.0);
        let spin = if glide { Vec3::Y * 22.0 } else { Vec3::new(vel.z, 0.0, -vel.x) * 2.2 };
        if speed > 1.2 {
            self.kick(id, vel, spin);
        } else {
            self.kick(id, Vec3::ZERO, Vec3::ZERO);
            if let Some(t) = self.get_mut(id) {
                t.thrown = 0.0;
            }
        }
    }

    // ---- time --------------------------------------------------------------------------------------

    /// Anything here that needs frames?
    pub fn lively(&self) -> bool {
        self.phys.awake()
            || !self.puffs.is_empty()
            || self.wild.iter().any(|c| c.moving())
            || self.rips.iter().any(|r| r.moving)
            || self.things.iter().any(|t| t.hold != Hold::Free || t.on > 0.0 && matches!(t.kind.does, Does::Sprinkler | Does::WindUp | Does::Drive) || t.kind.does == Does::Flutter)
            || self.photos.iter().any(|p| p.held || p.hauled || p.v.length() > 2.0 || p.rot.abs() > 0.05 && p.spin.abs() > 0.02)
    }

    pub fn step(&mut self, dt: f32, levi: Vec2, levi_y: f32, levi_yaw: f32, solid: bool) {
        self.time += dt;
        let hand_low = self.hand(0.45);
        let ppu = self.ppu;
        let mut shoves: Vec<(RigidBodyHandle, Vec3)> = vec![];
        for i in 0..self.things.len() {
            self.things[i].age += dt;
            if self.things[i].thrown > 0.0 {
                self.things[i].thrown -= dt;
            }
            self.special(i, dt, levi);
            let t = &mut self.things[i];
            if t.hold == Hold::Cursor {
                let aim = match t.kind.does {
                    Does::Laser => t.pos,
                    _ => hand_low,
                };
                if let Some(h) = t.body.or(t.chain.get(t.hold_end).copied()) {
                    if let Some(b) = self.phys.bodies.get_mut(h) {
                        let to = aim - g3(b.translation());
                        if t.kind.does != Does::Laser {
                            let v = (to * 26.0).clamp_length_max(60.0);
                            b.set_linvel(v3(v), true);
                            if t.chain.is_empty() {
                                let av = g3(b.angvel()) * 0.9;
                                b.set_angvel(v3(av), true);
                            }
                        }
                    }
                } else {
                    // furniture slides along the floor under the hand
                    let f = Vec2::new(self.cursor.x / ppu, self.cursor.y / (ppu * cam().0));
                    let want = Vec3::new(f.x, 0.0, f.y);
                    t.pos = t.pos.lerp(want, 1.0 - (-dt * 18.0).exp());
                }
            }
            // gliding things hang in the air and hold their line
            if matches!(t.kind.does, Does::Glide | Does::Return) && t.thrown > 0.0 && t.hold == Hold::Free {
                if let Some(h) = t.body {
                    let b = &self.phys.bodies[h];
                    let v = g3(b.linvel());
                    let flat = Vec2::new(v.x, v.z).length();
                    if t.pos.y > 0.08 && flat > 0.8 {
                        let mut a = Vec3::Y * (G * (0.93 - 0.02 * flat).clamp(0.6, 0.95));
                        if t.kind.does == Does::Return {
                            // round it comes
                            a += Vec3::new(-v.z, 0.0, v.x) * 2.6 / flat.max(1.0) * 2.0 - Vec3::new(v.x, 0.0, v.z) * 0.1;
                        }
                        shoves.push((h, a * dt));
                    }
                }
            }
        }
        for (h, dv) in shoves {
            if let Some(b) = self.phys.bodies.get_mut(h) {
                let v = g3(b.linvel()) + dv;
                b.set_linvel(v3(v), true);
                // stay level
                let q = gq(b.rotation());
                let tilt = (q * Vec3::Y).cross(Vec3::Y);
                let yaw = g3(b.angvel()).y;
                b.set_angvel(v3(tilt * 9.0 + Vec3::Y * yaw), true);
            }
        }
        if self.phys.awake() {
            if let Some(b) = self.phys.bodies.get_mut(self.phys.levi) {
                let p = if solid { Vec3::new(levi.x, levi_y, levi.y) } else { Vec3::new(0.0, -5.0, 0.0) };
                b.set_next_kinematic_position(na::Isometry3::new(v3(p), v3(Vec3::Y * levi_yaw)));
            }
            let steps = ((dt * 60.0).round() as usize).clamp(1, 4);
            let before: Vec<f32> = self.things.iter().map(|t| t.body.map_or(0.0, |h| self.phys.vel(h).y)).collect();
            for _ in 0..steps {
                self.phys.step();
            }
            for i in 0..self.things.len() {
                self.after(i, before[i]);
            }
        }
        self.sweep();
        self.step_puffs(dt);
        self.step_photos(dt);
    }

    fn after(&mut self, i: usize, vy_before: f32) {
        let handles: Vec<RigidBodyHandle> = self.things[i].body.iter().chain(&self.things[i].chain).copied().collect();
        // the edges of the screen are walls
        for &h in &handles {
            let p = g3(self.phys.bodies[h].translation());
            let m = Self::radius(self.things[i].kind).min(0.12);
            let c = self.clamp(Vec2::new(p.x, p.z), m, 0.05);
            let off = c - Vec2::new(p.x, p.z);
            if off.length_squared() > 1e-8 || p.y < -0.5 {
                let bounce = self.things[i].kind.bounce.max(0.25);
                let b = &mut self.phys.bodies[h];
                let mut v = g3(b.linvel());
                if off.x * v.x < 0.0 {
                    v.x *= -bounce;
                }
                if off.y * v.z < 0.0 {
                    v.z *= -bounce;
                }
                b.set_translation(v3(Vec3::new(c.x, p.y.max(0.02), c.y)), true);
                b.set_linvel(v3(v), true);
            }
        }
        // the top edge is wherever you see it, however high the thing is flying
        let (sn, cs) = cam();
        let r = Self::radius(self.things[i].kind).min(0.2);
        let mut uphill = false;
        for &h in &handles {
            let p = g3(self.phys.bodies[h].translation());
            let top = self.screen_at(self.to_screen(Vec3::new(p.x, 0.0, p.z))).1.top as f32 / self.ppu;
            let over = top + r - (p.z * sn - p.y * cs);
            // the strip along the top where he couldn't stand to fetch it: things roll back down
            let reach = self.top(Vec2::new(p.x, p.z), TALL) - 0.30;
            let b = &mut self.phys.bodies[h];
            let mut v = g3(b.linvel());
            if over > 0.0 {
                let into = v.z * sn - v.y * cs;
                if into < 0.0 {
                    let k = -(1.0 + self.things[i].kind.bounce.clamp(0.35, 0.85)) * into;
                    v.z += sn * k;
                    v.y -= cs * k;
                    if into < -1.5 {
                        self.noises.push(Noise::Bounce((-into / 7.0).min(1.0)));
                    }
                }
                let y = (p.y - cs * over).max(r.min(p.y));
                b.set_translation(v3(Vec3::new(p.x, y, (top + r + y * cs) / sn)), true);
                b.set_linvel(v3(v), true);
            } else if p.z < reach && self.things[i].hold == Hold::Free {
                uphill = true;
                if p.y < r * 2.0 + 0.1 && v.z < 1.6 {
                    v.z += 11.0 / 60.0;
                    b.set_linvel(v3(v), true);
                }
            }
        }
        // carpet: things rolling slowly along the floor come to a proper stop
        if self.things[i].hold == Hold::Free && self.things[i].on <= 0.0 && !uphill {
            let r = Self::radius(self.things[i].kind);
            for &h in &handles {
                let b = &mut self.phys.bodies[h];
                let mut v = g3(b.linvel());
                // the liveliest balls tire a little on every bounce once the throw is over
                if self.things[i].thrown <= 0.0 && v.y > 0.2 && b.translation().y < r * 1.3 + 0.03 {
                    v.y *= 0.8;
                    b.set_linvel(v3(v), true);
                }
                if b.translation().y < r * 1.15 + 0.02 && v.y.abs() < 0.7 && v.length() < 0.9 {
                    let k = if v.length() < 0.05 { 0.6 } else { 0.965 };
                    let w = g3(b.angvel()) * k;
                    b.set_linvel(v3(Vec3::new(v.x * k, if v.y > 0.0 { v.y * 0.5 } else { v.y }, v.z * k)), false);
                    b.set_angvel(v3(w), false);
                }
            }
        }
        let t = &mut self.things[i];
        if let Some(h) = t.body {
            let b = &self.phys.bodies[h];
            t.pos = g3(b.translation());
            t.rot = gq(b.rotation());
            let vy = b.linvel().y;
            // came down on something
            if t.hold == Hold::Free && vy_before < -0.9 && vy > vy_before * 0.35 {
                t.bounces += 1;
                let hard = (-vy_before / 6.0).min(1.0);
                self.noises.push(Noise::Bounce(hard));
                let (does, pos, thrown) = (t.kind.does, t.pos, t.thrown > 0.0);
                match does {
                    Does::Squeak if hard > 0.3 => self.noises.push(Noise::Squeak),
                    Does::Honk if hard > 0.3 => self.noises.push(Noise::Honk),
                    Does::Burst if thrown && hard > 0.25 => {
                        t.gone = true;
                        self.burst(pos, 26, Q::Dot, [0.95, 0.97, 1.0, 1.0], 0.022, 1.7);
                        self.noises.push(Noise::Thud);
                    }
                    Does::Treats if self.treats.len() < 3 && self.rng.chance(0.35 * hard + 0.15) => self.treats.push(pos),
                    _ => {}
                }
            }
        } else if let Some(&h) = t.chain.get(ROPE_N / 2) {
            t.pos = g3(self.phys.bodies[h].translation());
        }
    }

    /// The things that move by themselves.
    fn special(&mut self, i: usize, dt: f32, levi: Vec2) {
        let time = self.time;
        let does = self.things[i].kind.does;
        let mut fx: Vec<Bit> = vec![];
        let floor_cursor = self.to_floor(self.cursor);
        let rng = &mut self.rng;
        let t = &mut self.things[i];
        let mut drive: Option<(f32, f32)> = None;
        match does {
            Does::Flutter => {
                t.phase += dt;
                // away from him, back towards where it likes to be
                let me = Vec2::new(t.pos.x, t.pos.z);
                let away = me - levi;
                let mut v = Vec2::new((time * 1.3 + t.phase * 0.1).sin() + (time * 2.9).cos() * 0.6, (time * 1.7).cos() + (time * 0.7).sin()) * 0.55;
                if away.length() < 1.3 {
                    v += away.normalize_or(Vec2::X) * (1.3 - away.length()) * 3.4;
                }
                if t.hold == Hold::Free {
                    let p = me + v * dt;
                    t.pos = Vec3::new(p.x, 0.55 + 0.22 * (time * 2.1).sin() + (1.3 - away.length()).clamp(0.0, 1.0) * 0.45, p.y);
                    t.heading += (v.x.atan2(v.y) - t.heading).sin() * dt * 5.0;
                    t.rot = Quat::from_rotation_y(t.heading);
                }
            }
            Does::WindUp if t.on > 0.0 => {
                t.on = (t.on - dt).max(0.0);
                t.heading += (time * 3.1).sin() * dt * 3.0 + (time * 7.7).cos() * dt * 2.0;
                drive = Some((1.5 * (t.on / 2.0).min(1.0), t.heading));
            }
            Does::Drive if t.on > 0.0 => {
                let to = floor_cursor - Vec2::new(t.pos.x, t.pos.z);
                let want = to.x.atan2(to.y);
                let go = ((to.length() - 0.25) * 2.2).clamp(0.0, 4.2);
                if go > 0.1 {
                    t.heading += crate::body::wrap(want - t.heading).clamp(-4.5 * dt, 4.5 * dt);
                }
                drive = Some((go, t.heading));
            }
            Does::Sprinkler if t.on > 0.0 => {
                t.on -= dt;
                t.phase += dt * 6.0;
                let base = t.pos + Vec3::Y * 0.14;
                for k in 0..2 {
                    if rng.chance(dt * 38.0) {
                        let a = t.phase + k as f32 * std::f32::consts::PI + rng.range(-0.2, 0.2);
                        let s = rng.range(1.0, 2.2);
                        fx.push(Bit { p: base, v: Vec3::new(a.cos() * s, rng.range(2.6, 3.6), a.sin() * s), kind: Q::Drop, size: rng.range(0.014, 0.024), grow: 0.0, col: [0.55, 0.80, 0.98, 0.85], life: 0.9, age: 0.0, g: 1.0, spin: 0.0, text: None });
                    }
                }
            }
            Does::Wand if t.hold == Hold::Cursor => t.phase += dt,
            Does::Bubbles if t.hold == Hold::Cursor => {
                let s = self.cursor_v.length() / self.ppu;
                if s > 1.0 && rng.chance((s * dt * 2.2).min(0.6)) {
                    let p = Vec3::new(t.pos.x, t.pos.y + 0.13, t.pos.z);
                    fx.push(Bit { p, v: Vec3::new(self.cursor_v.x / self.ppu * 0.10 + rng.range(-0.15, 0.15), rng.range(0.05, 0.35), rng.range(-0.2, 0.2)), kind: Q::Bubble, size: rng.range(0.035, 0.085), grow: 0.0, col: [0.72, 0.88, 1.0, 0.9], life: rng.range(3.5, 7.0), age: 0.0, g: 0.012, spin: 0.0, text: None });
                }
            }
            _ => {}
        }
        if let (Some((go, heading)), Some(h)) = (drive, t.body) {
            let b = &mut self.phys.bodies[h];
            let v = g3(b.linvel());
            b.set_linvel(v3(Vec3::new(heading.sin() * go, v.y.min(0.5), heading.cos() * go)), true);
            // wheels down, nose first
            b.set_rotation(na::UnitQuaternion::from_scaled_axis(v3(Vec3::Y * heading)), true);
            b.set_angvel(v3(Vec3::ZERO), true);
        }
        let bubbles = does == Does::Bubbles;
        for f in fx {
            self.add_bit(f, bubbles);
        }
    }

    // ---- particles ---------------------------------------------------------------------------------

    pub fn add_bit(&mut self, b: Bit, bubbles: bool) {
        let ppu = self.ppu;
        // join a nearby puff so they share one small picture
        let near = self.puffs.iter_mut().filter(|p| p.bubbles == bubbles && p.bits.len() < 70).find(|p| p.bits.first().is_some_and(|q| (q.p - b.p).length() * ppu < 260.0));
        match near {
            Some(p) => p.bits.push(b),
            None => {
                let id = self.next;
                self.next += 1;
                self.puffs.push(Puff { id, bits: vec![b], sprite: None, bubbles });
            }
        }
    }
    pub fn burst(&mut self, at: Vec3, n: usize, kind: Q, col: [f32; 4], size: f32, speed: f32) {
        for _ in 0..n {
            let a = self.rng.range(0.0, TAU);
            let s = self.rng.range(0.2, 1.0) * speed;
            let up = self.rng.range(0.4, 1.3) * speed;
            let z = size * self.rng.range(0.6, 1.4);
            let life = self.rng.range(0.4, 0.9);
            let spin = self.rng.range(-5.0, 5.0);
            self.add_bit(Bit { p: at, v: Vec3::new(a.cos() * s, up, a.sin() * s), kind, size: z, grow: 0.0, col, life, age: 0.0, g: 0.6, spin, text: None }, false);
        }
    }
    pub fn confetti(&mut self, at: Vec3) {
        for (_, c) in catalog::COLOURS.iter().skip(1) {
            self.burst(at, 7, Q::Box, [c[0], c[1], c[2], 1.0], 0.016, 2.6);
        }
    }
    pub fn hearts(&mut self, at: Vec3, n: usize) {
        for _ in 0..n {
            let v = Vec3::new(self.rng.range(-0.25, 0.25), self.rng.range(0.35, 0.7), 0.0);
            let size = self.rng.range(0.035, 0.06);
            self.add_bit(Bit { p: at + Vec3::new(v.x * 0.5, 0.0, 0.0), v, kind: Q::Heart, size, grow: 0.0, col: [0.98, 0.36, 0.47, 1.0], life: 1.3, age: 0.0, g: -0.02, spin: 0.0, text: None }, false);
        }
    }
    pub fn say(&mut self, at: Vec3, s: &str, col: [f32; 4]) {
        self.add_bit(Bit { p: at, v: Vec3::Y * 0.42, kind: Q::Text, size: 0.10, grow: 0.0, col, life: 1.6, age: 0.0, g: 0.0, spin: 0.0, text: Some(s.into()) }, false);
    }
    pub fn zed(&mut self, at: Vec3) {
        let x = self.rng.range(0.05, 0.16);
        self.add_bit(Bit { p: at, v: Vec3::new(x, 0.20, 0.0), kind: Q::Zed, size: 0.03, grow: 0.022, col: [0.62, 0.70, 0.92, 0.95], life: 2.4, age: 0.0, g: 0.0, spin: 0.15, text: None }, false);
    }
    pub fn coins(&mut self, at: Vec3, n: u32) {
        if n == 0 {
            return;
        }
        for _ in 0..n.min(8) {
            let v = Vec3::new(self.rng.range(-0.5, 0.5), self.rng.range(1.6, 2.4), 0.0);
            self.add_bit(Bit { p: at, v, kind: Q::Coin, size: 0.038, grow: 0.0, col: [0.98, 0.78, 0.22, 1.0], life: 0.85, age: 0.0, g: 0.45, spin: 0.0, text: None }, false);
        }
        self.say(at + Vec3::Y * 0.12, &format!("+{n}"), [0.98, 0.76, 0.18, 1.0]);
    }

    fn step_puffs(&mut self, dt: f32) {
        for p in &mut self.puffs {
            for b in &mut p.bits {
                b.age += dt;
                b.v.y -= G * b.g * dt;
                if b.kind == Q::Bubble {
                    b.v.x += (b.age * 2.3 + b.size * 90.0).sin() * 0.35 * dt;
                    b.v *= 1.0 - 0.35 * dt;
                }
                b.p += b.v * dt;
                b.size += b.grow * dt;
                if b.p.y < 0.0 && b.g > 0.0 {
                    b.p.y = 0.0;
                    if b.kind == Q::Drop || b.kind == Q::Bubble {
                        b.age = b.life;
                    } else {
                        b.v = Vec3::ZERO;
                    }
                }
            }
            let mut popped = false;
            p.bits.retain(|b| {
                let live = b.age < b.life;
                popped |= !live && b.kind == Q::Bubble;
                live
            });
            if popped {
                self.noises.push(Noise::Pop);
            }
        }
        self.puffs.retain(|p| !p.bits.is_empty());
    }

    fn step_photos(&mut self, dt: f32) {
        let (cursor, cv) = (self.cursor, self.cursor_v);
        for i in 0..self.photos.len() {
            let p = &mut self.photos[i];
            p.age += dt;
            if p.held {
                if p.resizing {
                    let d = (cursor - p.c).abs().max(Vec2::splat(40.0));
                    let k = (d.x / p.half().x).max(d.y / p.half().y).clamp(0.9, 1.1);
                    let long = (p.size.x.max(p.size.y) * k).clamp(110.0, 900.0);
                    p.size *= long / p.size.x.max(p.size.y);
                } else {
                    p.c = cursor - p.grab;
                    p.v = cv;
                    // hangs from where it's held
                    p.spin += (-p.rot * 60.0 - p.spin * 9.0 + cv.x * 0.006 * p.grab.y.signum() * -1.0) * dt;
                    p.rot = (p.rot + p.spin * dt).clamp(-0.5, 0.5);
                }
                p.dirty = true;
            } else if !p.hauled {
                p.c += p.v * dt;
                p.v *= (-dt * 5.5).exp();
                p.spin += (-(p.rot) * 45.0 - p.spin * 6.0) * dt;
                let before = p.rot;
                p.rot += p.spin * dt;
                if (p.rot - before).abs() > 1e-4 {
                    p.dirty = true;
                }
                if p.v.length() < 2.0 {
                    p.v = Vec2::ZERO;
                }
                // flicked off the edge
                let (c, h) = (p.c, p.half() * 0.75);
                let on = self.screens.iter().any(|(m, _)| c.x + h.x > m.left as f32 && c.x - h.x < m.right as f32 && c.y + h.y > m.top as f32 && c.y - h.y < m.bottom as f32);
                if !on {
                    self.photos[i].gone = true;
                }
            }
        }
    }

    // ---- pictures -------------------------------------------------------------------------------------

    /// Everything about a thing except its shadow.
    pub fn draws(&self, t: &Thing, out: &mut Scene) {
        let k = t.kind;
        let base = Mat4::from_rotation_translation(t.rot, t.pos) * Mat4::from_scale(Vec3::splat(k.scale));
        match k.does {
            Does::Rope => {
                for (i, &h) in t.chain.iter().enumerate() {
                    let b = &self.phys.bodies[h];
                    let (p, q) = (g3(b.translation()), gq(b.rotation()));
                    let end = i == 0 || i == ROPE_N - 1;
                    let mut q = q;
                    if i == 0 {
                        q *= Quat::from_rotation_y(std::f32::consts::PI);
                    }
                    out.draws.push(Draw::new(if end { "rope_knot" } else { "rope_seg" }, Mat4::from_rotation_translation(q, p)));
                }
            }
            Does::Flutter => {
                let flap = (t.phase * 26.0).sin() * 0.95;
                out.draws.push(Draw::new("butterfly_body", base));
                out.draws.push(Draw::new("butterfly_l", base * Mat4::from_rotation_z(flap)));
                out.draws.push(Draw::new("butterfly_r", base * Mat4::from_rotation_z(-flap)));
            }
            Does::Wand if t.hold == Hold::Cursor => {
                let tip = t.pos;
                let q = Quat::from_rotation_z(-0.7);
                out.draws.push(Draw::new("wand_handle", Mat4::from_rotation_translation(q, tip + Vec3::new(-0.32, 0.28, 0.0))));
                let sway = Quat::from_rotation_z((self.cursor_v.x / self.ppu * -0.12).clamp(-1.0, 1.0) + (self.time * 5.0).sin() * 0.12);
                out.draws.push(Draw::new("feather", Mat4::from_rotation_translation(sway, tip)));
            }
            Does::Wand => {
                out.draws.push(Draw::new("wand_handle", base));
                out.draws.push(Draw::new("feather", base * Mat4::from_translation(Vec3::new(0.42, 0.0, 0.0)) * Mat4::from_rotation_x(1.5)));
            }
            Does::Bowl => {
                out.draws.push(Draw::new("bowl", base));
                if t.wear < 0.98 {
                    let left = 1.0 - t.wear;
                    out.draws.push(Draw::new("bowl_kibble", base * Mat4::from_translation(Vec3::Y * (-0.045 * t.wear)) * Mat4::from_scale(Vec3::new(0.4 + 0.6 * left, 1.0, 0.4 + 0.6 * left))));
                }
            }
            Does::Pool => {
                out.draws.push(Draw::new("kiddie_pool", base));
                let mut w = Draw::new("pool_water", base * Mat4::from_translation(Vec3::Y * 0.004 * (self.time * 3.0).sin()));
                w.alpha = 0.82;
                out.draws.push(w);
            }
            Does::Jump => {
                out.draws.push(Draw::new("agility_jump", base));
                let fall = t.on.clamp(0.0, 1.0);
                out.draws.push(Draw::new("jump_bar", base * Mat4::from_translation(Vec3::new(0.0, 0.33 * (1.0 - fall) + 0.02, 0.0))));
            }
            _ => {
                let bite = if k.cat == Cat::Food { 1.0 - 0.55 * t.wear } else { 1.0 };
                let mut d = Draw::new(k.mesh, base * Mat4::from_scale(Vec3::splat(bite)));
                if k.does == Does::Melt {
                    d.alpha = 0.85;
                }
                out.draws.push(d);
            }
        }
    }

    pub fn shadow(&self, p: Vec3, rx: f32, dark: f32, out: &mut Scene) {
        let up = p.y.max(0.0);
        let a = dark / (1.0 + up * 1.6);
        let r = rx * (1.0 + up * 0.35) * self.ppu;
        let c = self.to_screen(Vec3::new(p.x, 0.0, p.z));
        out.under.push(Quad::new(Q::Shadow, c, Vec2::new(r, r * cam().0), [0.0, 0.0, 0.02, a]));
    }

    pub fn thing_scene(&self, t: &Thing, out: &mut Scene) {
        if t.kind.does == Does::Rope {
            for (i, &h) in t.chain.iter().enumerate() {
                if i % 2 == 0 {
                    self.shadow(g3(self.phys.bodies[h].translation()) - Vec3::Y * 0.03, 0.075, 0.35, out);
                }
            }
        } else {
            let r = Self::radius(t.kind);
            let low = if matches!(t.kind.shape, Shape::Fixed(_)) && t.kind.does != Does::Flutter { 0.0 } else { t.pos.y - r.min(0.09) };
            self.shadow(Vec3::new(t.pos.x, low, t.pos.z + 0.01), r * 1.45, 0.42, out);
        }
        if t.kind.does == Does::Glow {
            let c = self.to_screen(t.pos);
            out.under.push(Quad::new(Q::Glow, c, Vec2::splat(self.ppu * 0.30), [0.55, 1.0, 0.65, 0.55]));
        }
        self.draws(t, out);
        if t.kind.does == Does::Laser && t.hold == Hold::Cursor {
            let c = self.cursor;
            out.over.push(Quad::new(Q::Glow, c, Vec2::splat(self.ppu * 0.11), [1.0, 0.15, 0.15, 0.8]));
            out.over.push(Quad::new(Q::Dot, c, Vec2::splat(self.ppu * 0.022), [1.0, 0.55, 0.5, 1.0]));
        }
    }

    /// The piece of desktop a thing covers, shadow and all.
    pub fn thing_rect(&self, t: &Thing) -> RECT {
        let (s, c) = cam();
        let mut lo = Vec2::MAX;
        let mut hi = Vec2::MIN;
        let mut add = |p: Vec2, r: f32| {
            lo = lo.min(p - r);
            hi = hi.max(p + r);
        };
        if t.kind.does == Does::Rope {
            for &h in &t.chain {
                let p = g3(self.phys.bodies[h].translation());
                add(self.to_screen(p), 0.11 * self.ppu);
                add(self.to_screen(Vec3::new(p.x, 0.0, p.z)), 0.10 * self.ppu);
            }
        } else {
            let r = Self::radius(t.kind);
            let tall = match t.kind.does {
                Does::Den => 1.15,
                Does::Tunnel | Does::Jump => 0.70,
                Does::Hydrant => 0.6,
                Does::Launch => 0.4,
                Does::Wand => 0.62,
                Does::Bed => 0.5,
                _ => match t.kind.shape {
                    Shape::Fixed(_) => 0.42,
                    _ => 0.0,
                },
            };
            if tall > 0.0 {
                add(self.to_screen(t.pos) - Vec2::Y * tall * c * self.ppu * 0.5, r.max(tall * 0.6) * 1.12 * self.ppu);
            } else {
                add(self.to_screen(t.pos), r * 1.35 * self.ppu + 2.0);
            }
            // the shadow, on the floor below
            let sh = self.to_screen(Vec3::new(t.pos.x, 0.0, t.pos.z));
            let rs = r * 1.5 * (1.0 + t.pos.y.max(0.0) * 0.35) * self.ppu;
            add(sh, 0.0);
            lo.x = lo.x.min(sh.x - rs);
            hi.x = hi.x.max(sh.x + rs);
            hi.y = hi.y.max(sh.y + rs * s + 2.0);
            if t.kind.does == Does::Glow {
                let g = self.to_screen(t.pos);
                lo = lo.min(g - 0.31 * self.ppu);
                hi = hi.max(g + 0.31 * self.ppu);
            }
        }
        RECT { left: lo.x.floor() as i32, top: lo.y.floor() as i32, right: hi.x.ceil() as i32, bottom: hi.y.ceil() as i32 }
    }

    /// What's under the cursor: the nearest thing you could pick up.
    pub fn hit(&self, px: Vec2) -> Option<u32> {
        let mut best = None;
        for t in &self.things {
            if t.gone || t.hold == Hold::Levi && t.kind.does != Does::Rope {
                continue;
            }
            let d = if t.kind.does == Does::Rope {
                t.chain.iter().map(|&h| self.to_screen(g3(self.phys.bodies[h].translation())).distance(px)).fold(f32::MAX, f32::min) - 0.05 * self.ppu
            } else {
                let r = Self::radius(t.kind);
                match t.kind.shape {
                    Shape::Fixed(_) if t.kind.does != Does::Flutter => {
                        // furniture: its floor print, plus a bit of its height
                        let c = self.to_screen(t.pos);
                        let tall = match t.kind.does {
                            Does::Den => 0.95,
                            Does::Tunnel => 0.6,
                            Does::Jump => 0.6,
                            Does::Hydrant => 0.52,
                            Does::Launch => 0.28,
                            _ => 0.16,
                        } * cam().1 * self.ppu;
                        let q = px - c;
                        let y = if q.y < 0.0 { (q.y + tall).min(0.0) } else { q.y };
                        (Vec2::new(q.x, y / 0.62).length()) - r * 0.95 * self.ppu
                    }
                    _ => self.to_screen(t.pos).distance(px) - (r.min(0.3) * 1.05).max(0.07) * self.ppu,
                }
            };
            if d < 4.0 && best.is_none_or(|(b, _)| d < b) {
                best = Some((d, t.id));
            }
        }
        best.map(|b| b.1)
    }

    pub fn photo_at(&self, px: Vec2) -> Option<usize> {
        (0..self.photos.len()).rev().find(|&i| {
            let p = &self.photos[i];
            let d = Vec2::from_angle(-p.rot).rotate(px - p.c).abs();
            let h = p.half();
            !p.gone && d.x < h.x + 4.0 && d.y < h.y + 4.0
        })
    }

    /// Hand back which end of the rope is nearer.
    pub fn rope_end(&self, t: &Thing, px: Vec2) -> usize {
        let at = |i: usize| self.to_screen(g3(self.phys.bodies[t.chain[i]].translation())).distance(px);
        if at(0) < at(ROPE_N - 1) { 0 } else { ROPE_N - 1 }
    }
    pub fn bead(&self, t: &Thing, i: usize) -> Vec3 {
        t.chain.get(i).map_or(t.pos, |&h| g3(self.phys.bodies[h].translation()))
    }

    /// Hold something at his mouth.
    pub fn carry(&mut self, id: u32, at: Vec3, q: Quat, v: Vec3, from: Vec3, rotation: Quat, weight: f32) {
        let Some(t) = self.things.iter_mut().find(|t| t.id == id) else { return };
        if let Some(&h) = t.chain.get(t.bite) {
            if let Some(b) = self.phys.bodies.get_mut(h) {
                b.set_translation(v3(from.lerp(at, weight)), true);
                b.set_linvel(v3(v), true);
            }
            return;
        }
        // held crossways, whatever it is
        let r = match t.kind.shape {
            Shape::Ball(r) => r * 0.55,
            _ => 0.0,
        };
        let off = q * Vec3::new(0.0, -r * 0.3, r);
        let turn = match t.kind.shape {
            Shape::Box(x, y, z) if z > x && z > y => Quat::from_rotation_y(1.57),
            _ => Quat::IDENTITY,
        };
        t.pos = from.lerp(at + off, weight);
        t.rot = rotation.slerp(q * turn, weight).normalize();
        if let Some(b) = t.body.and_then(|h| self.phys.bodies.get_mut(h)) {
            b.set_translation(v3(t.pos), false);
            b.set_rotation(na::UnitQuaternion::from_quaternion(na::Quaternion::new(t.rot.w, t.rot.x, t.rot.y, t.rot.z)), false);
            b.set_linvel(v3(v), false);
            b.sleep();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn world() -> World {
        let mut w = World::new(7);
        w.screens = vec![(RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, RECT { left: 0, top: 0, right: 1920, bottom: 1032 })];
        w
    }
    fn run(w: &mut World, secs: f32) {
        for _ in 0..(secs * 60.0) as usize {
            w.step(1.0 / 60.0, Vec2::new(-9.0, -9.0), 0.0, 0.0, false);
        }
    }
    #[test]
    fn everything_you_can_throw_comes_to_rest_on_screen() {
        for k in catalog::ITEMS.iter().filter(|k| k.cat != Cat::Wear) {
            let mut w = world();
            let id = w.spawn(k, Vec3::new(6.0, 0.8, 7.0));
            w.kick(id, Vec3::new(9.0, 4.0, -6.0), Vec3::splat(4.0));
            run(&mut w, 14.0);
            let Some(t) = w.get(id) else {
                assert_eq!(k.does, Does::Burst);
                continue;
            };
            let p = w.to_screen(t.pos);
            assert!(p.x > -5.0 && p.x < 1925.0 && p.y > -80.0 && p.y < 1085.0, "{} ended at {p}", k.id);
            assert!(t.pos.is_finite() && t.pos.y < 1.5, "{} at {}", k.id, t.pos);
            if k.does != Does::Flutter {
                assert!(!w.phys.awake(), "{} never settles", k.id);
            }
        }
    }
    #[test]
    fn hard_throws_bounce_off_every_edge_and_end_up_where_he_can_get_them() {
        for v in [Vec3::new(0.0, 6.5, -14.0), Vec3::new(-16.0, 5.0, -6.0), Vec3::new(16.0, 6.0, 2.0), Vec3::new(1.0, 6.5, 14.0), Vec3::new(3.0, 14.0, -3.0)] {
            for k in ["tennis_ball", "super_ball", "old_soccer_ball", "frisbee", "stick", "rope"] {
                let mut w = world();
                let id = w.spawn(catalog::get(k).unwrap(), Vec3::new(6.4, 0.6, 9.0));
                w.kick(id, v, Vec3::splat(3.0));
                for _ in 0..60 * 14 {
                    w.step(1.0 / 60.0, Vec2::new(-9.0, -9.0), 0.0, 0.0, false);
                    let t = w.get(id).unwrap();
                    let p = w.to_screen(t.pos);
                    assert!(p.y > -12.0 && p.x > -12.0 && p.x < 1932.0 && p.y < 1080.0, "{k} seen at {p}");
                }
                let t = w.get(id).unwrap();
                assert!(t.pos.z > w.top(Vec2::new(t.pos.x, t.pos.z), TALL) - 0.45, "{k} came to rest out of reach at {}", t.pos);
                assert!(!w.phys.awake(), "{k} still going");
            }
        }
    }
    #[test]
    fn the_floor_and_the_screen_agree() {
        let w = world();
        let px = Vec2::new(700.0, 500.0);
        let f = w.to_floor(px);
        assert!(w.to_screen(Vec3::new(f.x, 0.0, f.y)).distance(px) < 0.01);
    }
    #[test]
    fn a_quiet_world_asks_for_no_frames() {
        let mut w = world();
        let id = w.spawn(catalog::get("tennis_ball").unwrap(), Vec3::new(5.0, 1.0, 8.0));
        assert!(w.lively());
        run(&mut w, 12.0);
        assert!(w.get(id).is_some() && !w.lively());
    }
}
