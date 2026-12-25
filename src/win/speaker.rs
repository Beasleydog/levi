//! One sound playing, through the plain old Windows wave device.

use windows::Win32::Media::Audio::*;

pub struct Voice {
    out: HWAVEOUT,
    hdr: Box<WAVEHDR>,
    _pcm: Vec<i16>,
}

const SIZE: u32 = std::mem::size_of::<WAVEHDR>() as u32;

impl Voice {
    pub fn play(rate: u32, pcm: Vec<i16>) -> Option<Voice> {
        unsafe {
            let f = WAVEFORMATEX { wFormatTag: 1, nChannels: 1, nSamplesPerSec: rate, nAvgBytesPerSec: rate * 2, nBlockAlign: 2, wBitsPerSample: 16, cbSize: 0 };
            let mut out = HWAVEOUT::default();
            if waveOutOpen(Some(&mut out), WAVE_MAPPER, &f, 0, 0, CALLBACK_NULL) != 0 {
                return None;
            }
            let mut hdr = Box::new(WAVEHDR { lpData: windows::core::PSTR(pcm.as_ptr() as *mut u8), dwBufferLength: (pcm.len() * 2) as u32, ..Default::default() });
            waveOutPrepareHeader(out, &mut *hdr, SIZE);
            waveOutWrite(out, &mut *hdr, SIZE);
            Some(Voice { out, hdr, _pcm: pcm })
        }
    }
    /// Finished? Then the device is closed as well.
    pub fn done(&mut self) -> bool {
        let done = unsafe { std::ptr::read_volatile(std::ptr::addr_of!(self.hdr.dwFlags)) } & WHDR_DONE != 0;
        if done {
            unsafe {
                waveOutUnprepareHeader(self.out, &mut *self.hdr, SIZE);
                waveOutClose(self.out);
            }
        }
        done
    }
}
