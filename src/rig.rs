//! Levi's skeleton. A `Pose` is a handful of numbers (how high his hips are, where he's
//! looking, where each paw goes); `solve` turns one into bone matrices with 2-bone IK for
//! the legs. Because every pose is the same set of numbers, any two of them blend, which is
//! how he sits, lies down and rolls over without a single canned clip.

use glam::{Mat3, Mat4, Quat, Vec3};

pub const N: usize = 33;
pub mod b {
    pub const ROOT: usize = 0;
    pub const SPINE: usize = 1;
    pub const CHEST: usize = 2;
    pub const NECK: usize = 3;
    pub const HEAD: usize = 4;
    pub const JAW: usize = 5;
    pub const EAR: [usize; 4] = [6, 7, 8, 9];
    pub const TAIL: [usize; 3] = [10, 11, 12];
    /// front left, front right, back left, back right
    pub const LEG: [usize; 4] = [13, 16, 19, 23];
    pub const LID: [usize; 2] = [27, 28];
    pub const EYE: [usize; 2] = [29, 30];
    pub const TONGUE: usize = 31;
    pub const TAG: usize = 32;
}

pub struct Rig {
    pub parent: [i32; N],
    pub rest: [Vec3; N],
}

impl Rig {
    pub fn load() -> Rig {
        let mut r = Rig { parent: [-1; N], rest: [Vec3::ZERO; N] };
        let text = std::env::var("LEVI_RIG").ok().and_then(|p| std::fs::read_to_string(p).ok());
        for (i, l) in text.as_deref().unwrap_or(include_str!("../assets/rig.txt")).lines().enumerate().take(N) {
            let f: Vec<f32> = l.split_whitespace().skip(1).map(|v| v.parse().unwrap()).collect();
            r.parent[i] = f[0] as i32;
            r.rest[i] = Vec3::new(f[1], f[2], f[3]);
        }
        r
    }
}

/// Everything is relative to standing square, so all zeroes is a plain stand.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    /// hips and chest up or down
    pub hip: f32,
    pub chest: f32,
    /// body forward / back over his feet
    pub fwd: f32,
    /// rolled onto his side (1.57) or back (3.14)
    pub roll: f32,
    /// sideways curl of the spine
    pub bend: f32,
    pub arch: f32,
    pub neck: f32,
    /// where the head points: down, left, tilted
    pub head_p: f32,
    pub head_y: f32,
    pub head_r: f32,
    /// paws from where they'd stand: x out, y up, z forward (FL FR BL BR)
    pub foot: [[f32; 3]; 4],
    /// 1 = paws belong to the body (held, on his back), 0 = planted on the floor
    pub free: f32,
    /// back feet flat on the ground, as when sitting
    pub hock: f32,
    pub jaw: f32,
    pub tongue: f32,
    pub lid: f32,
    pub ear: f32,
    pub tail: f32,
    pub wag: f32,
    pub wag_hz: f32,
}

pub const POSE_LEN: usize = std::mem::size_of::<Pose>() / 4;

impl Pose {
    pub fn arr(&self) -> &[f32; POSE_LEN] {
        unsafe { &*(self as *const Pose as *const [f32; POSE_LEN]) }
    }
    pub fn arr_mut(&mut self) -> &mut [f32; POSE_LEN] {
        unsafe { &mut *(self as *mut Pose as *mut [f32; POSE_LEN]) }
    }
    pub fn mix(&self, o: &Pose, t: f32) -> Pose {
        let mut r = *self;
        for (a, b) in r.arr_mut().iter_mut().zip(o.arr()) {
            *a += (b - *a) * t;
        }
        r
    }
}

/// What the springs and gait add on top of a pose.
#[derive(Clone, Copy, Default)]
pub struct Extra {
    pub time: f32,
    pub wag_phase: f32,
    /// paw positions in his own space (floor-relative), from the gait
    pub feet: [Vec3; 4],
    /// how far each paw tips as it leaves the ground
    pub toe: [f32; 4],
    pub ear: [glam::Vec2; 2],
    pub tail: glam::Vec2,
    pub tag: glam::Vec2,
    pub breath: f32,
    pub eye: glam::Vec2,
    pub scale: f32,
}

pub fn home(rig: &Rig, i: usize) -> Vec3 {
    // where the paw's own bone sits when standing
    let p = if i < 2 { rig.rest[b::LEG[i] + 2] } else { rig.rest[b::LEG[i] + 3] };
    Vec3::new(p.x, 0.0, p.z)
}

/// Rotation taking the rest direction `d0` (hinged on x) to `d1`, keeping the hinge near `side`.
fn swing(d0: Vec3, d1: Vec3, side0: Vec3, side1: Vec3) -> Quat {
    let basis = |d: Vec3, s: Vec3| {
        let d = d.normalize_or(Vec3::NEG_Y);
        let s = (s - d * s.dot(d)).normalize_or(Vec3::X);
        Mat3::from_cols(s, d, s.cross(d))
    };
    Quat::from_mat3(&(basis(d1, side1) * basis(d0, side0).transpose())).normalize()
}

pub struct Solved {
    pub skin: [Mat4; N],
    pub pos: [Vec3; N],
    pub rot: [Quat; N],
}

pub fn solve(rig: &Rig, p: &Pose, e: &Extra) -> Solved {
    use b::*;
    let r = &rig.rest;
    let mut pos = *r;
    let mut rot = [Quat::IDENTITY; N];
    // ---- body: a stiff-ish spine from hips to chest
    // A shoulder rolls over the ribs, rather than pivoting through the floor.
    let lift = (1.0-p.roll.cos()) * 0.033 * p.free;
    let curl = crate::body::ease((p.bend.abs()-0.57)/0.66);
    let hip = r[ROOT] + Vec3::new(0.0, p.hip+lift, p.fwd);
    let chest_h = r[CHEST].y + p.chest + lift + e.breath * 0.006;
    let span = r[CHEST].distance(r[ROOT]);
    let rise = ((chest_h - hip.y) / span).clamp(-0.92, 0.95);
    let rest_rise = (r[CHEST].y - r[ROOT].y) / span;
    let pitch = rise.asin() - rest_rise.asin();
    let body = Quat::from_rotation_x(-pitch);
    pos[ROOT] = hip;
    rot[ROOT] = Quat::from_rotation_y(-p.bend * 0.5) * Quat::from_rotation_x(-pitch + p.arch * 0.5);
    let along = |a: usize, c: usize| body * (r[c] - r[a]);
    rot[SPINE] = body;
    pos[SPINE] = hip + along(ROOT, SPINE) + Vec3::Y * p.arch * 0.05 - Vec3::X*0.052*curl;
    rot[CHEST] = Quat::from_rotation_y(p.bend * 0.5) * Quat::from_rotation_x(-pitch - p.arch * 0.5);
    pos[CHEST] = hip + along(ROOT, CHEST) + Vec3::X * p.bend * 0.05 - Vec3::Z*0.081*curl;
    // ---- neck and head: the head keeps looking where it's told whatever the body does
    let neck_q = Quat::from_rotation_y(p.bend * 0.5 + p.head_y * 0.4 + curl*0.64) * Quat::from_rotation_x(-pitch * 0.45 + p.neck + p.head_p * 0.3);
    pos[NECK] = pos[CHEST] + rot[CHEST] * (r[NECK] - r[CHEST]);
    rot[NECK] = neck_q;
    pos[HEAD] = pos[NECK] + neck_q * (r[HEAD] - r[NECK]);
    rot[HEAD] = Quat::from_rotation_y(p.bend * 0.5 + p.head_y + curl*0.41) * Quat::from_rotation_x(p.head_p) * Quat::from_rotation_z(p.head_r);
    let hq = rot[HEAD];
    let child = |pos: &[Vec3; N], rot: &[Quat; N], i: usize| {
        let q = rig.parent[i] as usize;
        pos[q] + rot[q] * (r[i] - r[q])
    };
    pos[JAW] = child(&pos, &rot, JAW);
    rot[JAW] = hq * Quat::from_rotation_x(p.jaw * 0.62);
    pos[TONGUE] = child(&pos, &rot, TONGUE) + rot[JAW] * Vec3::new(0.0, 0.004, 0.045) * p.tongue;
    rot[TONGUE] = rot[JAW] * Quat::from_rotation_x(p.tongue * (0.65 + 0.08 * (e.time * 17.0).sin()));
    for s in 0..2 {
        let sg = if s == 0 { 1.0 } else { -1.0 };
        let (a, c) = (EAR[s * 2], EAR[s * 2 + 1]);
        pos[a] = child(&pos, &rot, a);
        rot[a] = hq * Quat::from_rotation_z(sg * (p.ear * 0.75) + e.ear[s].x * 0.6) * Quat::from_rotation_x(e.ear[s].y * 0.6 - p.head_p * 0.5);
        pos[c] = child(&pos, &rot, c);
        rot[c] = rot[a] * Quat::from_rotation_z(e.ear[s].x * 0.7 - sg * p.ear * 0.25) * Quat::from_rotation_x(e.ear[s].y * 0.7);
        pos[LID[s]] = child(&pos, &rot, LID[s]);
        rot[LID[s]] = hq * Quat::from_rotation_x(-1.02 + 1.75 * p.lid.clamp(0.0, 1.0));
        pos[EYE[s]] = child(&pos, &rot, EYE[s]);
        rot[EYE[s]] = hq * Quat::from_rotation_y(e.eye.x) * Quat::from_rotation_x(e.eye.y);
    }
    pos[TAG] = child(&pos, &rot, TAG);
    rot[TAG] = Quat::from_rotation_z(e.tag.x) * Quat::from_rotation_x(e.tag.y);
    // ---- tail: each piece lags the one before
    let mut q = rot[ROOT];
    for (i, &t) in TAIL.iter().enumerate() {
        let lag = e.wag_phase - i as f32 * 0.75;
        let w = p.wag * lag.sin() * (0.43 + 0.15 * i as f32) + e.tail.x * 0.5;
        q = q * Quat::from_rotation_x(-(p.tail * [0.75, 0.42, 0.28][i]) + e.tail.y * 0.4) * Quat::from_rotation_z(-w);
        pos[t] = child(&pos, &rot, t);
        rot[t] = q;
    }
    // ---- rolling over turns the body about its own length; the paws go too if they're free
    let roll = Quat::from_rotation_z(p.roll);
    {
        let mid = Vec3::new(0.0, (hip.y + chest_h) * 0.5, 0.0);
        for i in 0..N {
            if (LEG[0]..LID[0]).contains(&i) {
                continue;
            }
            // the head only comes part of the way
            let rq = if matches!(i, 4..=9 | 27..=31) { Quat::from_rotation_z(p.roll - 0.32*p.roll.sin()) } else { roll };
            pos[i] = mid + roll * (pos[i] - mid);
            rot[i] = rq * rot[i];
        }
        // rebuild the head's children from the rolled head so nothing comes apart
        pos[HEAD] = pos[NECK] + rot[NECK] * (r[HEAD] - r[NECK]);
        for i in [JAW, TONGUE, EAR[0], EAR[1], EAR[2], EAR[3], LID[0], LID[1], EYE[0], EYE[1]] {
            let q = rig.parent[i] as usize;
            pos[i] = pos[q] + rot[q] * (r[i] - r[q]);
            if i == TONGUE { pos[i] += rot[q]*Vec3::new(0.0,0.004,0.045)*p.tongue; }
        }
    }
    // ---- legs
    for i in 0..4 {
        let l = LEG[i];
        let front = i < 2;
        let par = if front { CHEST } else { ROOT };
        let mut top = pos[par] + rot[par] * (r[l] - r[par]);
        let paw_bone = if front { l + 2 } else { l + 3 };
        let h = home(rig, i);
        let sg = if i % 2 == 0 { 1.0 } else { -1.0 };
        let off = Vec3::new(p.foot[i][0] * sg, p.foot[i][1], p.foot[i][2]);
        let planted = e.feet[i] + Vec3::Y * off.y;
        // free paws hang from the body and roll with it
        let mid = Vec3::new(0.0, (hip.y + chest_h) * 0.5, 0.0);
        let body_h = if front { p.chest } else { p.hip };
        let loose = mid + roll * (h + off + Vec3::Y * body_h * p.free - mid);
        let mut paw = planted.lerp(loose, p.free.clamp(0.0, 1.0));
        paw.y += r[paw_bone].y;
        // Weight the shortest angle, so a complete revolution returns to neutral.
        let twist = Quat::from_rotation_z(p.roll - (1.0-p.free)*p.roll.sin());
        let side = twist*Vec3::X;
        let up = twist*Vec3::Y;
        let toe = e.toe[i];
        let paw_q = twist * Quat::from_rotation_x(toe);
        // the ankle the two long bones aim for
        let end = if front {
            paw
        } else {
            let rest_meta = r[l + 2] - r[l + 3];
            let lean = -1.15 * p.hock + toe * 0.8;
            paw + twist * Quat::from_rotation_x(lean) * rest_meta
        };
        let (l1, l2) = (r[l].distance(r[l + 1]), r[l + 1].distance(r[l + 2]));
        // Glide the scapula with the reaching foreleg. Keep the actual
        // foot on its anchor, softening extension before the knee locks.
        let fwd = side.cross(up);
        let reach = (end-top).dot(fwd);
        top += fwd * reach * if front {0.24} else {0.12};
        let delta = end-top;
        let total = l1+l2;
        let length = delta.length();
        let soft = 0.032;
        let stretch = (length - total + soft).max(0.0);
        let len = (length-stretch + soft*(1.0-(-stretch/soft).exp())).max((l1-l2).abs()+0.01);
        let ca = ((l1*l1 + len*len - l2*l2)/(2.0*l1*len)).clamp(-1.0,1.0);
        // In a deep fold, projecting forward onto the normal plane can
        // reverse the knee. Keep its pole on the same side of the limb.
        let vertical = -delta.dot(up);
        let pole = fwd * (0.145 + (vertical-0.145).max(0.0)) + up * delta.dot(fwd);
        let bend = pole.normalize_or(fwd) * if front {-1.0} else {1.0};
        let mid_j = top + delta * (l1*ca/len) + bend*(l1*(1.0-ca*ca).max(0.0).sqrt());
        pos[l] = top;
        rot[l] = swing(r[l + 1] - r[l], mid_j - top, Vec3::X, side);
        pos[l + 1] = mid_j;
        rot[l + 1] = swing(r[l + 2] - r[l + 1], end - mid_j, Vec3::X, side);
        if front {
            pos[l + 2] = end;
            rot[l + 2] = paw_q;
        } else {
            pos[l + 2] = end;
            rot[l + 2] = swing(r[l + 3] - r[l + 2], paw - end, Vec3::X, side);
            pos[l + 3] = paw;
            rot[l + 3] = paw_q;
        }
    }
    let skin = std::array::from_fn(|i| Mat4::from_rotation_translation(rot[i], pos[i] - rot[i] * r[i]));
    Solved { skin, pos, rot }
}

// ---- the poses he knows ------------------------------------------------------------------------

const Z4: [[f32; 3]; 4] = [[0.0; 3]; 4];
const P0: Pose = Pose { hip: 0.0, chest: 0.0, fwd: 0.0, roll: 0.0, bend: 0.0, arch: 0.0, neck: 0.0, head_p: 0.0, head_y: 0.0, head_r: 0.0, foot: Z4, free: 0.0, hock: 0.0, jaw: 0.0, tongue: 0.0, lid: 0.08, ear: 0.0, tail: 0.25, wag: 0.0, wag_hz: 2.2 };

pub const STAND: Pose = P0;
pub const SIT: Pose = Pose { hip: -0.325, chest: -0.02, fwd: 0.03, foot: [[0.0, 0.0, -0.04], [0.0, 0.0, -0.04], [0.045, 0.0, 0.17], [0.045, 0.0, 0.17]], hock: 1.0, tail: 1.75, neck: -0.05, ..P0 };
pub const LIE: Pose = Pose { hip: -0.33, chest: -0.33, foot: [[0.0, 0.0, 0.20], [0.0, 0.0, 0.20], [0.07, 0.0, 0.12], [0.07, 0.0, 0.12]], hock: 1.0, tail: 1.9, neck: 0.05, ..P0 };
pub const HEAD_DOWN: Pose = Pose { neck: 0.95, head_p: 0.15, lid: 0.35, ..LIE };
/// curled up asleep, nose to tail
pub const CURL: Pose = Pose { hip: -0.35, chest: -0.36, bend: 1.23, neck: 1.31, head_p: 0.30, head_y: 1.33, head_r: 0.22, lid: 1.0, foot: [[-0.02, 0.0, 0.10], [0.0, 0.0, 0.14], [0.06, 0.0, 0.16], [0.02, 0.0, 0.18]], hock: 1.0, tail: 2.3, ear: -0.05, ..P0 };
pub const SIDE: Pose = Pose { hip: -0.355, chest: -0.36, roll: 1.35, neck: 0.58, lid: 1.0, free: 1.0, foot: [[0.0, 0.10, 0.06], [0.0, 0.06, 0.10], [0.0, 0.10, 0.02], [0.0, 0.07, -0.05]], tail: 1.4, head_p: 0.1, ..P0 };
/// belly up
pub const BACK: Pose = Pose { hip: -0.335, chest: -0.34, roll: 2.95, neck: 1.05, free: 1.0, foot: [[0.03, 0.20, 0.05], [0.03, 0.18, 0.08], [0.07, 0.16, 0.05], [0.07, 0.18, 0.02]], tail: 1.1, head_p: -0.15, jaw: 0.35, tongue: 0.5, lid: 0.35, wag: 0.5, wag_hz: 2.6, ..P0 };
pub const BOW: Pose = Pose { hip: 0.03, chest: -0.30, fwd: -0.07, foot: [[0.02, 0.0, 0.14], [0.02, 0.0, 0.14], [0.02, 0.0, 0.0], [0.02, 0.0, 0.0]], neck: -0.30, head_p: -0.20, tail: 0.0, wag: 0.9, wag_hz: 3.4, jaw: 0.3, tongue: 0.4, ..P0 };
pub const SNIFF: Pose = Pose { chest: -0.10, neck: 1.25, head_p: 0.75, tail: 0.3, ..P0 };
pub const DIG: Pose = Pose { hip: 0.02, chest: -0.17, neck: 0.75, head_p: 0.55, tail: 0.0, wag: 0.5, ..P0 };
pub const STRETCH: Pose = Pose { hip: 0.02, chest: -0.33, fwd: -0.11, foot: [[0.0, 0.0, 0.20], [0.0, 0.0, 0.20], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]], neck: -0.35, head_p: -0.45, jaw: 0.9, tongue: 0.55, lid: 0.95, tail: -0.1, ..P0 };
pub const CROUCH: Pose = Pose { hip: -0.13, chest: -0.20, fwd: -0.03, neck: 0.55, head_p: 0.05, tail: 0.6, ear: 0.15, ..P0 };
pub const HELD: Pose = Pose { hip: -0.03, chest: 0.02, free: 1.0, arch: 0.35, foot: [[0.02, -0.02, 0.05], [0.02, -0.02, 0.05], [0.0, -0.05, 0.03], [0.0, -0.05, 0.03]], tail: 1.6, ear: 0.18, neck: 0.1, ..P0 };
pub const BEG: Pose = Pose { hip: -0.30, chest: 0.16, fwd: 0.06, foot: [[-0.01, 0.42, 0.06], [-0.01, 0.42, 0.06], [0.05, 0.0, 0.16], [0.05, 0.0, 0.16]], hock: 1.0, tail: 1.6, head_p: -0.1, wag: 0.5, ..P0 };
pub const PAW: Pose = Pose { foot: [[0.0, 0.27, 0.13], [0.0, 0.0, -0.04], [0.045, 0.0, 0.17], [0.045, 0.0, 0.17]], head_r: 0.12, ..SIT };
pub const LEG_UP: Pose = Pose { hip: 0.01, foot: [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.17, 0.22, -0.02], [0.0, 0.0, 0.0]], head_p: 0.05, lid: 0.45, tail: 0.0, ..P0 };
pub const EAT: Pose = Pose { chest: -0.09, neck: 1.2, head_p: 0.85, tail: 0.2, wag: 0.5, wag_hz: 2.6, ..P0 };
/// How each trick looks at its best, and which way to stand so you can see it.
pub fn trick(id: &str) -> (Pose, f32) {
    let glad = Pose { jaw: 0.35, tongue: 0.4, head_p: -0.10, wag: 0.0, ..SIT };
    match id {
        "paw" => (Pose { foot: [[-0.02, 0.0, -0.04], [0.05, 0.40, 0.20], SIT.foot[2], SIT.foot[3]], head_r: 0.12, ..glad }, 0.35),
        "spin" => (Pose { bend: 0.7, head_y: 0.5, jaw: 0.4, tongue: 0.5, wag: 0.0, ..STAND }, 1.0),
        "speak" => (Pose { jaw: 0.95, head_p: -0.35, ear: 0.2, wag: 0.0, ..SIT }, 0.6),
        "beg" => (Pose { jaw: 0.35, tongue: 0.4, wag: 0.0, ..BEG }, 0.8),
        "roll" => (Pose { wag: 0.0, ..BACK }, 0.9),
        "bow" => (Pose { wag: 0.0, ..BOW }, 0.7),
        "dead" => (DEAD, 0.8),
        _ => (glad, 0.2),
    }
}
pub const DEAD: Pose = Pose { jaw: 0.5, tongue: 0.9, lid: 0.7, wag: 0.0, ..SIDE };
pub const PULL: Pose = Pose { hip: -0.09, chest: -0.14, fwd: -0.07, neck: 0.55, head_p: -0.05, tail: 0.2, wag: 0.4, jaw: 0.28, ear: 0.05, foot: [[0.02, 0.0, 0.05], [0.02, 0.0, 0.05], [0.03, 0.0, 0.03], [0.03, 0.0, 0.03]], ..P0 };
