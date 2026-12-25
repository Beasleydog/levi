//! Opening and saving pictures with Windows' own codecs.

use crate::photos::Picture;
use std::path::PathBuf;
use windows::core::{w, Interface, Result, HSTRING};
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::StructuredStorage::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::{FOLDERID_Pictures, SHCreateMemStream, SHGetKnownFolderPath, KF_FLAG_DEFAULT};

pub fn jpeg(p: &Picture) -> Result<Vec<u8>> {
    // cut-outs get a plain white background
    let bgr: Vec<u8> = p.rgba.chunks_exact(4).flat_map(|c| [2, 1, 0].map(|i| ((c[i] as u32 * c[3] as u32 + 255 * (255 - c[3] as u32)) / 255) as u8)).collect();
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let st = CreateStreamOnHGlobal(None, true)?;
        let enc = f.CreateEncoder(&GUID_ContainerFormatJpeg, std::ptr::null())?;
        enc.Initialize(&st, WICBitmapEncoderNoCache)?;
        let mut fr = None;
        enc.CreateNewFrame(&mut fr, std::ptr::null_mut())?;
        let fr = fr.unwrap();
        fr.Initialize(None)?;
        fr.SetSize(p.w, p.h)?;
        let mut fmt = GUID_WICPixelFormat24bppBGR;
        fr.SetPixelFormat(&mut fmt)?;
        fr.WritePixels(p.h, p.w * 3, &bgr)?;
        fr.Commit()?;
        enc.Commit()?;
        let mut stat = STATSTG::default();
        st.Stat(&mut stat, STATFLAG_NONAME)?;
        st.Seek(0, STREAM_SEEK_SET, None)?;
        let mut v = vec![0u8; stat.cbSize as usize];
        st.Read(v.as_mut_ptr() as _, v.len() as u32, None).ok()?;
        Ok(v)
    }
}

/// Where pictures taken of him go.
pub fn snaps() -> PathBuf {
    let pics = unsafe {
        SHGetKnownFolderPath(&FOLDERID_Pictures, KF_FLAG_DEFAULT, None).ok().and_then(|p| {
            let s = p.to_string().ok();
            CoTaskMemFree(Some(p.0 as _));
            s
        })
    };
    pics.map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join("Pictures")).join("Levi Snaps")
}

/// Decode, turn the right way up, and shrink to `long` pixels on the longest side.
pub fn decode(src: std::result::Result<&[u8], &PathBuf>, long: u32) -> Result<Picture> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let dec = match src {
            Err(path) => f.CreateDecoderFromFilename(&HSTRING::from(path.as_os_str()), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?,
            Ok(bytes) => {
                let st = SHCreateMemStream(Some(bytes)).ok_or(windows::core::Error::empty())?;
                f.CreateDecoderFromStream(&st, std::ptr::null(), WICDecodeMetadataCacheOnLoad)?
            }
        };
        let frame = dec.GetFrame(0)?;
        let turn = frame.GetMetadataQueryReader().ok().and_then(|q| {
            let mut v = Default::default();
            q.GetMetadataByName(w!("/app1/ifd/{ushort=274}"), &mut v).ok()?;
            u32::try_from(&v).ok()
        });
        let (mut w, mut h) = (0, 0);
        frame.GetSize(&mut w, &mut h)?;
        let k = (long as f32 / w.max(h) as f32).min(1.0);
        let (sw, sh) = (((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1));
        let sc = f.CreateBitmapScaler()?;
        sc.Initialize(&frame, sw, sh, WICBitmapInterpolationModeFant)?;
        let conv = f.CreateFormatConverter()?;
        conv.Initialize(&sc, &GUID_WICPixelFormat32bppRGBA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        // cache before turning, or the rotator re-decodes the file for every column
        let flat = f.CreateBitmapFromSource(&conv, WICBitmapCacheOnLoad)?;
        let rot = f.CreateBitmapFlipRotator()?;
        rot.Initialize(&flat, match turn {
            Some(3) => WICBitmapTransformRotate180,
            Some(6) => WICBitmapTransformRotate90,
            Some(8) => WICBitmapTransformRotate270,
            _ => WICBitmapTransformRotate0,
        })?;
        let src: IWICBitmapSource = rot.cast()?;
        src.GetSize(&mut w, &mut h)?;
        let mut rgba = vec![0u8; (w * h * 4) as usize];
        src.CopyPixels(std::ptr::null(), w * 4, &mut rgba)?;
        Ok(Picture { w, h, rgba })
    }
}

