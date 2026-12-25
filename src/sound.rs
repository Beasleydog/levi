//! The sounds: short recordings-like clips made with an audio model (assets/sounds.pack), each
//! played at a slightly different pitch every time so nothing sounds canned. His bark can be the
//! real thing: put bark.wav in the album before building. One quiet thread does the playing and
//! sleeps the rest of the time; the sound device is only open while something's playing.

use crate::win::speaker::Voice;
use std::collections::HashMap;
use std::sync::mpsc::{channel, Sender};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Snd {
    Paw(f32),
    Bounce(f32),
    Bark,
    Whine,
    Growl,
    Squeak,
    Honk,
    Coin,
    Click,
    Munch,
    Splash,
    Pop,
    Thud,
    Scratch,
    Wind,
    Launch,
    Pant,
    Yawn,
    Sniff,
    Snore,
    Shake,
    Lick,
    Camera,
    Buy,
    Cheer,
    Snip,
    Buzz,
    Squish,
    Tear,
    Stitch,
}

static PACK: &[u8] = include_bytes!("../assets/sounds.pack");

impl Snd {
    /// The clip's name, how loud it sits in the mix, and how much its pitch wanders.
    fn clip(self) -> (&'static str, f32, f32) {
        match self {
            Snd::Paw(v) => ("paw", 0.06 + 0.035 * v.min(4.0), 0.05),
            Snd::Bounce(h) => ("bounce", 0.55 * h, 0.08),
            Snd::Bark => ("bark", 0.75, 0.05),
            Snd::Whine => ("whine", 0.30, 0.06),
            Snd::Growl => ("growl", 0.55, 0.06),
            Snd::Squeak => ("squeak", 0.30, 0.09),
            Snd::Honk => ("honk", 0.42, 0.05),
            Snd::Coin => ("coin", 0.22, 0.02),
            Snd::Click => ("click", 0.30, 0.04),
            Snd::Munch => ("munch", 0.60, 0.10),
            Snd::Splash => ("splash", 0.65, 0.08),
            Snd::Pop => ("pop", 0.30, 0.15),
            Snd::Thud => ("thud", 0.45, 0.08),
            Snd::Scratch => ("scratch", 0.22, 0.12),
            Snd::Wind => ("wind", 0.55, 0.03),
            Snd::Launch => ("launch", 0.60, 0.05),
            Snd::Pant => ("pant", 0.30, 0.06),
            Snd::Yawn => ("yawn", 0.28, 0.06),
            Snd::Sniff => ("sniff", 0.26, 0.08),
            Snd::Snore => ("snore", 0.13, 0.05),
            Snd::Shake => ("shake", 0.60, 0.06),
            Snd::Lick => ("lick", 0.35, 0.08),
            Snd::Camera => ("camera", 0.40, 0.0),
            Snd::Buy => ("buy", 0.30, 0.0),
            Snd::Cheer => ("cheer", 0.32, 0.0),
            Snd::Snip => ("snip", 0.34, 0.07),
            Snd::Buzz => ("buzz", 0.20, 0.0),
            Snd::Squish => ("squish", 0.42, 0.12),
            Snd::Tear => ("tear", 0.34, 0.10),
            Snd::Stitch => ("stitch", 0.26, 0.04),
        }
    }
    /// Which take to play: `paw` might be paw_1 or paw_2.
    fn take(self, n: u32) -> Option<&'static [u8]> {
        let name = self.clip().0;
        let all: Vec<_> = crate::photos::entries(PACK).into_iter().filter(|e| e.0.trim_end_matches(|c: char| c == '_' || c.is_ascii_digit()) == name).collect();
        (!all.is_empty()).then(|| all[n as usize % all.len()].1)
    }
}

pub struct Player {
    tx: Option<Sender<(Snd, f32, Instant)>>,
    last: HashMap<std::mem::Discriminant<Snd>, Instant>,
}

impl Player {
    pub fn new() -> Player {
        Player { tx: None, last: HashMap::new() }
    }
    pub fn play(&mut self, s: Snd, volume: f32) {
        if volume <= 0.01 || crate::photos::DEV && std::env::var_os("LEVI_QUIET").is_some() {
            return;
        }
        let gap = match s {
            Snd::Paw(_) => 70,
            Snd::Bounce(_) | Snd::Pop => 60,
            Snd::Squeak | Snd::Honk => 180,
            Snd::Scratch | Snd::Munch => 110,
            Snd::Buzz => 230,
            _ => 90,
        };
        let now = Instant::now();
        let k = std::mem::discriminant(&s);
        if self.last.get(&k).is_some_and(|t| now - *t < Duration::from_millis(gap)) {
            return;
        }
        self.last.insert(k, now);
        let tx = self.tx.get_or_insert_with(|| {
            let (tx, rx) = channel::<(Snd, f32, Instant)>();
            let _ = std::thread::Builder::new().name("sound".into()).stack_size(256 * 1024).spawn(move || run(rx));
            tx
        });
        let _ = tx.send((s, volume, now));
    }
}

/// Everything's played at this many samples a second.
pub const RATE: u32 = 24000;

fn run(rx: std::sync::mpsc::Receiver<(Snd, f32, Instant)>) {
    let mut voices: Vec<Voice> = vec![];
    let mut n = 0u32;
    let real = real_bark();
    loop {
        // speakers stay open for a moment, so the next sound starts the instant it's asked for
        let next = if voices.is_empty() { rx.recv().ok() } else { match rx.recv_timeout(Duration::from_millis(5000)) {
            Ok(v) => Some(v),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                voices.retain_mut(|v| !v.done());
                continue;
            }
            Err(_) => None,
        } };
        let Some((s, vol, asked)) = next else { return };
        // a footstep that's late is worse than none
        if asked.elapsed() > Duration::from_millis(if matches!(s, Snd::Paw(_)) { 45 } else { 400 }) {
            continue;
        }
        let free = voices.iter_mut().position(|v| v.done());
        if free.is_none() && voices.len() >= 6 {
            continue;
        }
        n = n.wrapping_add(1);
        let (_, mix, wander) = s.clip();
        let clip = match (&real, s) {
            (Some(r), Snd::Bark) => Some(r.clone()),
            // the same paw every time
            _ => s.take(if matches!(s, Snd::Paw(_)) { 0 } else { n }).and_then(parse_wav),
        };
        let Some((rate, mut wave)) = clip else { continue };
        if matches!(s, Snd::Paw(_)) {
            // just the tap
            let (all, tail) = (rate as usize * 55 / 1000, rate as usize * 25 / 1000);
            wave.truncate(all);
            let len = wave.len();
            for (k, x) in wave.iter_mut().rev().take(tail).enumerate() {
                *x *= k as f32 / tail.min(len) as f32;
            }
        }
        // a golden-ratio walk: never the same pitch twice running
        let speed = rate as f32 / RATE as f32 * (1.0 + wander * ((n as f32 * 0.618).fract() * 2.0 - 1.0));
        let vol = vol * if real.is_some() && s == Snd::Bark { 0.8 } else { mix };
        let pcm: Vec<i16> = (0..(wave.len() as f32 / speed) as usize).map(|i| {
            let at = i as f32 * speed;
            let (a, b) = (wave.get(at as usize).copied().unwrap_or(0.0), wave.get(at as usize + 1).copied().unwrap_or(0.0));
            (((a + (b - a) * at.fract()) * vol).clamp(-1.0, 1.0) * 32000.0) as i16
        }).collect();
        // opening a speaker can take half a second, far too late for a footstep: open it now, and the next one's on time
        if free.is_none() && matches!(s, Snd::Paw(_)) {
            voices.extend(Voice::play(RATE, vec![0; 240]));
            continue;
        }
        match free {
            Some(i) => voices[i].again(pcm),
            None => voices.extend(Voice::play(RATE, pcm)),
        }
    }
}

/// bark.wav, if there is one: 8 or 16 bit PCM, up to two seconds.
fn real_bark() -> Option<(u32, Vec<f32>)> {
    parse_wav(&crate::photos::bark()?)
}
fn parse_wav(b: &[u8]) -> Option<(u32, Vec<f32>)> {
    if b.len() < 44 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return None;
    }
    let u16_ = |p: usize| b.get(p..p + 2).map(|x| u16::from_le_bytes([x[0], x[1]]));
    let u32_ = |p: usize| b.get(p..p + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]));
    let (mut p, mut fmt) = (12usize, None);
    while p + 8 <= b.len() {
        let size = u32_(p + 4)? as usize;
        match &b[p..p + 4] {
            b"fmt " => fmt = Some((u16_(p + 8)?, u16_(p + 10)?.max(1) as usize, u32_(p + 12)?, u16_(p + 22)?)),
            b"data" => {
                let (tag, ch, rate, bits) = fmt?;
                if tag != 1 || !(4000..=192000).contains(&rate) {
                    return None;
                }
                let d = &b[p + 8..(p + 8).saturating_add(size).min(b.len())];
                let one: Vec<f32> = match bits {
                    16 => d.chunks_exact(2 * ch).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0).collect(),
                    8 => d.chunks_exact(ch).map(|c| c[0] as f32 / 128.0 - 1.0).collect(),
                    _ => return None,
                };
                return Some((rate, one.into_iter().take(rate as usize * 2).collect()));
            }
            _ => {}
        }
        p = p.checked_add(8 + size + (size & 1))?;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_sound_has_a_clean_clip() {
        use Snd::*;
        for s in [Paw(2.0), Bounce(1.0), Bark, Whine, Growl, Squeak, Honk, Coin, Click, Munch, Splash, Pop, Thud, Scratch, Wind, Launch, Pant, Yawn, Sniff, Snore, Shake, Lick, Camera, Buy, Cheer] {
            for n in 0..3 {
                let (rate, w) = parse_wav(s.take(n).unwrap_or_else(|| panic!("no clip for {s:?}"))).unwrap();
                let peak = w.iter().fold(0.0f32, |a, x| a.max(x.abs()));
                assert!(rate == 24000 && w.len() < 36000 && peak > 0.3 && peak < 0.99, "{s:?} {rate} {} {peak}", w.len());
            }
        }
        assert_ne!(Bark.take(0), Bark.take(1));
    }
    #[test]
    fn a_broken_wav_is_just_ignored() {
        assert!(parse_wav(b"RIFF").is_none());
        let mut b = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\xc0\x5d\0\0\x80\xbb\0\0\x02\0\x10\0data\xff\xff\xff\x7f".to_vec();
        b.extend([0u8; 40]);
        assert_eq!(parse_wav(&b).map(|w| w.1.len()), Some(20));
    }
}
#[cfg(all(test, windows))]
mod speed {
    use super::*;
    /// How long a footstep waits for its speaker: the first one, and the ones after it.
    #[test]
    #[ignore]
    fn steps_start_at_once() {
        let quiet = || vec![0i16; 1200];
        let t = Instant::now();
        let mut v = Voice::play(RATE, quiet()).unwrap();
        let first = t.elapsed();
        std::thread::sleep(Duration::from_millis(300));
        assert!(v.done());
        let t = Instant::now();
        v.again(quiet());
        println!("a new speaker {first:?}, one that's open {:?}", t.elapsed());
        std::thread::sleep(Duration::from_millis(300));
        assert!(v.done());
    }
}
