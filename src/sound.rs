//! Every sound is made from scratch, once, the first time it's needed. A bark can be the
//! real thing: put bark.wav in the album before building. One quiet thread does the playing and
//! sleeps the rest of the time; the sound device is only open while something's playing.

use std::collections::HashMap;
use std::sync::mpsc::{channel, Sender};
use std::time::{Duration, Instant};
use windows::Win32::Media::Audio::*;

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
}

const SR: f32 = 24000.0;

pub struct Player {
    tx: Option<Sender<(Snd, f32)>>,
    last: HashMap<std::mem::Discriminant<Snd>, Instant>,
}

impl Player {
    pub fn new() -> Player {
        Player { tx: None, last: HashMap::new() }
    }
    pub fn play(&mut self, s: Snd, volume: f32) {
        if volume <= 0.01 {
            return;
        }
        let gap = match s {
            Snd::Paw(_) => 70,
            Snd::Bounce(_) | Snd::Pop => 60,
            Snd::Squeak | Snd::Honk => 180,
            Snd::Scratch | Snd::Munch => 110,
            _ => 90,
        };
        let now = Instant::now();
        let k = std::mem::discriminant(&s);
        if self.last.get(&k).is_some_and(|t| now - *t < Duration::from_millis(gap)) {
            return;
        }
        self.last.insert(k, now);
        let tx = self.tx.get_or_insert_with(|| {
            let (tx, rx) = channel::<(Snd, f32)>();
            let _ = std::thread::Builder::new().name("sound".into()).stack_size(256 * 1024).spawn(move || run(rx));
            tx
        });
        let _ = tx.send((s, volume));
    }
}

struct Voice {
    out: HWAVEOUT,
    hdr: Box<WAVEHDR>,
    _pcm: Vec<i16>,
}

fn run(rx: std::sync::mpsc::Receiver<(Snd, f32)>) {
    let mut voices: Vec<Voice> = vec![];
    let mut n = 0u32;
    let real = real_bark();
    loop {
        let next = if voices.is_empty() { rx.recv().ok() } else { match rx.recv_timeout(Duration::from_millis(60)) {
            Ok(v) => Some(v),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                sweep(&mut voices);
                continue;
            }
            Err(_) => None,
        } };
        let Some((s, vol)) = next else { return };
        sweep(&mut voices);
        if voices.len() >= 6 {
            continue;
        }
        n = n.wrapping_add(1);
        let (rate, wave) = match (&real, s) {
            (Some((r, w)), Snd::Bark) => (*r, w.clone()),
            _ => (SR as u32, make(s, n)),
        };
        let pcm: Vec<i16> = wave.iter().map(|x| ((x * vol).clamp(-1.0, 1.0) * 32000.0) as i16).collect();
        unsafe {
            let f = WAVEFORMATEX { wFormatTag: 1, nChannels: 1, nSamplesPerSec: rate, nAvgBytesPerSec: rate * 2, nBlockAlign: 2, wBitsPerSample: 16, cbSize: 0 };
            let mut out = HWAVEOUT::default();
            if waveOutOpen(Some(&mut out), WAVE_MAPPER, &f, 0, 0, CALLBACK_NULL) != 0 {
                continue;
            }
            let mut hdr = Box::new(WAVEHDR { lpData: windows::core::PSTR(pcm.as_ptr() as *mut u8), dwBufferLength: (pcm.len() * 2) as u32, ..Default::default() });
            let size = std::mem::size_of::<WAVEHDR>() as u32;
            waveOutPrepareHeader(out, &mut *hdr, size);
            waveOutWrite(out, &mut *hdr, size);
            voices.push(Voice { out, hdr, _pcm: pcm });
        }
    }
}

fn sweep(v: &mut Vec<Voice>) {
    v.retain_mut(|v| {
        let done = unsafe { std::ptr::read_volatile(std::ptr::addr_of!(v.hdr.dwFlags)) } & WHDR_DONE != 0;
        if done {
            unsafe {
                waveOutUnprepareHeader(v.out, &mut *v.hdr, std::mem::size_of::<WAVEHDR>() as u32);
                waveOutClose(v.out);
            }
        }
        !done
    });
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

fn make(s: Snd, n: u32) -> Vec<f32> {
    let mut seed = 0x9E3779B97F4A7C15u64 ^ (n as u64).wrapping_mul(0xD1342543DE82EF95) | 1;
    let mut noise = move || {
        seed ^= seed >> 12;
        seed ^= seed << 25;
        seed ^= seed >> 27;
        (seed.wrapping_mul(0x2545F4914F6CDD1D) >> 40) as f32 / (1u64 << 23) as f32 - 1.0
    };
    let vary = 1.0 + noise() * 0.06;
    let secs = match s {
        Snd::Paw(_) => 0.05,
        Snd::Bark => 0.24,
        Snd::Whine => 0.38,
        Snd::Growl => 0.65,
        Snd::Squeak => 0.17,
        Snd::Honk => 0.32,
        Snd::Coin => 0.35,
        Snd::Splash => 0.5,
        Snd::Wind => 0.5,
        Snd::Launch => 0.2,
        _ => 0.09,
    };
    let len = (secs * SR) as usize;
    let (mut ph, mut lp, mut lp2, mut bp) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    (0..len)
        .map(|i| {
            let t = i as f32 / SR;
            let u = t / secs;
            let w = noise();
            let mut osc = |f: f32| {
                ph = (ph + f * vary / SR).fract();
                ph
            };
            let sine = |p: f32| (p * std::f32::consts::TAU).sin();
            let x = match s {
                Snd::Paw(v) => {
                    lp += (w - lp) * 0.22;
                    lp * (1.0 - u).powi(3) * (0.05 + 0.03 * v.min(4.0))
                }
                Snd::Bounce(h) => sine(osc(190.0 * (1.0 - u * 0.5))) * (1.0 - u).powi(3) * 0.45 * h,
                Snd::Bark => {
                    // a rough falling tone through a throat-ish filter
                    let f = 430.0 * (1.0 - 0.55 * u) + 130.0 * (u * std::f32::consts::PI).sin();
                    let p = osc(f);
                    let saw = 2.0 * p - 1.0;
                    lp += ((saw * 0.8 + w * 0.45) - lp) * 0.30;
                    bp += (lp - lp2) * 0.34;
                    lp2 += bp * 0.34;
                    let env = (u * 18.0).min(1.0) * (1.0 - u).powf(1.5);
                    (bp * 1.4 + lp * 0.5).tanh() * env * 0.8
                }
                Snd::Whine => sine(osc(720.0 + 260.0 * (u * 3.1).sin())) * (u * 8.0).min(1.0) * (1.0 - u) * 0.14,
                Snd::Growl => {
                    let p = osc(74.0 + 9.0 * (t * 23.0).sin());
                    lp += ((2.0 * p - 1.0) * (0.7 + 0.3 * sine(t * 27.0)) + w * 0.25 - lp) * 0.10;
                    lp * (u * 7.0).min(1.0) * (1.0 - u) * 0.65
                }
                Snd::Squeak => {
                    let p = osc(1500.0 + 900.0 * (u * std::f32::consts::PI).sin());
                    (sine(p) + 0.35 * sine(p * 2.0)) * (u * 14.0).min(1.0) * (1.0 - u) * 0.20
                }
                Snd::Honk => {
                    let p = osc(if u < 0.45 { 330.0 } else { 285.0 });
                    lp += (((p * 2.0 - 1.0) * 2.5).tanh() - lp) * 0.35;
                    lp * (u * 20.0).min(1.0) * (1.0 - u.powi(4)) * 0.30
                }
                Snd::Coin => sine(osc(if t < 0.07 { 988.0 } else { 1319.0 })) * (1.0 - u).powi(2) * 0.16,
                Snd::Click => sine(osc(620.0)) * (1.0 - u).powi(4) * 0.16,
                Snd::Munch => {
                    lp += (w - lp) * 0.35;
                    lp * (1.0 - u).powi(2) * (0.5 + 0.5 * sine(t * 60.0)) * 0.30
                }
                Snd::Splash => {
                    lp += (w - lp) * (0.5 - 0.4 * u);
                    lp * (u * 20.0).min(1.0) * (1.0 - u).powi(2) * 0.40
                }
                Snd::Pop => sine(osc(500.0 + 1500.0 * u)) * (1.0 - u).powi(3) * 0.16,
                Snd::Thud => sine(osc(95.0 * (1.0 - 0.5 * u))) * (1.0 - u).powi(2) * 0.45,
                Snd::Scratch => {
                    lp += (w - lp) * 0.45;
                    (w - lp) * (u * std::f32::consts::PI).sin() * 0.10
                }
                Snd::Wind => (w * 0.6) * if (t * 26.0).fract() < 0.12 { 0.28 } else { 0.0 },
                Snd::Launch => {
                    lp += (w - lp) * 0.2;
                    (lp * 0.9 + sine(osc(260.0 * (1.0 - u * 0.7))) * 0.4) * (1.0 - u).powi(2) * 0.6
                }
            };
            x.clamp(-1.0, 1.0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sounds_are_finite_and_audible() {
        for s in [Snd::Paw(2.0), Snd::Bounce(1.0), Snd::Bark, Snd::Whine, Snd::Growl, Snd::Squeak, Snd::Honk, Snd::Coin, Snd::Click, Snd::Munch, Snd::Splash, Snd::Pop, Snd::Thud, Snd::Scratch, Snd::Wind, Snd::Launch] {
            let w = make(s, 3);
            let peak = w.iter().fold(0.0f32, |a, x| a.max(x.abs()));
            assert!(w.iter().all(|x| x.is_finite()) && peak > 0.01 && peak <= 1.0, "{s:?} {peak}");
        }
    }
    #[test]
    fn a_broken_wav_is_just_ignored() {
        assert!(parse_wav(b"RIFF").is_none());
        let mut b = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\xc0\x5d\0\0\x80\xbb\0\0\x02\0\x10\0data\xff\xff\xff\x7f".to_vec();
        b.extend([0u8; 40]);
        assert_eq!(parse_wav(&b).map(|w| w.1.len()), Some(20));
    }
}
