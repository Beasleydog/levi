//! Levi's body in motion: gait, springs and blending between poses. Paws are planted in
//! the world and stay exactly where they touched down until it's their turn to step.

use crate::rig::{self, Extra, Pose, Rig, Solved, POSE_LEN};
use glam::{Mat4, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

pub const WALK: f32 = 0.75;
pub const TROT: f32 = 1.7;
pub const RUN: f32 = 3.6;

#[derive(Clone, Copy)]
struct Paw {
    /// on the floor, world units (x, z)
    at: Vec2,
    from: Vec2,
    /// 0..1 while in the air, none when planted
    air: Option<f32>,
    lift: f32,
}

#[derive(Clone, Copy, Default)]
struct Spring2 {
    p: Vec2,
    v: Vec2,
}
impl Spring2 {
    fn step(&mut self, push: Vec2, k: f32, c: f32, dt: f32) {
        let n = (dt / 0.009).ceil().max(1.0);
        for _ in 0..n as usize {
            self.v += (push - self.p * k - self.v * c) * (dt / n);
            self.p += self.v * (dt / n);
        }
        self.p = self.p.clamp(Vec2::splat(-1.5), Vec2::splat(1.5));
    }
}

pub struct Body {
    pub rig: Rig,
    /// where he is on the floor (x, z) and how high above it
    pub pos: Vec2,
    pub y: f32,
    pub vy: f32,
    pub yaw: f32,
    pub vel: Vec2,
    pub pose: Pose,
    rate: [f32; POSE_LEN],
    pub target: Pose,
    /// how quickly he settles into the target pose
    pub stiff: f32,
    paws: [Paw; 4],
    phase: f32,
    gait: f32,
    ears: [Spring2; 2],
    tail: Spring2,
    tag: Spring2,
    last_head: Vec3,
    last_head_v: Vec3,
    wag_phase: f32,
    pub time: f32,
    pub blink: f32,
    next_blink: f32,
    pub eye: Vec2,
    pub breath_hz: f32,
    /// quick additive shakes: whole body (wet dog), head (killing a toy)
    pub shake: f32,
    pub shake_head: f32,
    pub paddle: f32,
    pub chew: f32,
    pub pant: f32,
    pub step_sound: bool,
    pub solved: Solved,
    pub motion: f32,
}

pub fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Body {
    pub fn new(pos: Vec2) -> Body {
        let rig = Rig::load();
        let solved = rig::solve(&rig, &rig::STAND, &Extra::default());
        let mut s = Body {
            rig, pos, y: 0.0, vy: 0.0, yaw: 0.5, vel: Vec2::ZERO, pose: rig::STAND, rate: [0.0; POSE_LEN], target: rig::STAND, stiff: 9.0,
            paws: [Paw { at: Vec2::ZERO, from: Vec2::ZERO, air: None, lift: 0.0 }; 4],
            phase: 0.0, gait: 0.0, ears: Default::default(), tail: Default::default(), tag: Default::default(), last_head: Vec3::ZERO, last_head_v: Vec3::ZERO,
            wag_phase: 0.0, time: 0.0, blink: 0.0, next_blink: 2.0, eye: Vec2::ZERO, breath_hz: 0.35, shake: 0.0, shake_head: 0.0, paddle: 0.0, chew: 0.0, pant: 0.0, step_sound: false, solved, motion: 1.0,
        };
        s.replant();
        s
    }

    pub fn dir(&self) -> Vec2 {
        Vec2::new(self.yaw.sin(), self.yaw.cos())
    }
    fn to_world(&self, v: Vec3) -> Vec2 {
        let (s, c) = self.yaw.sin_cos();
        self.pos + Vec2::new(v.x * c + v.z * s, -v.x * s + v.z * c)
    }
    fn to_local(&self, w: Vec2) -> Vec3 {
        let d = w - self.pos;
        let (s, c) = self.yaw.sin_cos();
        Vec3::new(d.x * c - d.y * s, 0.0, d.x * s + d.y * c)
    }
    fn want(&self, i: usize) -> Vec3 {
        let sg = if i % 2 == 0 { 1.0 } else { -1.0 };
        let f = self.target.foot[i];
        rig::home(&self.rig, i) + Vec3::new(f[0] * sg, 0.0, f[2])
    }

    /// Put all four paws straight where they belong (after being carried).
    pub fn replant(&mut self) {
        for i in 0..4 {
            let at = self.to_world(self.want(i));
            self.paws[i] = Paw { at, from: at, air: None, lift: 0.0 };
        }
    }

    pub fn model(&self) -> Mat4 {
        Mat4::from_rotation_translation(Quat::from_rotation_y(self.yaw), Vec3::new(self.pos.x, self.y, self.pos.y))
    }
    /// A bone's joint, in the world.
    pub fn joint(&self, i: usize) -> Vec3 {
        self.model().transform_point3(self.solved.pos[i])
    }
    /// Where things sit in his mouth, and which way they turn.
    pub fn mouth(&self) -> (Vec3, Quat) {
        let q = self.solved.rot[rig::b::HEAD];
        let p = self.solved.pos[rig::b::HEAD] + q * Vec3::new(0.0, -0.070, 0.200);
        (self.model().transform_point3(p), Quat::from_rotation_y(self.yaw) * q)
    }

    /// Turn towards a heading at up to `rate` radians a second.
    pub fn turn(&mut self, to: f32, rate: f32, dt: f32) -> f32 {
        let d = wrap(to - self.yaw);
        self.yaw = wrap(self.yaw + d.clamp(-rate * dt, rate * dt));
        d
    }

    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        self.pos += self.vel * dt;
        // ---- settle into the pose: critically damped, so it eases in and out
        let k = self.stiff;
        let mut moved = 0.0f32;
        let target = *self.target.arr();
        for ((x, v), t) in self.pose.arr_mut().iter_mut().zip(self.rate.iter_mut()).zip(target) {
            let e = (-k * dt).exp();
            let d = *x - t;
            let c = *v + k * d;
            let nx = t + (d + c * dt) * e;
            *v = (*v - k * c * dt) * e;
            moved = moved.max((nx - *x).abs());
            *x = nx;
        }
        self.step_sound = false;
        // ---- gait
        let speed = self.vel.length();
        let back = self.vel.dot(self.dir()) < -0.05;
        let want_gait = if speed < 1.05 { 0.0 } else if speed < 2.5 { 1.0 } else { 2.0 };
        self.gait += (want_gait - self.gait) * (1.0 - (-dt * 9.0).exp());
        let stride = 0.30 + 0.42 * speed.powf(0.72);
        let going = speed > 0.06 && self.pose.free < 0.5 && self.y < 0.02;
        let (off, duty): ([f32; 4], f32) = match want_gait as i32 {
            0 => ([0.25, 0.75, 0.0, 0.5], 0.64),
            1 => ([0.0, 0.5, 0.5, 0.0], 0.50),
            _ => ([0.42, 0.55, 0.0, 0.10], 0.34),
        };
        if going {
            self.phase = (self.phase + speed / stride * dt).fract();
            let cycle = stride / speed;
            for i in 0..4 {
                let u = (self.phase + off[i]).fract();
                let home = self.to_world(self.want(i));
                let air = u >= duty;
                if air {
                    let t = (u - duty) / (1.0 - duty);
                    if self.paws[i].air.is_none() {
                        self.paws[i].from = self.paws[i].at;
                    }
                    // land ahead, so the stance slides evenly under him
                    let land = home + self.vel * cycle * duty * 0.5 * if back { 0.8 } else { 1.0 } + self.vel * cycle * (1.0 - duty) * (1.0 - t);
                    self.paws[i].at = self.paws[i].from.lerp(land, ease(t));
                    self.paws[i].lift = (PI * t).sin() * (0.045 + 0.035 * self.gait);
                    self.paws[i].air = Some(t);
                } else {
                    if self.paws[i].air.take().is_some() {
                        self.step_sound = true;
                    }
                    self.paws[i].lift = 0.0;
                    // never let a planted paw get dragged too far from him
                    let d = self.paws[i].at - home;
                    if d.length() > 0.42 {
                        self.paws[i].at = home + d.normalize() * 0.42;
                    }
                }
            }
        } else {
            // standing: shuffle a paw back under him when it's out of place, a diagonal pair at a time
            for i in 0..4 {
                let home = self.to_world(self.want(i));
                if let Some(t) = self.paws[i].air {
                    let t = t + dt * 5.5;
                    if t >= 1.0 {
                        self.paws[i] = Paw { at: home, from: home, air: None, lift: 0.0 };
                    } else {
                        self.paws[i].at = self.paws[i].from.lerp(home, ease(t));
                        self.paws[i].lift = (PI * t).sin() * 0.045;
                        self.paws[i].air = Some(t);
                    }
                    moved = 1.0;
                } else if self.paws[i].at.distance(home) > 0.035 && self.paws[[1, 0, 3, 2][i]].air.is_none() {
                    self.paws[i].from = self.paws[i].at;
                    self.paws[i].air = Some(0.0);
                    moved = 1.0;
                }
            }
        }
        if self.pose.free > 0.9 || self.y > 0.05 {
            self.replant();
        }
        // ---- build the frame
        let mut p = self.pose;
        let mut e = Extra { time: self.time, ..Default::default() };
        let bob = (self.phase * TAU * 2.0).sin();
        let run = (self.gait - 1.0).clamp(0.0, 1.0);
        if going {
            let g = speed.min(1.6) / 1.6;
            p.hip += bob * 0.010 * g - 0.012 * g;
            p.chest += -bob * 0.010 * g - 0.012 * g;
            let gallop = (self.phase * TAU).sin() * run;
            p.hip += gallop * 0.055;
            p.chest -= gallop * 0.055 - 0.015 * run;
            p.arch += (self.phase * TAU).cos() * 0.35 * run;
            p.head_p += bob * 0.035 * g - gallop * 0.05;
            p.neck += 0.16 * run;
            p.tail -= 0.15 * g;
        }
        e.breath = (self.time * TAU * self.breath_hz).sin() + self.pant * (self.time * TAU * 4.2).sin() * 0.8;
        if self.pant > 0.05 {
            p.jaw = p.jaw.max(self.pant * (0.42 + 0.10 * (self.time * TAU * 4.2).sin()));
            p.tongue = p.tongue.max(self.pant * 0.9);
        }
        if self.chew > 0.0 {
            p.jaw += self.chew * (0.22 + 0.22 * (self.time * 19.0).sin());
            p.head_p += self.chew * 0.05 * (self.time * 9.5).sin();
        }
        if self.shake > 0.0 {
            let s = (self.time * 46.0).sin() * self.shake;
            p.roll += s * 0.26;
            p.head_r += (self.time * 46.0 + 0.9).sin() * self.shake * 0.55;
            p.bend += (self.time * 46.0 - 0.8).sin() * self.shake * 0.10;
            p.lid = 0.8;
        }
        if self.shake_head > 0.0 {
            p.head_y += (self.time * 30.0).sin() * 0.65 * self.shake_head;
            p.head_r += (self.time * 30.0 + 0.7).sin() * 0.3 * self.shake_head;
        }
        if self.paddle > 0.0 {
            for i in 0..4 {
                let a = self.time * 9.0 + [0.0, PI, PI * 0.9, -0.1][i];
                p.foot[i][2] += a.sin() * 0.085 * self.paddle;
                p.foot[i][1] += a.cos() * 0.045 * self.paddle;
            }
        }
        // blinking
        self.next_blink -= dt;
        if self.next_blink < 0.0 {
            self.next_blink = 2.2 + ((self.time * 12.9898).sin() * 43758.547).fract().abs() * 4.5;
            self.blink = 1.0;
        }
        self.blink = (self.blink - dt * 6.0).max(0.0);
        if self.blink > 0.0 {
            p.lid = p.lid.max((self.blink * PI).sin());
        }
        for i in 0..4 {
            let l = self.to_local(self.paws[i].at);
            // his own space is lifted with him; the floor stays where it is
            e.feet[i] = Vec3::new(l.x, self.paws[i].lift - self.y.min(0.0), l.z);
            if let Some(t) = self.paws[i].air {
                e.toe[i] = (PI * t).sin() * (0.55 + 0.25 * self.gait);
            }
        }
        if self.y > 0.03 {
            // tucked up in mid-jump
            let t = (self.y / 0.35).min(1.0);
            let rising = (self.vy * 0.25).clamp(-1.0, 1.0);
            p.free = p.free.max(t);
            for i in 0..4 {
                p.foot[i][1] += 0.10 * t;
                p.foot[i][2] += if i < 2 { 0.16 } else { -0.18 } * t;
            }
            p.chest += rising * 0.09 * t;
            p.hip -= rising * 0.09 * t;
        }
        self.wag_phase += dt * TAU * self.pose.wag_hz;
        e.wag_phase = self.wag_phase;
        e.ear = [self.ears[0].p, self.ears[1].p];
        e.tail = self.tail.p;
        e.tag = self.tag.p;
        e.eye = self.eye;
        self.solved = rig::solve(&self.rig, &p, &e);
        // ---- loose bits are flung about by the head's acceleration
        let head = self.joint(rig::b::HEAD);
        let v = if dt > 0.0 { (head - self.last_head) / dt } else { Vec3::ZERO };
        let v = v.clamp_length_max(14.0);
        let a = ((v - self.last_head_v) / dt.max(1e-3)).clamp_length_max(90.0);
        self.last_head = head;
        self.last_head_v = v;
        let (s, c) = self.yaw.sin_cos();
        let local = Vec3::new(a.x * c - a.z * s, a.y, a.x * s + a.z * c);
        let spin = if self.shake > 0.0 || self.shake_head > 0.0 { (self.time * 38.0).sin() * 90.0 * self.shake.max(self.shake_head) } else { 0.0 };
        for i in 0..2 {
            let sg = if i == 0 { 1.0 } else { -1.0 };
            self.ears[i].step(Vec2::new(-local.x * 0.9 + sg * (-local.y * 0.75).max(-20.0) + spin, local.z * 0.9), 130.0, 11.0, dt);
        }
        self.tail.step(Vec2::new(-local.x * 0.5 + spin * 0.3, local.z * 0.3), 120.0, 12.0, dt);
        self.tag.step(Vec2::new(-local.x * 1.4 + spin * 0.5, local.z * 1.1), 160.0, 7.0, dt);
        // ---- is anything worth redrawing?
        let loose = self.ears[0].v.length() + self.tag.v.length() * 0.5 + self.tail.v.length();
        self.motion = if going || self.y > 0.0 || self.shake > 0.0 || self.shake_head > 0.0 || self.paddle > 0.0 || self.chew > 0.0 || moved > 0.004 {
            1.0
        } else if self.pose.wag > 0.08 || self.pant > 0.1 || self.blink > 0.0 || loose > 0.4 || moved > 0.0006 {
            0.5
        } else {
            0.0
        };
    }
}
