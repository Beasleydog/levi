//! Opening and saving pictures with the Mac's own codecs, and the letters for "+5" and "Good boy!".

use super::gpu::Result;
use crate::photos::Picture;
use crate::render::{Glyphs, FONT_H};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::*;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::*;
use std::ffi::c_void;
use std::path::PathBuf;

type Ref = *const c_void;
#[link(name = "ImageIO", kind = "framework")]
extern "C" {
    static kCGImageSourceCreateThumbnailFromImageAlways: Ref;
    static kCGImageSourceCreateThumbnailWithTransform: Ref;
    static kCGImageSourceThumbnailMaxPixelSize: Ref;
    static kCGImageDestinationLossyCompressionQuality: Ref;
    fn CGImageSourceCreateWithData(d: Ref, opts: Ref) -> Ref;
    fn CGImageSourceCreateThumbnailAtIndex(s: Ref, i: usize, opts: Ref) -> Ref;
    fn CGImageDestinationCreateWithData(d: Ref, kind: Ref, n: usize, opts: Ref) -> Ref;
    fn CGImageDestinationAddImage(d: Ref, i: Ref, props: Ref);
    fn CGImageDestinationFinalize(d: Ref) -> bool;
}
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    static kCGColorSpaceSRGB: Ref;
    fn CGColorSpaceCreateWithName(name: Ref) -> Ref;
    fn CGColorSpaceCreateDeviceGray() -> Ref;
    fn CGImageGetWidth(i: Ref) -> usize;
    fn CGImageGetHeight(i: Ref) -> usize;
    fn CGBitmapContextCreate(data: *mut c_void, w: usize, h: usize, bits: usize, row: usize, space: Ref, info: u32) -> Ref;
    fn CGBitmapContextCreateImage(c: Ref) -> Ref;
    fn CGContextDrawImage(c: Ref, r: CGRect, i: Ref);
}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRelease(r: Ref);
}
/// Lets go of a borrowed system thing when it's done with.
struct Own(Ref);
impl Own {
    fn new(r: Ref) -> Result<Own> {
        if r.is_null() { Err("that picture can't be opened".into()) } else { Ok(Own(r)) }
    }
}
impl Drop for Own {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) }
    }
}
unsafe fn dict(items: &[(Ref, Retained<NSNumber>)]) -> Retained<NSDictionary<NSString, NSNumber>> {
    let k: Vec<&NSString> = items.iter().map(|i| &*(i.0 as *const NSString)).collect();
    let v: Vec<&NSNumber> = items.iter().map(|i| &*i.1).collect();
    NSDictionary::from_slices(&k, &v)
}
fn whole(w: usize, h: usize) -> CGRect {
    CGRect { origin: CGPoint { x: 0.0, y: 0.0 }, size: CGSize { width: w as f64, height: h as f64 } }
}
/// Red, green, blue, alpha, already multiplied.
const RGBA: u32 = 1;

/// Decode, turn the right way up, and shrink to `long` pixels on the longest side.
pub fn decode(src: std::result::Result<&[u8], &PathBuf>, long: u32) -> Result<Picture> {
    let bytes = match src {
        Ok(b) => NSData::with_bytes(b),
        Err(p) => NSData::with_bytes(&std::fs::read(p).map_err(|e| e.to_string())?),
    };
    super::pool(|| unsafe {
        let s = Own::new(CGImageSourceCreateWithData(Retained::as_ptr(&bytes) as Ref, std::ptr::null()))?;
        let o = dict(&[(kCGImageSourceCreateThumbnailFromImageAlways, NSNumber::new_bool(true)), (kCGImageSourceCreateThumbnailWithTransform, NSNumber::new_bool(true)), (kCGImageSourceThumbnailMaxPixelSize, NSNumber::new_u32(long))]);
        let i = Own::new(CGImageSourceCreateThumbnailAtIndex(s.0, 0, Retained::as_ptr(&o) as Ref))?;
        let (w, h) = (CGImageGetWidth(i.0), CGImageGetHeight(i.0));
        let mut rgba = vec![0u8; w * h * 4];
        let space = Own::new(CGColorSpaceCreateWithName(kCGColorSpaceSRGB))?;
        let c = Own::new(CGBitmapContextCreate(rgba.as_mut_ptr() as _, w, h, 8, w * 4, space.0, RGBA))?;
        CGContextDrawImage(c.0, whole(w, h), i.0);
        drop(c);
        for p in rgba.chunks_exact_mut(4).filter(|p| p[3] != 0 && p[3] != 255) {
            for k in 0..3 {
                p[k] = (p[k] as u32 * 255 / p[3] as u32).min(255) as u8;
            }
        }
        Ok(Picture { w: w as u32, h: h as u32, rgba })
    })
}

pub fn jpeg(p: &Picture) -> Result<Vec<u8>> {
    // cut-outs get a plain white background
    let mut px: Vec<u8> = p.rgba.chunks_exact(4).flat_map(|c| {
        let on = |i: usize| ((c[i] as u32 * c[3] as u32 + 255 * (255 - c[3] as u32)) / 255) as u8;
        [on(0), on(1), on(2), 255]
    }).collect();
    let (w, h) = (p.w as usize, p.h as usize);
    super::pool(|| unsafe {
        let space = Own::new(CGColorSpaceCreateWithName(kCGColorSpaceSRGB))?;
        let c = Own::new(CGBitmapContextCreate(px.as_mut_ptr() as _, w, h, 8, w * 4, space.0, RGBA))?;
        let i = Own::new(CGBitmapContextCreateImage(c.0))?;
        let out = NSMutableData::new();
        let kind = NSString::from_str("public.jpeg");
        let d = Own::new(CGImageDestinationCreateWithData(Retained::as_ptr(&out) as Ref, Retained::as_ptr(&kind) as Ref, 1, std::ptr::null()))?;
        let o = dict(&[(kCGImageDestinationLossyCompressionQuality, NSNumber::new_f64(0.9))]);
        CGImageDestinationAddImage(d.0, i.0, Retained::as_ptr(&o) as Ref);
        if !CGImageDestinationFinalize(d.0) {
            return Err("that picture can't be saved".into());
        }
        Ok(plain(&out.to_vec()))
    })
}
/// A JPEG without the notes programs tuck into it.
fn plain(j: &[u8]) -> Vec<u8> {
    let mut v = j[..2].to_vec();
    let mut p = 2;
    while p + 4 <= j.len() && j[p] == 0xFF && j[p + 1] != 0xDA {
        let n = 2 + u16::from_be_bytes([j[p + 2], j[p + 3]]) as usize;
        // APP1 to APP15, and comments
        if !(0xE1..=0xEF).contains(&j[p + 1]) && j[p + 1] != 0xFE {
            v.extend(&j[p..(p + n).min(j.len())]);
        }
        p += n;
    }
    v.extend(&j[p.min(j.len())..]);
    v
}

/// Where pictures taken of him go.
pub fn snaps() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("Pictures/Levi Snaps")
}

/// White letters on black in one strip: (width, one byte a pixel, where each letter is).
pub fn letters() -> (usize, Vec<u8>, Glyphs) {
    super::pool(|| unsafe {
        let font = NSFont::systemFontOfSize_weight(36.0, NSFontWeightHeavy);
        let white = NSColor::whiteColor();
        let (f, c): (&AnyObject, &AnyObject) = (&font, &white);
        let look = NSDictionary::from_slices(&[NSFontAttributeName, NSForegroundColorAttributeName], &[f, c]);
        let mut at = Glyphs::new();
        let mut x = 0usize;
        for ch in ' '..='~' {
            let w = NSString::from_str(&ch.to_string()).sizeWithAttributes(Some(&look)).width.ceil();
            at.insert(ch, (x as f32, w as f32));
            x += w as usize + 4;
        }
        let h = FONT_H as usize;
        let mut px = vec![0u8; x * h];
        let space = CGColorSpaceCreateDeviceGray();
        let c = CGBitmapContextCreate(px.as_mut_ptr() as _, x, h, 8, x, space, 0);
        if !c.is_null() {
            let was = NSGraphicsContext::currentContext();
            let g: Retained<NSGraphicsContext> = objc2::msg_send![objc2::class!(NSGraphicsContext), graphicsContextWithCGContext: c, flipped: false];
            NSGraphicsContext::setCurrentContext(Some(&g));
            for (ch, &(px, _)) in &at {
                NSString::from_str(&ch.to_string()).drawAtPoint_withAttributes(CGPoint { x: px as f64, y: 2.0 }, Some(&look));
            }
            NSGraphicsContext::setCurrentContext(was.as_deref());
            CFRelease(c);
        }
        CFRelease(space);
        at.insert('\0', (x as f32, 0.0));
        (x, px, at)
    })
}
