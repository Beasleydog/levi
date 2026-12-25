//! His hair: how long it is at every point of him, and how it grows back.
//! 0 is shaved, 85 a fresh haircut, 170 fluffy, 255 a mop.

use crate::save;
use glam::{IVec3, Vec3};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub const CUT: u8 = 85;
pub const FLUFFY: u8 = 170;
const DAY: f32 = 86_400.0;

/// A look to try from the art tools: LEVI_HAIR=85, or 0-255 for one end of him to the other.
pub fn from_env() -> Option<Vec<u8>> {
    let v = std::env::var("LEVI_HAIR").ok()?;
    let n = v.parse::<u8>().ok()?;
    Some(vec![n; 60_000])
}

#[derive(Clone, PartialEq, Debug)]
pub struct Hair {
    pub len: Vec<u8>,
    /// when it was that long
    at: u64,
}

fn secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
pub fn path() -> PathBuf {
    save::dir().join("hair.dat")
}
/// Shaved to fluffy in a fortnight; past fluffy it takes its time.
pub fn grown(from: u8, days: f32) -> u8 {
    let f = f32::from(FLUFFY);
    let (l, quick, slow) = (f32::from(from), f / 14.0, 85.0 / 28.0);
    let to_fluffy = ((f - l) / quick).max(0.0);
    let l = if days < to_fluffy { l + days * quick } else { l.max(f) + (days - to_fluffy) * slow };
    l.min(255.0) as u8
}

impl Hair {
    pub fn fluffy(n: usize) -> Hair {
        Hair { len: vec![FLUFFY; n], at: secs() }
    }
    /// As it is today. `n` is how many points he has.
    pub fn load(n: usize) -> Hair {
        let mut h = std::fs::read(path()).ok().and_then(|b| Hair::parse(&b)).filter(|h| h.len.len() == n).unwrap_or_else(|| Hair::fluffy(n));
        h.catch_up(secs());
        h
    }
    fn parse(b: &[u8]) -> Option<Hair> {
        let b = b.strip_prefix(b"HAIR")?;
        Some(Hair { at: u64::from_le_bytes(b.get(..8)?.try_into().ok()?), len: b.get(8..)?.to_vec() })
    }
    fn catch_up(&mut self, now: u64) {
        let days = now.saturating_sub(self.at) as f32 / DAY;
        self.len.iter_mut().for_each(|l| *l = grown(*l, days));
        self.at = now;
    }
    pub fn store(&mut self) -> std::io::Result<()> {
        self.at = secs();
        std::fs::create_dir_all(save::dir())?;
        let mut b = b"HAIR".to_vec();
        b.extend(self.at.to_le_bytes());
        b.extend(&self.len);
        let tmp = path().with_extension("tmp");
        std::fs::write(&tmp, b)?;
        std::fs::rename(tmp, path())
    }
    /// 0 shaved to 3 a mop, on average.
    pub fn mean(&self) -> f32 {
        self.len.iter().map(|l| f32::from(*l)).sum::<f32>() / self.len.len().max(1) as f32 / 85.0
    }
}

type Mesh = (std::borrow::Cow<'static, [u8]>, &'static [u8]);
fn at(v: &[u8], i: usize) -> Vec3 {
    let f = |k: usize| f32::from_le_bytes(v[i * 32 + k * 4..i * 32 + k * 4 + 4].try_into().unwrap());
    Vec3::new(f(0), f(1), f(2))
}
/// How far his clothes hold his hair down, for each point of him: 0 not at all, 255 flat.
/// Hair stops at the cloth over it, and stands up again further away.
pub fn pressed(him: &[u8], worn: &[Mesh]) -> Vec<u8> {
    const CELL: f32 = 0.05;
    const TALL: f32 = 0.16;
    let key = |p: Vec3, z: f32| (p / z).floor().as_ivec3();
    let mut cloth: HashMap<IVec3, Vec<Vec3>> = HashMap::new();
    let mut seen = HashSet::new();
    for (v, tris) in worn {
        for t in tris.chunks_exact(6) {
            let [a, b, c] = [0, 2, 4].map(|k| at(v, u16::from_le_bytes([t[k], t[k + 1]]) as usize));
            // dotted all over with points, so big triangles count too
            let n = (a.distance(b).max(b.distance(c)).max(c.distance(a)) / 0.018).ceil().clamp(1.0, 24.0) as usize;
            for i in 0..=n {
                for j in 0..=n - i {
                    let p = a + (b - a) * (i as f32 / n as f32) + (c - a) * (j as f32 / n as f32);
                    if seen.insert(key(p, 0.012)) {
                        cloth.entry(key(p, CELL)).or_default().push(p);
                    }
                }
            }
        }
    }
    let n = him.len() / 32;
    if cloth.is_empty() {
        return vec![0; n];
    }
    (0..n).map(|i| {
        let b = &him[i * 32..];
        if b[20] <= 4 {
            return 0;
        }
        let (p, up) = (at(him, i), Vec3::new(b[12] as i8 as f32, b[13] as i8 as f32, b[14] as i8 as f32).normalize_or_zero());
        let mut room = TALL;
        // look along the hair, a stretch at a time
        let mid = key(p + up * 0.05, CELL);
        for d in 0..27 {
            let c = mid + IVec3::new(d % 3 - 1, d / 3 % 3 - 1, d / 9 - 1);
            for q in cloth.get(&c).into_iter().flatten() {
                let d = *q - p;
                let h = d.dot(up);
                if h > -0.02 {
                    let side = (d - up * h).length();
                    room = room.min((h - 0.006).max(0.004) + (side - 0.012).max(0.0) * 1.1);
                }
            }
        }
        ((1.0 - room / TALL) * 255.0) as u8
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_grows_back_in_a_fortnight() {
        assert_eq!(grown(0, 0.0), 0);
        assert!(grown(0, 7.0).abs_diff(CUT) < 3 && grown(0, 14.0).abs_diff(FLUFFY) < 3);
        assert!(grown(FLUFFY, 14.0) > 200 && grown(CUT, 400.0) == 255 && grown(255, 1.0) == 255);
        // the same whether he's looked at every day or once
        let mut l = 10;
        for _ in 0..10 {
            l = grown(l, 1.0);
        }
        assert!(l.abs_diff(grown(10, 10.0)) < 12);
        let mut h = Hair { len: vec![0, 85], at: 1000 };
        h.catch_up(1000 + 86_400 * 14);
        assert!(h.len[0].abs_diff(FLUFFY) < 3 && h.len[1] > FLUFFY);
    }
}
