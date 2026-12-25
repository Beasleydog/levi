//! The photos Levi drags in. They're picked by whoever builds the app: put them in `album/`,
//! run `Levi --bake` from a dev build, and they ship inside the exe (assets/album.pack).
//! Baking re-encodes each one small and upright, which also drops the hidden data phones add,
//! like where a photo was taken. A dev build reads the `album/` folder directly.

use std::path::{Path, PathBuf};
use crate::win::gpu::Result;
use crate::win::pics::{decode, jpeg};
pub use crate::win::pics::snaps;

pub const DEV: bool = cfg!(feature = "dev");
static PACK: &[u8] = include_bytes!("../assets/album.pack");

/// One picture: a file while developing, bytes in the exe for everybody else.
#[derive(Clone, PartialEq, Debug)]
pub enum Src {
    File(PathBuf),
    Baked(usize),
    /// one that came down the line, shown without a frame
    Sent,
}

/// The album being put together (dev builds only).
pub fn folder() -> PathBuf {
    std::env::var_os("LEVI_PHOTOS").map(PathBuf::from).unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("album"))
}

/// Everything in a pack: (name, bytes).
pub fn entries(pack: &'static [u8]) -> Vec<(&'static str, &'static [u8])> {
    let mut v = vec![];
    let mut p = 4;
    let take = |p: &mut usize, n: usize| {
        let r = pack.get(*p..p.checked_add(n)?)?;
        *p += n;
        Some(r)
    };
    let count = pack.get(..4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    for _ in 0..count {
        let mut one = || {
            let n = take(&mut p, 1)?[0] as usize;
            let name = std::str::from_utf8(take(&mut p, n)?).ok()?;
            let l = take(&mut p, 4)?;
            let l = u32::from_le_bytes([l[0], l[1], l[2], l[3]]) as usize;
            Some((name, take(&mut p, l)?))
        };
        let Some(e) = one() else { break };
        v.push(e);
    }
    v
}

fn files() -> Vec<PathBuf> {
    let ok = |p: &Path| p.extension().and_then(|e| e.to_str()).is_some_and(|e| ["jpg", "jpeg", "png", "webp", "gif", "bmp", "heic", "heif", "jfif"].contains(&e.to_lowercase().as_str()));
    let mut v: Vec<PathBuf> = std::fs::read_dir(folder()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| ok(p)).collect();
    v.sort();
    v
}

/// Every photo he could bring.
pub fn list() -> Vec<Src> {
    if DEV {
        return files().into_iter().map(Src::File).collect();
    }
    entries(PACK).iter().enumerate().filter(|(_, e)| e.0.ends_with(".jpg")).map(|(i, _)| Src::Baked(i)).collect()
}
/// His real bark, if one was recorded.
pub fn bark() -> Option<Vec<u8>> {
    if DEV {
        return std::fs::read(folder().join("bark.wav")).ok();
    }
    entries(PACK).iter().find(|e| e.0 == "bark.wav").map(|e| e.1.to_vec())
}

pub fn load(src: &Src, long: u32) -> Result<Picture> {
    match src {
        Src::File(p) => decode(Err(p), long),
        // there is no file to go back to
        Src::Sent => decode(Ok(&[]), long),
        Src::Baked(i) => decode(Ok(entries(PACK)[*i].1), long),
    }
}

/// Turn the album folder into the pack that ships. Returns how many photos went in.
pub fn bake(from: &Path, to: &Path) -> std::result::Result<usize, String> {
    let mut out = vec![0u8; 4];
    let mut n = 0u32;
    let mut add = |name: &str, b: &[u8]| {
        out.push(name.len() as u8);
        out.extend(name.as_bytes());
        out.extend((b.len() as u32).to_le_bytes());
        out.extend(b);
        n += 1;
    };
    let mut photos = 0;
    for f in files().iter().filter(|f| f.starts_with(from)) {
        let pic = decode(Err(f), 900).map_err(|e| format!("{}: {e}", f.display()))?;
        photos += 1;
        // names stay behind too
        add(&format!("{photos}.jpg"), &jpeg(&pic).map_err(|e| format!("{}: {e}", f.display()))?);
    }
    if let Ok(b) = std::fs::read(from.join("bark.wav")) {
        add("bark.wav", &b);
    }
    out[..4].copy_from_slice(&n.to_le_bytes());
    std::fs::write(to, out).map_err(|e| e.to_string())?;
    Ok(photos)
}

pub struct Picture {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

/// A small PNG writer for photo mode, so saving a picture needs nothing extra.
pub fn png(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let crc = |b: &[u8]| {
        !b.iter().fold(!0u32, |mut c, &x| {
            c ^= x as u32;
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 };
            }
            c
        })
    };
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |name: &[u8], body: &[u8]| {
        out.extend((body.len() as u32).to_be_bytes());
        let mut c = name.to_vec();
        c.extend(body);
        out.extend(&c);
        out.extend(crc(&c).to_be_bytes());
    };
    let mut head = vec![];
    head.extend(w.to_be_bytes());
    head.extend(h.to_be_bytes());
    head.extend([8, 6, 0, 0, 0]);
    chunk(b"IHDR", &head);
    let mut raw = Vec::with_capacity(rgba.len() + h as usize);
    for row in rgba.chunks_exact(w as usize * 4) {
        raw.push(0);
        raw.extend(row);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    let mut z = vec![0x78, 1];
    let n = raw.chunks(65535).count();
    for (i, c) in raw.chunks(65535).enumerate() {
        z.push((i + 1 == n) as u8);
        z.extend((c.len() as u16).to_le_bytes());
        z.extend((!(c.len() as u16)).to_le_bytes());
        z.extend(c);
    }
    z.extend(((b << 16) | a).to_be_bytes());
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_shipped_album_opens() {
        for (i, e) in entries(PACK).iter().enumerate().filter(|(_, e)| e.0.ends_with(".jpg")) {
            assert!(load(&Src::Baked(i), 300).is_ok(), "{}", e.0);
        }
        assert!(entries(b"\x05\0\0\0\x03ab").is_empty());
    }
    #[test]
    fn a_picture_survives_saving_and_loading() {
        let px: Vec<u8> = (0..40 * 30).flat_map(|i| [(i % 251) as u8, (i / 40 * 8) as u8, 90, 255]).collect();
        let p = std::env::temp_dir().join(format!("levi-test-{}.png", std::process::id()));
        std::fs::write(&p, png(40, 30, &px)).unwrap();
        let back = decode(Err(&p), 900).unwrap();
        let j = jpeg(&back).unwrap();
        let again = decode(Ok(&j), 20).unwrap();
        assert_eq!((again.w, again.h), (20, 15));
        // nothing hidden goes along for the ride
        assert!(!j.windows(4).any(|w| w == b"Exif" || w == b"http"));
        let _ = std::fs::remove_file(&p);
        assert_eq!((back.w, back.h, back.rgba == px), (40, 30, true));
        assert!(decode(Err(&PathBuf::from("C:/nope/none.jpg")), 900).is_err());
    }
}
