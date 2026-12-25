//! Drawing on a Mac. Metal draws a small scene (Levi, a toy, a photo) into a shared multisampled
//! target, which is copied into that thing's own IOSurface, the contents of a Core Animation
//! layer. Pixels and position land in the same transaction, so nothing jitters, and the empty
//! part of the screen never costs anything.

use crate::render::*;
use crate::win::RECT;
use glam::Mat4;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::AllocAnyThread;
use objc2_app_kit::*;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::*;
use objc2_io_surface::{IOSurface, IOSurfaceRef};
use objc2_metal::*;
use objc2_quartz_core::{CALayer, CATransaction};
use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::NonNull;

pub type Result<T> = std::result::Result<T, String>;
type P<T> = Retained<ProtocolObject<T>>;
type Tex = P<dyn MTLTexture>;

static SHADER: &str = include_str!("shader.metal");
const BGRA: MTLPixelFormat = MTLPixelFormat::BGRA8Unorm;

struct Mesh {
    vb: P<dyn MTLBuffer>,
    ib: P<dyn MTLBuffer>,
    n: usize,
}
struct Target {
    w: u32,
    h: u32,
    color: Option<Tex>,
    depth: Tex,
    flat: Tex,
}

pub struct Renderer {
    dev: P<dyn MTLDevice>,
    queue: P<dyn MTLCommandQueue>,
    pub lib: Library,
    meshes: HashMap<&'static str, Mesh>,
    solid: P<dyn MTLRenderPipelineState>,
    quad: P<dyn MTLRenderPipelineState>,
    depth_on: P<dyn MTLDepthStencilState>,
    depth_off: P<dyn MTLDepthStencilState>,
    sampler: P<dyn MTLSamplerState>,
    target: Option<Target>,
    font: Tex,
    pub glyphs: Glyphs,
    pub textures: Vec<Option<Tex>>,
    samples: usize,
}

fn why(e: Retained<NSError>) -> String {
    e.localizedDescription().to_string()
}
fn at<T>(v: &T) -> NonNull<c_void> {
    NonNull::from(v).cast()
}

impl Renderer {
    pub fn new() -> Result<Renderer> {
        unsafe {
            let dev = MTLCreateSystemDefaultDevice().ok_or("This Mac has no graphics Levi can use.")?;
            let queue = dev.newCommandQueue().ok_or("no command queue")?;
            let code = dev.newLibraryWithSource_options_error(&NSString::from_str(SHADER), None).map_err(why)?;
            let samples = if dev.supportsTextureSampleCount(4) { 4 } else { 1 };
            let vertex = |stride: usize, parts: &[(MTLVertexFormat, usize)]| {
                let v = MTLVertexDescriptor::new();
                for (i, &(f, off)) in parts.iter().enumerate() {
                    let a = v.attributes().objectAtIndexedSubscript(i);
                    a.setFormat(f);
                    a.setOffset(off);
                    a.setBufferIndex(0);
                }
                v.layouts().objectAtIndexedSubscript(0).setStride(stride);
                v
            };
            let pipe = |vs: &str, ps: &str, layout: &MTLVertexDescriptor| -> Result<P<dyn MTLRenderPipelineState>> {
                let d = MTLRenderPipelineDescriptor::new();
                d.setVertexFunction(code.newFunctionWithName(&NSString::from_str(vs)).as_deref());
                d.setFragmentFunction(code.newFunctionWithName(&NSString::from_str(ps)).as_deref());
                d.setVertexDescriptor(Some(layout));
                d.setRasterSampleCount(samples);
                d.setDepthAttachmentPixelFormat(MTLPixelFormat::Depth16Unorm);
                let c = d.colorAttachments().objectAtIndexedSubscript(0);
                c.setPixelFormat(BGRA);
                // colours are already multiplied by how solid they are
                c.setBlendingEnabled(true);
                c.setSourceRGBBlendFactor(MTLBlendFactor::One);
                c.setSourceAlphaBlendFactor(MTLBlendFactor::One);
                c.setDestinationRGBBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
                c.setDestinationAlphaBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
                dev.newRenderPipelineStateWithDescriptor_error(&d).map_err(why)
            };
            use MTLVertexFormat as F;
            let solid = pipe("vs", "ps", &vertex(32, &[(F::Float3, 0), (F::Char4Normalized, 12), (F::UChar4Normalized, 16), (F::UChar4Normalized, 20), (F::UChar4, 24), (F::UChar4Normalized, 28)]))?;
            let quad = pipe("qvs", "qps", &vertex(size_of::<QuadV>(), &[(F::Float2, 0), (F::Float2, 8), (F::Float4, 16), (F::Float2, 32)]))?;
            let depth = |on: bool| {
                let d = MTLDepthStencilDescriptor::new();
                d.setDepthCompareFunction(if on { MTLCompareFunction::LessEqual } else { MTLCompareFunction::Always });
                d.setDepthWriteEnabled(on);
                dev.newDepthStencilStateWithDescriptor(&d).ok_or("no depth state")
            };
            let (depth_on, depth_off) = (depth(true)?, depth(false)?);
            let s = MTLSamplerDescriptor::new();
            s.setMinFilter(MTLSamplerMinMagFilter::Linear);
            s.setMagFilter(MTLSamplerMinMagFilter::Linear);
            s.setMipFilter(MTLSamplerMipFilter::Linear);
            let sampler = dev.newSamplerStateWithDescriptor(&s).ok_or("no sampler")?;
            let (w, letters, glyphs) = super::pics::letters();
            let d = MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(MTLPixelFormat::R8Unorm, w, FONT_H as usize, true);
            d.setMipmapLevelCount(3);
            let font = dev.newTextureWithDescriptor(&d).ok_or("no letters")?;
            for (i, (mw, m)) in crate::render::halved(letters, w, FONT_H as usize, 1).iter().enumerate() {
                font.replaceRegion_mipmapLevel_withBytes_bytesPerRow(region(*mw, FONT_H as usize >> i), i, NonNull::new(m.as_ptr() as *mut c_void).unwrap(), *mw);
            }
            Ok(Renderer { queue, lib: Library::new(), meshes: HashMap::new(), solid, quad, depth_on, depth_off, sampler, target: None, font, glyphs, textures: vec![], samples, dev })
        }
    }

    /// Only external graphics boxes can go missing, and then the next picture simply fails.
    pub fn lost(&self) -> bool {
        false
    }

    fn mesh(&mut self, name: &'static str) -> Option<()> {
        if self.meshes.contains_key(name) {
            return Some(());
        }
        let (verts, tris) = self.lib.bytes(name)?;
        let buf = |b: &[u8]| unsafe { self.dev.newBufferWithBytes_length_options(NonNull::new(b.as_ptr() as *mut c_void)?, b.len(), MTLResourceOptions::empty()) };
        self.meshes.insert(name, Mesh { vb: buf(&verts)?, ib: buf(tris)?, n: tris.len() / 2 });
        Some(())
    }

    pub fn lib(&self) -> &Library {
        &self.lib
    }
    /// His hair's been cut, or it's grown.
    pub fn hair(&mut self, len: &[u8]) {
        self.lib.hair(len);
        self.meshes.remove("levi");
    }

    /// Let go of meshes that aren't on screen any more.
    pub fn trim(&mut self, keep: impl Fn(&str) -> bool) {
        self.meshes.retain(|k, _| keep(k));
    }

    fn ensure(&mut self, w: u32, h: u32) -> Result<()> {
        if self.target.as_ref().is_some_and(|t| t.w >= w && t.h >= h && t.w * t.h <= (w * h).max(320 * 320) * 6) {
            return Ok(());
        }
        let (ow, oh) = self.target.as_ref().map_or((0, 0), |t| if t.w * t.h > (w * h).max(320 * 320) * 6 { (0, 0) } else { (t.w, t.h) });
        let (w, h) = (w.max(ow).div_ceil(64) * 64, h.max(oh).div_ceil(64) * 64);
        self.target = None;
        // Apple's own chips can keep the big multisampled part in the chip and never store it
        let tile = self.dev.supportsFamily(MTLGPUFamily::Apple2);
        let mk = |format, samples: usize| unsafe {
            let d = MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(format, w as usize, h as usize, false);
            d.setUsage(MTLTextureUsage::RenderTarget);
            d.setStorageMode(if tile && (samples > 1 || format != BGRA) { MTLStorageMode::Memoryless } else { MTLStorageMode::Private });
            if samples > 1 {
                d.setTextureType(MTLTextureType::Type2DMultisample);
                d.setSampleCount(samples);
            }
            self.dev.newTextureWithDescriptor(&d).ok_or("no room to draw")
        };
        let color = if self.samples > 1 { Some(mk(BGRA, self.samples)?) } else { None };
        self.target = Some(Target { w, h, color, depth: mk(MTLPixelFormat::Depth16Unorm, self.samples)?, flat: mk(BGRA, 1)? });
        Ok(())
    }

    /// Draw a scene. `rect` is the piece of desktop (pixels) being drawn, `ppu` pixels per world unit.
    pub fn draw(&mut self, rect: RECT, ppu: f32, scene: &Scene, bones: &[Mat4]) -> Result<()> {
        let (w, h) = ((rect.right - rect.left).max(1) as u32, (rect.bottom - rect.top).max(1) as u32);
        self.ensure(w, h)?;
        if self.lib.dress(&scene.draws) {
            self.meshes.remove("levi");
        }
        for d in &scene.draws {
            self.mesh(d.mesh);
        }
        unsafe {
            let t = self.target.as_ref().unwrap();
            let pass = MTLRenderPassDescriptor::new();
            let c = pass.colorAttachments().objectAtIndexedSubscript(0);
            c.setLoadAction(MTLLoadAction::Clear);
            c.setClearColor(MTLClearColor { red: 0.0, green: 0.0, blue: 0.0, alpha: 0.0 });
            if let Some(many) = &t.color {
                c.setTexture(Some(many));
                c.setResolveTexture(Some(&t.flat));
                c.setStoreAction(MTLStoreAction::MultisampleResolve);
            } else {
                c.setTexture(Some(&t.flat));
                c.setStoreAction(MTLStoreAction::Store);
            }
            let z = pass.depthAttachment();
            z.setTexture(Some(&t.depth));
            z.setLoadAction(MTLLoadAction::Clear);
            z.setStoreAction(MTLStoreAction::DontCare);
            z.setClearDepth(1.0);
            let cmd = self.queue.commandBuffer().ok_or("no command buffer")?;
            let e = cmd.renderCommandEncoderWithDescriptor(&pass).ok_or("no encoder")?;
            e.setViewport(MTLViewport { originX: 0.0, originY: 0.0, width: w as f64, height: h as f64, znear: 0.0, zfar: 1.0 });
            e.setDepthClipMode(MTLDepthClipMode::Clamp);
            e.setCullMode(MTLCullMode::None);
            let frame = FrameCb::new(rect, ppu);
            e.setVertexBytes_length_atIndex(at(&frame), size_of::<FrameCb>(), 1);
            e.setFragmentBytes_length_atIndex(at(&frame), size_of::<FrameCb>(), 1);
            e.setFragmentSamplerState_atIndex(Some(&self.sampler), 0);
            self.quads(&e, rect, &scene.under);
            self.loose(&e, &scene.loose, scene.loose_tex);
            let rows = bone_rows(bones);
            e.setVertexBytes_length_atIndex(at(&rows), size_of_val(&rows), 3);
            e.setRenderPipelineState(&self.solid);
            e.setDepthStencilState(Some(&self.depth_on));
            for d in &scene.draws {
                let Some(m) = self.meshes.get(d.mesh) else { continue };
                let ob = ObjCb::new(d);
                e.setVertexBytes_length_atIndex(at(&ob), size_of::<ObjCb>(), 2);
                e.setFragmentBytes_length_atIndex(at(&ob), size_of::<ObjCb>(), 2);
                e.setVertexBuffer_offset_atIndex(Some(&m.vb), 0, 0);
                e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount(MTLPrimitiveType::Triangle, m.n, MTLIndexType::UInt16, &m.ib, 0, d.shells as usize + 1);
            }
            self.quads(&e, rect, &scene.over);
            e.endEncoding();
            cmd.commit();
        }
        Ok(())
    }

    unsafe fn loose(&self, e: &ProtocolObject<dyn MTLRenderCommandEncoder>, v: &[QuadV], tex: usize) {
        let Some(tex) = self.textures.get(tex).and_then(|t| t.as_ref()).filter(|_| !v.is_empty()) else { return };
        let Some(b) = self.dev.newBufferWithBytes_length_options(NonNull::new(v.as_ptr() as *mut c_void).unwrap(), size_of_val(v), MTLResourceOptions::empty()) else { return };
        e.setRenderPipelineState(&self.quad);
        e.setDepthStencilState(Some(&self.depth_off));
        e.setVertexBuffer_offset_atIndex(Some(&b), 0, 0);
        e.setFragmentTexture_atIndex(Some(tex), 0);
        e.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, v.len());
    }

    unsafe fn quads(&self, e: &ProtocolObject<dyn MTLRenderCommandEncoder>, rect: RECT, quads: &[Quad]) {
        if quads.is_empty() {
            return;
        }
        let v = quad_verts(rect, quads);
        let Some(b) = self.dev.newBufferWithBytes_length_options(NonNull::new(v.as_ptr() as *mut c_void).unwrap(), size_of_val(&v[..]), MTLResourceOptions::empty()) else { return };
        e.setRenderPipelineState(&self.quad);
        e.setDepthStencilState(Some(&self.depth_off));
        e.setVertexBuffer_offset_atIndex(Some(&b), 0, 0);
        for (t, i, j) in quad_runs(quads) {
            let tex = if t == 0 { Some(&self.font) } else { self.textures.get(t - 1).and_then(|t| t.as_ref()) };
            if let Some(tex) = tex {
                e.setFragmentTexture_atIndex(Some(tex), 0);
                e.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, i * 6, (j - i) * 6);
            }
        }
    }

    /// Keep a picture (straight RGBA) on the GPU; returns its slot.
    pub fn add_texture(&mut self, w: u32, h: u32, rgba: &[u8]) -> Option<usize> {
        let t = unsafe {
            // full mip chain, so photos stay smooth when small
            let d = MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(MTLPixelFormat::RGBA8Unorm, w as usize, h as usize, true);
            let t = self.dev.newTextureWithDescriptor(&d)?;
            t.replaceRegion_mipmapLevel_withBytes_bytesPerRow(region(w as usize, h as usize), 0, NonNull::new(rgba.as_ptr() as *mut c_void)?, w as usize * 4);
            if w.max(h) > 1 {
                let cmd = self.queue.commandBuffer()?;
                let e = cmd.blitCommandEncoder()?;
                e.generateMipmapsForTexture(&t);
                e.endEncoding();
                cmd.commit();
            }
            t
        };
        let slot = self.textures.iter().position(|t| t.is_none()).unwrap_or(self.textures.len());
        if slot == self.textures.len() {
            self.textures.push(Some(t));
        } else {
            self.textures[slot] = Some(t);
        }
        Some(slot)
    }

    pub fn drop_texture(&mut self, slot: usize) {
        if let Some(t) = self.textures.get_mut(slot) {
            *t = None;
        }
    }

    /// What was just drawn, as straight-alpha RGBA (thumbnails, photo mode, tests).
    pub fn read(&self, w: u32, h: u32) -> Vec<u8> {
        self.read_back(w, h).unwrap_or_else(|| vec![0; (w * h * 4) as usize])
    }
    fn read_back(&self, w: u32, h: u32) -> Option<Vec<u8>> {
        let t = self.target.as_ref()?;
        let (rw, rh) = (w.min(t.w) as usize, h.min(t.h) as usize);
        let mut out = vec![0u8; (w * h * 4) as usize];
        unsafe {
            let b = self.dev.newBufferWithLength_options(rw * rh * 4, MTLResourceOptions::empty())?;
            let cmd = self.queue.commandBuffer()?;
            let e = cmd.blitCommandEncoder()?;
            e.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toBuffer_destinationOffset_destinationBytesPerRow_destinationBytesPerImage(&t.flat, 0, 0, MTLOrigin { x: 0, y: 0, z: 0 }, MTLSize { width: rw, height: rh, depth: 1 }, &b, 0, rw * 4, rw * rh * 4);
            e.endEncoding();
            cmd.commit();
            cmd.waitUntilCompleted();
            let px = std::slice::from_raw_parts(b.contents().as_ptr() as *const u8, rw * rh * 4);
            for (y, row) in px.chunks_exact(rw * 4).enumerate() {
                for (x, c) in row.chunks_exact(4).enumerate() {
                    let un = |v: u8| if c[3] == 0 { 0 } else { (v as u32 * 255 / c[3] as u32).min(255) as u8 };
                    out[(y * w as usize + x) * 4..][..4].copy_from_slice(&[un(c[2]), un(c[1]), un(c[0]), c[3]]);
                }
            }
        }
        Some(out)
    }
}

fn region(w: usize, h: usize) -> MTLRegion {
    MTLRegion { origin: MTLOrigin { x: 0, y: 0, z: 0 }, size: MTLSize { width: w, height: h, depth: 1 } }
}

// ---- on the desktop --------------------------------------------------------------------------

/// The layers everything on screen hangs from: one per screen, since a Mac window lives on one.
pub struct Stage {
    open: bool,
    roots: Vec<super::Root>,
}

/// One small moving picture on the desktop.
pub struct Sprite {
    /// the same picture on every screen, so he can walk across the join
    layers: Vec<Retained<CALayer>>,
    /// two, taking turns: one being shown, one being drawn
    bufs: [Option<(Retained<IOSurface>, Tex)>; 2],
    turn: usize,
    cap: (u32, u32),
    at: (i32, i32),
    clip: Option<(f32, f32, f32, f32)>,
}

impl Stage {
    pub fn new(_: &Renderer, on: &super::Windows) -> Result<Stage> {
        Ok(Stage { open: false, roots: on.roots() })
    }

    pub fn sprite(&self) -> Result<Sprite> {
        Ok(Sprite { layers: vec![], bufs: [None, None], turn: 0, cap: (0, 0), at: (i32::MIN, 0), clip: None })
    }

    /// Everything until `commit` appears at once, with none of the usual gliding about.
    fn open(&mut self) {
        if !self.open {
            CATransaction::begin();
            CATransaction::setDisableActions(true);
            self.open = true;
        }
    }

    /// The screens changed.
    pub fn refit(&mut self, on: &super::Windows) {
        self.arrange(&mut []);
        self.roots = on.roots();
    }

    /// Put these on screen, back to front, and nothing else.
    pub fn arrange(&mut self, order: &mut [&mut Sprite]) {
        self.open();
        for r in &self.roots {
            unsafe { r.layer.setSublayers(None) };
        }
        for s in order.iter_mut() {
            if s.layers.len() != self.roots.len() {
                s.layers = self.roots.iter().map(|_| {
                    let l = CALayer::new();
                    l.setAnchorPoint(CGPoint { x: 0.0, y: 0.0 });
                    l
                }).collect();
                self.show(s);
            }
            self.position(s);
            for (r, l) in self.roots.iter().zip(&s.layers) {
                r.layer.addSublayer(l);
            }
        }
    }

    fn show(&self, s: &Sprite) {
        let Some((surface, _)) = &s.bufs[s.turn] else { return };
        for l in &s.layers {
            let c: &AnyObject = surface;
            unsafe { l.setContents(Some(c)) };
        }
    }

    fn position(&self, s: &Sprite) {
        let k = super::unit() as f64;
        let (w, h) = (s.cap.0 as f64 / k, s.cap.1 as f64 / k);
        for (r, l) in self.roots.iter().zip(&s.layers) {
            // Macs count up from the bottom
            l.setBounds(CGRect { origin: CGPoint { x: 0.0, y: 0.0 }, size: CGSize { width: w, height: h } });
            l.setPosition(CGPoint { x: s.at.0 as f64 / k - r.x, y: r.h - (s.at.1 as f64 / k - r.y) - h });
            match s.clip {
                Some((a, b, c, d)) => {
                    let (a, b, c, d) = ((a as f64 / k).max(0.0), (b as f64 / k).max(0.0), (c as f64 / k).min(w), (d as f64 / k).min(h));
                    let m = CALayer::new();
                    m.setBackgroundColor(Some(&NSColor::blackColor().CGColor()));
                    m.setFrame(CGRect { origin: CGPoint { x: a, y: h - d }, size: CGSize { width: (c - a).max(0.0), height: (d - b).max(0.0) } });
                    unsafe { l.setMask(Some(&m)) };
                }
                None => unsafe { l.setMask(None) },
            }
        }
    }

    /// Copy what the renderer just drew into a sprite. `at` is relative to the overlay window.
    pub fn put(&mut self, r: &Renderer, s: &mut Sprite, at: (i32, i32), size: (u32, u32)) -> Result<()> {
        let t = r.target.as_ref().unwrap();
        self.open();
        if s.cap.0 < size.0 || s.cap.1 < size.1 || s.cap.0 > t.w || s.cap.1 > t.h || s.cap.0 * s.cap.1 > size.0 * size.1 * 4 + 128 * 128 {
            s.cap = (size.0.div_ceil(32) * 32, size.1.div_ceil(32) * 32);
            s.bufs = [None, None];
        }
        s.turn ^= 1;
        if s.bufs[s.turn].is_none() {
            s.bufs[s.turn] = Some(surface(&r.dev, s.cap).ok_or("no surface")?);
        }
        let tex = &s.bufs[s.turn].as_ref().unwrap().1;
        unsafe {
            let cmd = r.queue.commandBuffer().ok_or("no command buffer")?;
            let e = cmd.blitCommandEncoder().ok_or("no encoder")?;
            // the surface may be a little bigger than the picture: the target is clear out there
            let size = MTLSize { width: s.cap.0.min(t.w) as usize, height: s.cap.1.min(t.h) as usize, depth: 1 };
            let o = MTLOrigin { x: 0, y: 0, z: 0 };
            e.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(&t.flat, 0, 0, o, size, tex, 0, 0, o);
            e.endEncoding();
            cmd.commit();
            // the picture has to be finished before the desktop is told about it
            cmd.waitUntilCompleted();
        }
        self.show(s);
        s.at = at;
        self.position(s);
        Ok(())
    }

    pub fn place(&mut self, s: &mut Sprite, at: (i32, i32)) {
        if s.at != at {
            self.open();
            s.at = at;
            self.position(s);
        }
    }

    /// Show only part of a sprite (hiding behind a window), in sprite pixels.
    pub fn clip(&mut self, s: &mut Sprite, r: Option<(f32, f32, f32, f32)>) {
        self.open();
        s.clip = r;
        self.position(s);
    }

    pub fn commit(&mut self) -> Result<()> {
        if std::mem::take(&mut self.open) {
            CATransaction::commit();
            CATransaction::flush();
        }
        Ok(())
    }
}

/// Memory the graphics card can draw into and the desktop can show.
fn surface(dev: &ProtocolObject<dyn MTLDevice>, (w, h): (u32, u32)) -> Option<(Retained<IOSurface>, Tex)> {
    unsafe {
        let n = |v: u32| NSNumber::new_u32(v);
        let keys = ["IOSurfaceWidth", "IOSurfaceHeight", "IOSurfaceBytesPerElement", "IOSurfacePixelFormat"].map(NSString::from_str);
        let vals = [n(w), n(h), n(4), n(u32::from_be_bytes(*b"BGRA"))];
        let d = NSDictionary::from_slices(&[&*keys[0], &*keys[1], &*keys[2], &*keys[3]], &[&*vals[0], &*vals[1], &*vals[2], &*vals[3]]);
        let s: Option<Retained<IOSurface>> = objc2::msg_send![IOSurface::alloc(), initWithProperties: &*d];
        let s = s?;
        super::srgb(&s);
        let t = MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(BGRA, w as usize, h as usize, false);
        t.setUsage(MTLTextureUsage::ShaderRead);
        let r = &*(Retained::as_ptr(&s) as *const IOSurfaceRef);
        let tex = dev.newTextureWithDescriptor_iosurface_plane(&t, r, 0)?;
        Some((s, tex))
    }
}
