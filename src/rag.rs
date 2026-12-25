//! What he's caught goes limp: every joint is a little weight, the bones between them keep their
//! length, and everything else is gravity, his teeth and the floor.
use crate::wild::{Bones, Gait, Kind, J};
use glam::{Mat3, Quat, Vec3};
use std::f32::consts::PI;

const STEP: f32 = 1.0 / 240.0;

/// Two joints, and how near and how far apart they may get, against how they were made.
type Tie = (usize, usize, f32, f32);

pub struct Rag {
    p: [Vec3; J],
    old: [Vec3; J],
    ties: Vec<Tie>,
    heavy: [f32; J],
    round: [f32; J],
    acc: f32,
    t: f32,
    /// how long it's been held, or lying still
    grip_t: f32,
    still: f32,
    /// which way round it hangs in his teeth
    side: f32,
    hold: Option<Hold>,
    pub asleep: bool,
    /// just hit the floor
    pub thud: bool,
    aloft: bool,
}
#[derive(Clone, Copy)]
pub struct Hold {
    pub at: Vec3,
    pub turn: Quat,
    pub by_hand: bool,
}

fn rx(a: f32) -> Quat {
    Quat::from_rotation_x(a)
}
fn ties(g: Gait) -> Vec<Tie> {
    const FREE: f32 = 9.0;
    let mut t: Vec<Tie> = vec![];
    let stiff = |all: &[usize], t: &mut Vec<Tie>| {
        for (n, &a) in all.iter().enumerate() {
            for &b in &all[n + 1..] {
                t.push((a, b, 1.0, 1.0));
            }
        }
    };
    let leg = |j: usize, t: &mut Vec<Tie>| t.extend([(j, j + 1, 1.0, 1.0), (j + 1, j + 2, 1.0, 1.0), (j, j + 2, 0.60, FREE)]);
    match g {
        Gait::Slither => {
            for i in 0..17 {
                t.push((i, i + 1, 1.0, 1.0));
            }
            for i in 0..16 {
                t.push((i, i + 2, 0.72, FREE));
            }
        }
        Gait::Bird => {
            stiff(&[0, 1, 4, 5, 7, 9, 12], &mut t);
            t.extend([(1, 2, 1.0, 1.0), (2, 3, 1.0, 1.0), (1, 3, 0.55, FREE), (0, 2, 0.6, FREE), (0, 3, 0.6, FREE)]);
            t.extend([(5, 6, 1.0, 1.0), (7, 8, 1.0, 1.0), (6, 0, 0.8, 1.5), (8, 0, 0.8, 1.5), (6, 8, 0.8, FREE)]);
            for j in [9, 12] {
                leg(j, &mut t);
                t.push((0, j + 2, 0.7, FREE));
            }
            t.push((11, 14, 0.4, FREE));
        }
        _ => {
            // hips, chest and head are solid; the waist, the neck and everything on the ends aren't
            stiff(&[0, 1, 17, 20, 8], &mut t);
            stiff(&[1, 2, 11, 14, 3], &mut t);
            stiff(&[4, 5, 6, 7], &mut t);
            t.extend([(0, 2, 0.80, 1.02), (17, 11, 0.74, 1.12), (20, 14, 0.74, 1.12), (17, 14, 0.76, 1.12), (20, 11, 0.76, 1.12)]);
            t.extend([(3, 4, 1.0, 1.0), (2, 4, 0.72, 1.2), (1, 4, 0.62, FREE), (3, 5, 0.75, 1.25), (3, 6, 0.6, 1.4), (3, 7, 0.6, 1.4)]);
            t.extend([(8, 9, 1.0, 1.0), (9, 10, 1.0, 1.0), (0, 9, 0.7, FREE), (8, 10, 0.7, FREE)]);
            for j in [11, 14, 17, 20] {
                leg(j, &mut t);
                t.extend([(1, j + 2, 0.62, FREE), (1, j + 1, 0.62, FREE)]);
            }
            t.extend([(13, 16, 0.5, FREE), (19, 22, 0.5, FREE), (12, 15, 0.6, FREE), (18, 21, 0.6, FREE)]);
        }
    }
    t
}

impl Rag {
    pub fn new(k: &Kind, rest: &[Vec3], b: &Bones, vel: Vec3) -> Rag {
        let p: [Vec3; J] = std::array::from_fn(|i| b[i].0);
        let (mut heavy, mut round) = ([1.0; J], [0.02; J]);
        for i in 0..rest.len().min(J) {
            let trunk = match k.gait {
                Gait::Slither => false,
                Gait::Bird => i == 0,
                _ => i < 3,
            };
            if trunk {
                heavy[i] = 0.4;
            }
            round[i] = if trunk { k.thick * 0.95 } else if k.gait == Gait::Slither { 0.034 } else if k.gait != Gait::Bird && (3..5).contains(&i) { k.thick * 0.6 } else { rest[i].y.clamp(0.012, 0.035) };
        }
        Rag { p, old: p.map(|q| q - vel * STEP), ties: ties(k.gait), heavy, round, acc: 0.0, t: 0.0, grip_t: 0.0, still: 0.0, side: 0.0, hold: None, asleep: false, thud: false, aloft: true }
    }
    /// Teeth or fingers close on it.
    pub fn grab(&mut self) {
        (self.grip_t, self.side, self.hold, self.still, self.asleep, self.aloft) = (0.0, 0.0, None, 0.0, false, true);
    }
    pub fn let_go(&mut self) {
        // it doesn't go flying out of a shake
        for i in 0..J {
            let v = (self.p[i] - self.old[i]).clamp_length_max(2.2 * STEP);
            self.old[i] = self.p[i] - v;
        }
        (self.hold, self.t, self.still, self.asleep, self.aloft) = (None, 0.0, 0.0, false, true);
    }

    /// `z` is how big it is just now.
    pub fn step(&mut self, k: &Kind, rest: &[Vec3], z: f32, to: Option<Hold>, dt: f32) {
        self.thud = false;
        if self.asleep && to.is_none() {
            return;
        }
        let n = rest.len().min(if k.gait == Gait::Slither { 18 } else { J });
        self.acc = (self.acc + dt).min(0.1);
        let steps = (self.acc / STEP) as usize;
        let was = self.hold.or(to);
        for s in 0..steps {
            self.acc -= STEP;
            self.t += STEP;
            let h = to.map(|h| {
                let (w, u) = (was.unwrap(), (s + 1) as f32 / steps as f32);
                Hold { at: w.at.lerp(h.at, u), turn: w.turn.slerp(h.turn, u), ..h }
            });
            self.once(k, rest, z, h, n);
        }
        if steps > 0 {
            self.hold = to;
        }
    }

    fn once(&mut self, k: &Kind, rest: &[Vec3], z: f32, hold: Option<Hold>, n: usize) {
        let mut fast = 0.0f32;
        for i in 0..n {
            let v = ((self.p[i] - self.old[i]) * 0.9945).clamp_length_max(0.05);
            fast = fast.max(v.length());
            self.old[i] = self.p[i];
            self.p[i] += v - Vec3::Y * crate::world::G * STEP * STEP;
        }
        // where it's held: across his teeth by the back, or by the scruff in your hand
        let mut pins = [(0usize, Vec3::ZERO); 2];
        let mut np = 0;
        if let Some(h) = hold {
            self.grip_t += STEP;
            let (a, b) = match k.gait { Gait::Slither => (5, 6), Gait::Bird => (1, 1), _ => (1, 2) };
            if h.by_hand || a == b {
                pins[0] = (match k.gait { Gait::Slither => 3, Gait::Bird => 1, _ => 3 }, h.at);
                np = 1;
            } else {
                let across = h.turn * Vec3::X;
                if self.side == 0.0 {
                    self.side = if (self.p[b] - self.p[a]).dot(across) < 0.0 { -1.0 } else { 1.0 };
                }
                let half = across * self.side * rest[a].distance(rest[b]) * z * 0.5;
                let at = h.at - Vec3::Y * k.thick * z * 0.3;
                pins = [(a, at - half), (b, at + half)];
                np = 2;
            }
        }
        // closes on it over a moment instead of snapping to it
        let grip = (self.grip_t / 0.12).min(1.0).powi(2);
        let firm = |i: usize| pins[..np].iter().any(|p| p.0 == i);
        for _ in 0..7 {
            for &(i, at) in &pins[..np] {
                self.p[i] = self.p[i].lerp(at, grip);
            }
            for &(a, b, lo, hi) in &self.ties {
                let d = self.p[b] - self.p[a];
                let (l, r) = (d.length().max(1e-6), rest[a].distance(rest[b]) * z);
                let want = l.clamp(r * lo, r * hi);
                if want == l {
                    continue;
                }
                let (wa, wb) = (if firm(a) { 1.0 - grip } else { self.heavy[a] }, if firm(b) { 1.0 - grip } else { self.heavy[b] });
                if wa + wb < 1e-4 {
                    continue;
                }
                let c = d * ((l - want) / l / (wa + wb));
                self.p[a] += c * wa;
                self.p[b] -= c * wb;
            }
            for i in 0..n {
                let r = (self.round[i] * z).max(0.012);
                if self.p[i].y < r {
                    self.p[i].y = r;
                }
            }
            // it hangs in front of him, not through him
            if let Some(h) = hold.filter(|h| !h.by_hand) {
                let f = h.turn * Vec3::Z;
                let f = Vec3::new(f.x, 0.0, f.z).normalize_or(Vec3::Z);
                for i in 0..n {
                    let s = (self.p[i] - h.at).dot(f) + 0.03;
                    if s < 0.0 && !firm(i) {
                        self.p[i] -= f * s * grip;
                    }
                    // nor through his muzzle
                    if !firm(i) {
                        let (a, b) = (h.at + h.turn * Vec3::new(0.0, 0.07, -0.20), h.at + h.turn * Vec3::new(0.0, 0.085, 0.02));
                        let u = ((self.p[i] - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
                        let d = self.p[i] - a.lerp(b, u);
                        let l = d.length().max(1e-5);
                        if l < 0.095 {
                            // down and out, never up over his face
                            let out = (d / l + Vec3::NEG_Y * 0.9).normalize_or(Vec3::NEG_Y);
                            self.p[i] += out * (0.095 - l) * 0.6 * grip;
                        }
                    }
                }
            }
        }
        let mut low = false;
        for i in 0..n {
            if self.p[i].y <= (self.round[i] * z).max(0.012) + 1e-4 {
                // the floor's grippy, and it doesn't bounce
                let v = self.p[i] - self.old[i];
                low |= self.heavy[i] < 1.0 || k.gait == Gait::Slither;
                self.old[i] = self.p[i] - Vec3::new(v.x * 0.86, v.y.min(0.0) * 0.2, v.z * 0.86);
            }
        }
        // muscles that have given up still drag a bit: each joint is slowed towards its neighbour
        for &(a, b, lo, hi) in &self.ties {
            if lo == hi && !firm(a) && !firm(b) {
                let dv = ((self.p[b] - self.old[b]) - (self.p[a] - self.old[a])) * 0.012;
                self.old[a] -= dv;
                self.old[b] += dv;
            }
        }
        if hold.is_none() {
            if low && self.aloft {
                self.aloft = false;
                self.thud = true;
            }
            self.still = if fast < 0.07 * STEP + crate::world::G * STEP * STEP * 1.5 { self.still + STEP } else { 0.0 };
            self.asleep = self.still > 0.4 || self.t > 6.0;
        }
    }

    /// Which way each bone faces, from where its ends have got to.
    pub fn bones(&self, k: &Kind, r: &[Vec3], out: &mut Bones) {
        let p = &self.p;
        let frame = |f0: Vec3, x0: Vec3, f: Vec3, x: Vec3| {
            let b = |f: Vec3, x: Vec3| {
                let z = f.normalize_or(Vec3::Z);
                let x = (x - z * x.dot(z)).normalize_or(z.any_orthonormal_vector());
                Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))
            };
            b(f, x) * b(f0, x0).inverse()
        };
        // carried along by its parent, then bent to point where it should
        let along = |from: Quat, a: usize, b: usize| (Quat::from_rotation_arc((from * (r[b] - r[a])).normalize_or(Vec3::Y), (p[b] - p[a]).normalize_or(Vec3::Y)) * from).normalize();
        let two = |a: usize, b: usize, c: usize, d: usize| frame(r[b] - r[a], r[c] - r[d], p[b] - p[a], p[c] - p[d]);
        for i in 0..r.len().min(J) {
            out[i].0 = p[i];
        }
        let leg = |j: usize, from: Quat, out: &mut Bones| {
            let q = along(from, j, j + 1);
            let s = along(q, j + 1, j + 2);
            (out[j].1, out[j + 1].1, out[j + 2].1) = (q, s, s * rx(0.75));
        };
        match k.gait {
            Gait::Slither => {
                let over = if self.hold.is_none() { Quat::from_rotation_z(PI * (self.t / 0.4).min(1.0)) } else { Quat::IDENTITY };
                for i in 0..18usize {
                    let d = (p[i.saturating_sub(1)] - p[(i + 1).min(17)]).normalize_or(Vec3::Z);
                    out[i].1 = Quat::from_rotation_y(d.x.atan2(d.z)) * rx(-d.y.clamp(-1.0, 1.0).asin()) * over;
                }
                let q = out[0].1;
                out[18] = (p[0] + q * (r[18] - r[0]) * k.size, q);
                out[19] = (out[18].0 + q * (r[19] - r[18]) * k.size, q);
            }
            Gait::Bird => {
                let b = two(4, 1, 5, 7);
                let n = along(b, 1, 2);
                let m = along(n, 2, 3);
                (out[0].1, out[1].1, out[2].1, out[3].1, out[4].1) = (b, n, m, m * rx(0.5), b);
                for j in [5, 7] {
                    let q = along(b, j, j + 1);
                    (out[j].1, out[j + 1].1) = (q, q);
                }
                leg(9, b, out);
                leg(12, b, out);
            }
            _ => {
                let (hips, chest, head) = (two(0, 1, 17, 20), two(1, 2, 11, 14), two(4, 5, 6, 7));
                let mix = |a: Vec3, b: Vec3| a.normalize_or(Vec3::X) + b.normalize_or(Vec3::X);
                let mid = frame(r[2] - r[0], mix(r[11] - r[14], r[17] - r[20]), p[2] - p[0], mix(p[11] - p[14], p[17] - p[20]));
                let neck = frame(r[4] - r[3], Vec3::X, p[4] - p[3], mix(p[11] - p[14], p[6] - p[7]));
                (out[0].1, out[1].1, out[2].1, out[3].1, out[4].1, out[5].1) = (hips, mid, chest, neck, head, head * rx(0.35));
                // ears fall whichever way down is, and trail behind
                let pull = head.inverse() * (Vec3::NEG_Y - (p[4] - self.old[4]) / STEP * 0.35);
                let ear = head * Quat::from_rotation_arc(Vec3::Y, (Vec3::Y + pull.clamp_length_max(1.4) * 0.6 + Vec3::NEG_Z * 0.1).normalize_or(Vec3::Y));
                (out[6].1, out[7].1) = (ear, ear);
                let a = along(hips, 8, 9);
                let b = along(a, 9, 10);
                (out[8].1, out[9].1, out[10].1) = (a, b, b);
                for (j, from) in [(11, chest), (14, chest), (17, hips), (20, hips)] {
                    leg(j, from, out);
                }
            }
        }
    }
    #[cfg(test)]
    pub fn stretched(&self, rest: &[Vec3], z: f32) -> f32 {
        self.ties.iter().filter(|t| t.2 == t.3).map(|t| (self.p[t.0].distance(self.p[t.1]) / (rest[t.0].distance(rest[t.1]) * z) - 1.0).abs()).fold(0.0, f32::max)
    }
}
