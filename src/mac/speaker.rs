//! One sound playing, through the Mac's own audio player.

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2::{class, msg_send};
use objc2_foundation::NSData;

#[link(name = "AVFoundation", kind = "framework")]
extern "C" {}

pub struct Voice(Retained<AnyObject>);

impl Voice {
    pub fn play(rate: u32, pcm: Vec<i16>) -> Option<Voice> {
        // a tiny WAV file, all in memory
        let n = pcm.len() as u32 * 2;
        let mut w = b"RIFF".to_vec();
        w.extend((36 + n).to_le_bytes());
        w.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
        w.extend(rate.to_le_bytes());
        w.extend((rate * 2).to_le_bytes());
        w.extend(b"\x02\0\x10\0data");
        w.extend(n.to_le_bytes());
        w.extend(pcm.iter().flat_map(|s| s.to_le_bytes()));
        super::pool(|| unsafe {
            let data = NSData::with_bytes(&w);
            let c: &AnyClass = class!(AVAudioPlayer);
            let raw: *mut AnyObject = msg_send![c, alloc];
            let raw: *mut AnyObject = msg_send![raw, initWithData: &*data, error: std::ptr::null_mut::<*mut AnyObject>()];
            let p = Retained::from_raw(raw)?;
            let on: Bool = msg_send![&*p, play];
            on.as_bool().then_some(Voice(p))
        })
    }
    pub fn again(&mut self, pcm: Vec<i16>) {
        if let Some(v) = Voice::play(crate::sound::RATE, pcm) {
            *self = v;
        }
    }
    pub fn done(&mut self) -> bool {
        let on: Bool = unsafe { msg_send![&*self.0, isPlaying] };
        !on.as_bool()
    }
}
