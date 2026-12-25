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
    land: Vec2,
    duration: f32,
    height: f32,
    stance: f32,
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
    pub rate: [f32; POSE_LEN],
    pub target: Pose,
    /// how quickly he settles into the target pose
    pub stiff: f32,
    paws: [Paw; 4],
    phase: f32,
    turn_speed: f32,
    steering: f32,
    stride_weight: f32,
    breath_phase: f32,
    accents: [f32; 5],
    landing: Spring2,
    pub leap_phase: Option<f32>,
    hind_load: f32,
    last_turn: f32,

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
pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t*t*t*(10.0 + t*(6.0*t - 15.0))
}
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Body {
    pub fn new(pos: Vec2) -> Body {
        let rig = Rig::load();
        let feet = std::array::from_fn(|i| rig::home(&rig,i));
        let solved = rig::solve(&rig, &rig::STAND, &Extra { feet, ..Default::default() });
        let mut s = Body {
            leap_phase: None, hind_load: 0.0, last_turn: 0.0,
            rig, pos, y: 0.0, vy: 0.0, yaw: 0.5, vel: Vec2::ZERO, pose: rig::STAND, rate: [0.0; POSE_LEN], target: rig::STAND, stiff: 9.0,
            paws: [Paw { at: Vec2::ZERO, from: Vec2::ZERO, air: None, lift: 0.0, land: Vec2::ZERO, duration: 0.2, height: 0.0, stance: 0.0 }; 4],
            phase: 0.0, turn_speed: 0.0, steering: 0.0, stride_weight: 0.0, breath_phase: 0.0, accents: [0.0; 5], landing: Default::default(), gait: 0.0, ears: Default::default(), tail: Default::default(), tag: Default::default(), last_head: Vec3::ZERO, last_head_v: Vec3::ZERO,
            wag_phase: 0.0, time: 0.0, blink: 0.0, next_blink: 2.0, eye: Vec2::ZERO, breath_hz: 0.35, shake: 0.0, shake_head: 0.0, paddle: 0.0, chew: 0.0, pant: 0.0, step_sound: false, solved, motion: 1.0,
        };
        s.replant();
        s.last_head = s.joint(rig::b::HEAD);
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

    /// Initialize floor anchors when spawning or staging a shot.
    pub fn replant(&mut self) {
        for i in 0..4 {
            let at = self.to_world(self.want(i));
            self.paws[i] = Paw { at, from: at, air: None, lift: 0.0, land: Vec2::ZERO, duration: 0.2, height: 0.0, stance: 0.0 };
        }
    }

    #[cfg(test)]
    pub(crate) fn planted(&self, i: usize) -> bool {
        self.paws[i].air.is_none() && self.y == 0.0 && self.pose.free < 0.001 && self.pose.foot[i][1].abs() < 0.001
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
    pub fn turn(&mut self, to: f32, rate: f32, _dt: f32) -> f32 {
        let d = wrap(to - self.yaw);
        self.steering = (d * 10.0).clamp(-rate, rate);
        d
    }

    pub fn spin(&mut self, speed: f32) {
        self.steering = speed;
    }

    pub fn land(&mut self, speed: f32) {
        // The front takes the weight first. The hips follow through.
        self.landing.v.x -= 0.63 * speed.min(4.0);
        self.hind_load = speed.min(4.0);
    }

    pub fn step(&mut self, dt: f32) {
        let speed_change = (self.steering - self.turn_speed) * (1.0 - (-dt * 23.0).exp());
        self.turn_speed += speed_change.clamp(-55.0*dt,55.0*dt);
        self.yaw = wrap(self.yaw + self.turn_speed * dt);
        self.steering = 0.0;
        self.landing.step(Vec2::new(0.0, -6.5*self.hind_load), 155.0, 19.0, dt);
        self.hind_load *= (-dt*12.0).exp();
        let leap = self.leap_phase.take();
        for (amp, target) in self.accents.iter_mut().zip([self.pant,self.chew,self.shake,self.shake_head,self.paddle]) {
            *amp += (target - *amp) * (1.0 - (-dt * 18.0).exp());
        }
        let [pant,chew,shake,shake_head,paddle] = self.accents;
        self.time += dt;
        self.pos += self.vel * dt;
        // ---- settle into the pose: critically damped, so it eases in and out
        let k = self.stiff;
        let mut moved = 0.0f32;
        // Use the nearest periodic representation, even on an interrupted roll.
        let mut target_pose = self.target;
        target_pose.roll = self.pose.roll + wrap(target_pose.roll - self.pose.roll);
        // Lower the elbows before folding the haunches or rolling onto a side.
        // Keep the pelvis down until the shoulders push up on rising.
        if self.y < 0.01 && (target_pose.free < 0.05 || target_pose.chest < -0.28) {
            let settle = 1.0-ease((self.vel.length()-0.13)/1.18);
            if target_pose.hip < -0.23 {
                target_pose = rig::STAND.mix(&target_pose,settle);
                if target_pose.chest < -0.22 {
                    let fold = ease((-self.pose.chest-0.035)/0.21);
                    target_pose.hip *= 0.29+0.71*fold;
                    target_pose.roll = self.pose.roll + (target_pose.roll-self.pose.roll)*fold;
                    target_pose.free *= fold;
                } else {
                    target_pose.hip *= 0.58+0.42*ease(self.pose.hock/0.63);
                }
            } else if self.pose.chest < -0.15 && self.pose.hip < -0.2 {
                target_pose.hip = target_pose.hip.min(-0.24*ease((-self.pose.chest-0.15)/0.17));
            }
        }
        let target = *target_pose.arr();
        for ((x, v), t) in self.pose.arr_mut().iter_mut().zip(self.rate.iter_mut()).zip(target) {
            let e = (-k * dt).exp();
            let d = *x - t;
            let c = *v + k * d;
            let nx = t + (d + c * dt) * e;
            *v = (*v - k * c * dt) * e;
            moved = moved.max((nx - *x).abs());
            *x = nx;
        }
        self.pose.roll = wrap(self.pose.roll);
        self.step_sound = false;
        // ---- gait
        let speed = self.vel.length();
        let drive = speed.max(self.turn_speed.abs() * 0.23);
        let going = drive > 0.055 && self.pose.free < 0.4 && self.y < 0.01;
        let gait = ease((speed-0.8)/0.57) + ease((speed-2.04)/0.95);
        let follow = 1.0 - (-dt * 10.0).exp();
        self.gait += (gait - self.gait) * follow;
        self.stride_weight += (if going { (drive/1.3).min(1.0) } else { 0.0 } - self.stride_weight) * follow;
        let trot = self.gait.min(1.0);
        let run = (self.gait-1.0).max(0.0);
        // Touchdowns in cycles from left hind. Lateral walk, diagonal trot,
        // then a gallop: hind, hind, fore, fore, evenly spread. Closer pairs look like a bunny hop.
        let duty = 0.64 - 0.16*trot - 0.23*run;
        let contacts = [0.24+0.26*trot-0.03*run, 0.74+0.26*trot-0.27*run, 0.0, 0.50-0.25*run];
        let frequency = (0.95 + drive*0.84).min(3.18);
        if going { self.phase = (self.phase + frequency * dt).fract(); }
        let airborne = ease(self.y / 0.25).max(self.pose.free);
        for (i, contact) in contacts.into_iter().enumerate() {
            let want = self.want(i);
            let home = self.to_world(want);
            let phase = (self.phase - contact).rem_euclid(1.0);
            let swing = going && phase >= duty;
            // a leg that missed its cue still goes, if there's time, and lands on the beat
            let cue = swing && phase < duty + 0.45*(1.0-duty);
            let other = self.paws[i ^ 1].air.is_some();
            let paw = &mut self.paws[i];
            let error = home.distance(paw.at);
            let missed = error > 0.225 && paw.stance > 0.07;
            let shuffle = !going && error > 0.026 && !other && airborne < 0.05;
            if paw.air.is_none() && (shuffle || going && (missed || cue && paw.stance > 0.045)) {
                paw.from = paw.at;
                paw.duration = if going { ((1.0-phase)/frequency).clamp(0.13,0.275) } else { 0.18 + error.min(0.2)*0.32 };
                paw.height = if going { 0.042+0.032*trot+0.052*run } else { (error*0.35).clamp(0.018,0.052) };
                paw.air = Some(0.0);
                paw.land = home;
            }
            if let Some(t) = paw.air {
                let u = (t + dt/paw.duration).min(1.0);
                let ahead = if going { (paw.duration*(1.0-u)+0.46*duty/frequency).min(0.34) } else { 0.0 };
                let (sn,cs) = (self.yaw + self.turn_speed*ahead).sin_cos();
                let future = self.pos + Vec2::new(want.x*cs+want.z*sn, -want.x*sn+want.z*cs)
                    + self.vel * ahead;
                // Freeze the landing site before impact. Never restart a swing
                // when the gait changes or the next action interrupts this one.
                let weight = 1.0 - ease((u-0.36)/0.52);
                paw.land = paw.land.lerp(future, if t==0.0 {1.0} else {weight*(1.0-(-dt*27.0).exp())});
                // A short smooth acceleration ramp at either end leaves more
                // time to pass under the body at high speed.
                let ramp = 0.31 - 0.115*run;
                let x = u.min(1.0-u);
                let a = (x/ramp).min(1.0);
                let travel = (ramp*a.powi(3)*(1.0-0.5*a)+(x-ramp).max(0.0))/(1.0-ramp);
                paw.at = paw.from.lerp(paw.land, if u<0.5 {travel} else {1.0-travel});
                paw.lift = 16.0 * (u*(1.0-u)).powi(2) * paw.height;
                paw.air = (u<1.0).then_some(u);
                paw.stance = 0.0;
                self.step_sound |= u>=1.0 && airborne<0.05;
                moved = 1.0;
            } else {
                paw.stance += dt;
            }
            // While completely unloaded the anchors can follow the torso.
            // On descent keep the feet under their sockets until ground contact.
            if airborne > 0.0 {
                paw.at = paw.at.lerp(home, airborne);
                paw.from = paw.from.lerp(home, airborne);
                paw.land = paw.land.lerp(home, airborne);
                paw.lift *= 1.0-airborne;
            }
        }
        let mut p = self.pose;
        let mut e = Extra { time: self.time, ..Default::default() };
        let a = self.phase * TAU;
        let g = self.stride_weight;
        let support = (2.0*a - 1.25).sin() * g * (1.0-run);
        // Hips ride up while the forelegs carry him, chest while the hind legs do.
        let bound = (a - 2.4).sin() * run * g;
        p.hip += self.landing.p.y + 0.030*bound - g*0.022 - support*0.014;
        p.chest += self.landing.p.x - 0.028*bound - g*0.027 - (2.0*a-1.65+2.6*(1.0-trot)).sin()*g*(1.0-run)*0.015;
        p.arch += (a-0.2).cos()*0.19*run*g;
        p.bend += 0.09*g*a.sin()*(1.0-run) + 0.031*self.turn_speed;
        p.roll += 0.046*g*(a+0.55).sin() - self.turn_speed*speed.min(2.0)*0.009;
        p.head_p += 0.032*support - bound*0.045;
        p.neck += 0.13*run*g;
        p.tail -= 0.15*g;
        let idle = (1.0-g)*(1.0-p.free)*(1.0-p.lid);
        p.fwd += 0.007*idle*(self.time*1.37).sin();
        p.head_r += idle*(0.022*(self.time*1.9).sin()+0.012*(self.time*3.13).sin());
        p.ear += 0.035*idle*(self.time*2.2).sin();
        let rest = (1.0-g)*ease(-p.hip/0.30);
        let shift = rest*(self.time*0.87).sin();
        p.roll += 0.024*shift;
        p.bend += 0.033*shift;
        let glance_time = self.time.rem_euclid(5.7);
        let glance = |t:f32| ease(t/0.12)-ease((t-0.73)/0.31);
        let side = if self.time.rem_euclid(11.4)<5.7 {1.0} else {-1.0};
        let alert = side*rest*(1.0-p.lid);
        let look = glance(glance_time-1.6);
        let turn = glance(glance_time-1.77);
        p.head_y += alert*0.105*turn;
        self.breath_phase = (self.breath_phase + dt*TAU*self.breath_hz).rem_euclid(TAU);
        e.breath = self.breath_phase.sin() + pant * (self.time*TAU*4.2).sin()*0.8;
        if pant > 0.0 {
            p.jaw = p.jaw.max(pant * (0.42 + 0.10 * (self.time * TAU * 4.2).sin()));
            p.tongue = p.tongue.max(pant * 0.9);
        }
        if chew > 0.0 {
            p.jaw += chew * (0.22 + 0.22 * (self.time * 19.0).sin());
            p.head_p += chew * 0.05 * (self.time * 9.5).sin();
        }
        if shake > 0.0 {
            let s = (self.time * 32.0).sin() * shake;
            p.roll += s * 0.26;
            p.head_r += (self.time * 32.0 + 0.9).sin() * shake * 0.44;
            p.bend += (self.time * 32.0 - 0.8).sin() * shake * 0.10;
            p.lid = p.lid.max(shake*0.85);
        }
        if shake_head > 0.0 {
            p.head_y += (self.time * 22.0).sin() * 0.48 * shake_head;
            p.head_r += (self.time * 22.0 + 0.7).sin() * 0.3 * shake_head;
        }
        if paddle > 0.001 {
            for i in 0..4 {
                let a = self.time * 9.0 + [0.0, PI, PI * 0.9, -0.1][i];
                p.foot[i][2] += a.sin() * 0.085 * paddle;
                p.foot[i][1] += a.cos() * 0.045 * paddle;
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
                e.toe[i] = (PI*t).sin().powi(2) * (0.38 + 0.17*self.gait) * (1.0-airborne);
            }
        }
        if let Some(u) = leap {
            // Gather under the chest, then reach out while the hocks trail.
            let front = ease(u/0.30)*(1.0-ease((u-0.53)/0.39));
            let rear = ease((u-0.09)/0.38);
            let arc = 4.0*u*(1.0-u);
            p.free = ease(u/0.31)*(1.0-ease((u-0.69)/0.31));
            p.chest += 0.055*arc*(1.0-2.0*u);
            p.hip -= 0.075*arc*(1.0-2.0*u);
            for i in 0..4 {
                if i<2 {
                    p.foot[i][1] += 0.155*front;
                    p.foot[i][2] += -0.078*front + 0.16*ease((u-0.47)/0.34);
                    e.toe[i] += 0.68*front;
                } else {
                    p.foot[i][1] += rear*(0.115-0.062*ease((u-0.76)/0.24));
                    p.foot[i][2] += -0.16 + 0.24*ease((u-0.36)/0.57);
                }
            }
        } else if self.y > 0.0 {
            let up = ease(self.y / 0.34);
            let rising = (self.vy * 0.36).tanh();
            let jump = up*(1.0-p.free);
            p.free = p.free.max(ease(self.y/0.22));
            for i in 0..4 {
                let front = i < 2;
                let lead = if i%2 == 0 {0.018} else {-0.018};
                p.foot[i][1] += jump * if front {0.08 + 0.07*rising} else {0.07 - 0.035*rising};
                p.foot[i][2] += jump * (lead + if front {0.105 - 0.08*rising} else {-0.115 - 0.065*rising});
            }
            p.chest += 0.058*rising*jump;
            p.hip -= 0.061*rising*jump;
        }
        if leap.is_none() {
            for i in 2..4 { p.foot[i][1] += 0.016*self.hind_load; }
        }
        self.wag_phase += dt * TAU * self.pose.wag_hz;
        e.wag_phase = self.wag_phase;
        e.ear = [self.ears[0].p, self.ears[1].p];
        e.tail = self.tail.p;
        e.tag = self.tag.p;
        let flick = ease((glance_time-3.1)/0.075)-ease((glance_time-3.175)/0.17);
        e.ear[usize::from(side<0.0)].x += side*0.24*rest*flick;
        e.eye = self.eye + Vec2::X*alert*(0.23*look-0.14*turn);
        self.solved = rig::solve(&self.rig, &p, &e);
        // ---- loose bits are flung about by the head's acceleration
        let head = self.joint(rig::b::HEAD);
        if self.time <= dt { self.last_head = head; }
        let v = if dt > 0.0 { (head - self.last_head) / dt } else { Vec3::ZERO };
        let v = v.clamp_length_max(14.0);
        let a = ((v - self.last_head_v) / dt.max(1e-3)).clamp_length_max(90.0);
        self.last_head = head;
        self.last_head_v = v;
        let (s, c) = self.yaw.sin_cos();
        let local = Vec3::new(a.x * c - a.z * s, a.y, a.x * s + a.z * c);
        let spin = if shake > 0.0 || shake_head > 0.0 { (self.time * 38.0).sin() * 90.0 * shake.max(shake_head) } else { 0.0 };
        let head_turn = self.turn_speed + wrap(p.head_y-self.last_turn)/dt.max(0.001);
        self.last_turn = p.head_y;
        for i in 0..2 {
            let sg = if i == 0 { 1.0 } else { -1.0 };
            self.ears[i].step(Vec2::new(-local.x * 0.9 + sg * (-local.y * 0.75).max(-20.0) + spin, local.z * 0.9 + sg*3.4*head_turn.clamp(-9.0,9.0)), 132.0, 13.0, dt);
        }
        self.tail.step(Vec2::new(-local.x * 0.35 + spin * 0.3 + 5.2*self.turn_speed, local.z * 0.46), 96.0, 11.5, dt);
        self.tag.step(Vec2::new(-local.x * 1.4 + spin * 0.5, local.z * 1.1), 160.0, 7.0, dt);
        // ---- is anything worth redrawing?
        let loose = self.ears[0].v.length() + self.tag.v.length() * 0.5 + self.tail.v.length();
        self.motion = if going || self.y > 0.0 || self.shake > 0.0 || self.shake_head > 0.0 || self.paddle > 0.0 || self.chew > 0.0 || moved > 0.004 {
            1.0
        } else if self.pose.wag > 0.08 || self.pant > 0.1 || self.blink > 0.0 || loose > 0.4 || moved > 0.0006 || rest*(look+turn+flick)>0.01 {
            0.5
        } else {
            0.0
        };
    }
}
