//! The 3D renderer. One Direct3D 11 device draws a small scene (Levi, a toy, a photo)
//! into a shared multisampled target, which is copied into that thing's own
//! DirectComposition surface. Pixels and position land in the same commit, so nothing
//! jitters, and the empty part of the screen never costs anything.

use glam::{Mat4, Vec2, Vec3};
use std::collections::HashMap;
use windows::core::{s, w, Interface, Result, PCSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectComposition::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Gdi::*;

/// How far the camera looks down, radians. The screen is a floor seen from here.
pub const PITCH: f32 = 0.50;
pub fn cam() -> (f32, f32) {
    (PITCH.sin(), PITCH.cos())
}

static LEVI: &[u8] = include_bytes!("../assets/levi.pack");
static TOYS: &[u8] = include_bytes!("../assets/toys.pack");
static SHADERS: [&[u8]; 4] = [
    include_bytes!(concat!(env!("OUT_DIR"), "/vs.cso")),
    include_bytes!(concat!(env!("OUT_DIR"), "/ps.cso")),
    include_bytes!(concat!(env!("OUT_DIR"), "/qvs.cso")),
    include_bytes!(concat!(env!("OUT_DIR"), "/qps.cso")),
];

#[derive(Clone, Copy)]
struct Entry {
    data: &'static [u8],
    verts: usize,
    nv: usize,
    ni: usize,
    lo: Vec3,
    hi: Vec3,
}

/// Where every mesh sits in the packs built by art/*.py.
pub struct Library(HashMap<&'static str, Entry>);

impl Library {
    pub fn new() -> Library {
        let mut map = HashMap::new();
        // art tools can try out a freshly built pack without recompiling
        let from_disk = |var: &str, built_in: &'static [u8]| -> &'static [u8] {
            match std::env::var_os(var).and_then(|p| std::fs::read(p).ok()) {
                Some(d) => Box::leak(d.into_boxed_slice()),
                None => built_in,
            }
        };
        for data in [from_disk("LEVI_PACK", LEVI), from_disk("LEVI_TOYS", TOYS)] {
            let u32_at = |p: usize| u32::from_le_bytes(data[p..p + 4].try_into().unwrap()) as usize;
            let mut p = 8;
            for _ in 0..u32_at(4) {
                let n = u16::from_le_bytes([data[p], data[p + 1]]) as usize;
                let name = std::str::from_utf8(&data[p + 2..p + 2 + n]).unwrap();
                p += 2 + n;
                let (nv, ni) = (u32_at(p), u32_at(p + 4));
                p += 8;
                let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
                for i in 0..nv {
                    let f = |k: usize| f32::from_le_bytes(data[p + i * 32 + k * 4..p + i * 32 + k * 4 + 4].try_into().unwrap());
                    let v = Vec3::new(f(0), f(1), f(2));
                    lo = lo.min(v);
                    hi = hi.max(v);
                }
                map.insert(name, Entry { data, verts: p, nv, ni, lo, hi });
                p += nv * 32 + ni * 2;
            }
        }
        Library(map)
    }
    pub fn bounds(&self, name: &str) -> (Vec3, Vec3) {
        self.0.get(name).map_or((Vec3::ZERO, Vec3::ZERO), |e| (e.lo, e.hi))
    }
    pub fn has(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }
}

struct Mesh {
    vb: ID3D11Buffer,
    ib: ID3D11Buffer,
    n: u32,
}

#[derive(Clone)]
pub struct Draw {
    pub mesh: &'static str,
    pub model: Mat4,
    pub tint: [f32; 3],
    pub alpha: f32,
    /// drawn with Levi's skeleton
    pub skinned: bool,
    /// layers of fur
    pub shells: u32,
    /// something snug over his body
    pub coat: bool,
    pub wet: f32,
}

impl Draw {
    pub fn new(mesh: &'static str, model: Mat4) -> Draw {
        Draw { mesh, model, tint: [1.0; 3], alpha: 1.0, skinned: false, shells: 0, coat: false, wet: 0.0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct QuadV {
    p: [f32; 2],
    uv: [f32; 2],
    c: [f32; 4],
    k: [f32; 2],
}

/// Flat shapes the pixel shader draws (see qps in shader.hlsl).
#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u8)]
pub enum Q {
    Shadow = 0,
    Picture = 1,
    Heart = 2,
    Sparkle = 3,
    Bubble = 4,
    Dot = 5,
    Box = 6,
    Glow = 7,
    Zed = 8,
    Close = 9,
    Pin = 10,
    Coin = 11,
    Text = 12,
    Card = 13,
    Drop = 14,
}

#[derive(Clone, Copy)]
pub struct Quad {
    pub kind: Q,
    /// centre and half size, pixels on the desktop
    pub c: Vec2,
    pub h: Vec2,
    pub rot: f32,
    pub col: [f32; 4],
    pub uv: [f32; 4],
    /// which picture (index into the renderer's textures) for Picture
    pub tex: usize,
}

impl Quad {
    pub fn new(kind: Q, c: Vec2, h: Vec2, col: [f32; 4]) -> Quad {
        Quad { kind, c, h, rot: 0.0, col, uv: [0.0, 0.0, 1.0, 1.0], tex: 0 }
    }
    pub fn rot(mut self, r: f32) -> Quad {
        self.rot = r;
        self
    }
}

#[derive(Default)]
pub struct Scene {
    /// under everything solid
    pub under: Vec<Quad>,
    pub draws: Vec<Draw>,
    pub over: Vec<Quad>,
}

impl Scene {
    pub fn clear(&mut self) {
        self.under.clear();
        self.draws.clear();
        self.over.clear();
    }
}

#[repr(C)]
struct FrameCb {
    vp: Mat4,
    view: [f32; 4],
    info: [f32; 4],
}
#[repr(C)]
struct ObjCb {
    model: Mat4,
    tint: [f32; 4],
    opt: [f32; 4],
}

struct Target {
    w: u32,
    h: u32,
    color: ID3D11Texture2D,
    rtv: ID3D11RenderTargetView,
    dsv: ID3D11DepthStencilView,
    flat: ID3D11Texture2D,
}

pub struct Renderer {
    pub dev: ID3D11Device,
    ctx: ID3D11DeviceContext,
    pub lib: Library,
    meshes: HashMap<&'static str, Mesh>,
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
    qvs: ID3D11VertexShader,
    qps: ID3D11PixelShader,
    layout: ID3D11InputLayout,
    qlayout: ID3D11InputLayout,
    cbs: [ID3D11Buffer; 3],
    qvb: ID3D11Buffer,
    blend: ID3D11BlendState,
    raster: ID3D11RasterizerState,
    depth_on: ID3D11DepthStencilState,
    depth_off: ID3D11DepthStencilState,
    target: Option<Target>,
    font: ID3D11ShaderResourceView,
    glyphs: HashMap<char, (f32, f32, f32)>,
    pub textures: Vec<Option<ID3D11ShaderResourceView>>,
    samples: u32,
}

const QUADS: usize = 512;
const FONT_H: i32 = 48;

impl Renderer {
    pub fn new() -> Result<Renderer> {
        unsafe {
            let (mut dev, mut ctx) = (None, None);
            let mut made = Err(windows::core::Error::empty());
            for kind in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] {
                made = D3D11CreateDevice(None, kind, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_SINGLETHREADED, None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx));
                if made.is_ok() {
                    break;
                }
            }
            made?;
            let (dev, ctx) = (dev.unwrap(), ctx.unwrap());
            let (mut vs, mut ps, mut qvs, mut qps) = (None, None, None, None);
            dev.CreateVertexShader(SHADERS[0], None, Some(&mut vs))?;
            dev.CreatePixelShader(SHADERS[1], None, Some(&mut ps))?;
            dev.CreateVertexShader(SHADERS[2], None, Some(&mut qvs))?;
            dev.CreatePixelShader(SHADERS[3], None, Some(&mut qps))?;
            let el = |name: PCSTR, format, off| D3D11_INPUT_ELEMENT_DESC { SemanticName: name, SemanticIndex: 0, Format: format, InputSlot: 0, AlignedByteOffset: off, InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA, InstanceDataStepRate: 0 };
            let (mut layout, mut qlayout) = (None, None);
            dev.CreateInputLayout(
                &[
                    el(s!("POSITION"), DXGI_FORMAT_R32G32B32_FLOAT, 0),
                    el(s!("NORMAL"), DXGI_FORMAT_R8G8B8A8_SNORM, 12),
                    el(s!("COLOR"), DXGI_FORMAT_R8G8B8A8_UNORM, 16),
                    el(s!("MATERIAL"), DXGI_FORMAT_R8G8B8A8_UNORM, 20),
                    el(s!("BONES"), DXGI_FORMAT_R8G8B8A8_UINT, 24),
                    el(s!("WEIGHTS"), DXGI_FORMAT_R8G8B8A8_UNORM, 28),
                ],
                SHADERS[0],
                Some(&mut layout),
            )?;
            dev.CreateInputLayout(
                &[
                    el(s!("POSITION"), DXGI_FORMAT_R32G32_FLOAT, 0),
                    el(s!("TEXCOORD"), DXGI_FORMAT_R32G32_FLOAT, 8),
                    el(s!("COLOR"), DXGI_FORMAT_R32G32B32A32_FLOAT, 16),
                    el(s!("KIND"), DXGI_FORMAT_R32G32_FLOAT, 32),
                ],
                SHADERS[2],
                Some(&mut qlayout),
            )?;
            let dynamic = |size: usize, bind: D3D11_BIND_FLAG| -> Result<ID3D11Buffer> {
                let mut b = None;
                dev.CreateBuffer(&D3D11_BUFFER_DESC { ByteWidth: size as u32, Usage: D3D11_USAGE_DYNAMIC, BindFlags: bind.0 as u32, CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32, ..Default::default() }, None, Some(&mut b))?;
                Ok(b.unwrap())
            };
            let cbs = [
                dynamic(std::mem::size_of::<FrameCb>(), D3D11_BIND_CONSTANT_BUFFER)?,
                dynamic(std::mem::size_of::<ObjCb>(), D3D11_BIND_CONSTANT_BUFFER)?,
                dynamic(120 * 16, D3D11_BIND_CONSTANT_BUFFER)?,
            ];
            let qvb = dynamic(QUADS * 6 * std::mem::size_of::<QuadV>(), D3D11_BIND_VERTEX_BUFFER)?;
            let mut blend = None;
            let mut bd = D3D11_BLEND_DESC::default();
            bd.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: true.into(),
                SrcBlend: D3D11_BLEND_ONE,
                DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOp: D3D11_BLEND_OP_ADD,
                SrcBlendAlpha: D3D11_BLEND_ONE,
                DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
            };
            dev.CreateBlendState(&bd, Some(&mut blend))?;
            let mut raster = None;
            dev.CreateRasterizerState(&D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, DepthClipEnable: false.into(), MultisampleEnable: true.into(), ..Default::default() }, Some(&mut raster))?;
            let depth = |on: bool| -> Result<ID3D11DepthStencilState> {
                let mut d = None;
                dev.CreateDepthStencilState(&D3D11_DEPTH_STENCIL_DESC { DepthEnable: on.into(), DepthWriteMask: D3D11_DEPTH_WRITE_MASK_ALL, DepthFunc: D3D11_COMPARISON_LESS_EQUAL, ..Default::default() }, Some(&mut d))?;
                Ok(d.unwrap())
            };
            let (depth_on, depth_off) = (depth(true)?, depth(false)?);
            let mut sampler = None;
            dev.CreateSamplerState(&D3D11_SAMPLER_DESC { Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR, AddressU: D3D11_TEXTURE_ADDRESS_CLAMP, AddressV: D3D11_TEXTURE_ADDRESS_CLAMP, AddressW: D3D11_TEXTURE_ADDRESS_CLAMP, MaxLOD: f32::MAX, ..Default::default() }, Some(&mut sampler))?;
            ctx.PSSetSamplers(0, Some(&[sampler]));
            let samples = if dev.CheckMultisampleQualityLevels(DXGI_FORMAT_B8G8R8A8_UNORM, 4).unwrap_or(0) > 0 { 4 } else { 1 };
            let (font, glyphs) = font_atlas(&dev)?;
            Ok(Renderer { lib: Library::new(), meshes: HashMap::new(), vs: vs.unwrap(), ps: ps.unwrap(), qvs: qvs.unwrap(), qps: qps.unwrap(), layout: layout.unwrap(), qlayout: qlayout.unwrap(), cbs, qvb, blend: blend.unwrap(), raster: raster.unwrap(), depth_on, depth_off, target: None, font, glyphs, textures: Vec::new(), samples, dev, ctx })
        }
    }

    pub fn lost(&self) -> bool {
        unsafe { self.dev.GetDeviceRemovedReason().is_err() }
    }

    fn mesh(&mut self, name: &'static str) -> Option<()> {
        if self.meshes.contains_key(name) {
            return Some(());
        }
        let e = *self.lib.0.get(name)?;
        let buf = |bytes: &[u8], bind: D3D11_BIND_FLAG| unsafe {
            let mut b = None;
            self.dev.CreateBuffer(&D3D11_BUFFER_DESC { ByteWidth: bytes.len() as u32, Usage: D3D11_USAGE_IMMUTABLE, BindFlags: bind.0 as u32, ..Default::default() }, Some(&D3D11_SUBRESOURCE_DATA { pSysMem: bytes.as_ptr() as _, ..Default::default() }), Some(&mut b)).ok()?;
            b
        };
        let ibase = e.verts + e.nv * 32;
        let m = Mesh { vb: buf(&e.data[e.verts..ibase], D3D11_BIND_VERTEX_BUFFER)?, ib: buf(&e.data[ibase..ibase + e.ni * 2], D3D11_BIND_INDEX_BUFFER)?, n: e.ni as u32 };
        self.meshes.insert(name, m);
        Some(())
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
        unsafe {
            let mk = |format, samples, bind: D3D11_BIND_FLAG| -> Result<ID3D11Texture2D> {
                let mut t = None;
                self.dev.CreateTexture2D(&D3D11_TEXTURE2D_DESC { Width: w, Height: h, MipLevels: 1, ArraySize: 1, Format: format, SampleDesc: DXGI_SAMPLE_DESC { Count: samples, Quality: 0 }, Usage: D3D11_USAGE_DEFAULT, BindFlags: bind.0 as u32, ..Default::default() }, None, Some(&mut t))?;
                Ok(t.unwrap())
            };
            let color = mk(DXGI_FORMAT_B8G8R8A8_UNORM, self.samples, D3D11_BIND_RENDER_TARGET)?;
            let depth = mk(DXGI_FORMAT_D16_UNORM, self.samples, D3D11_BIND_DEPTH_STENCIL)?;
            let flat = mk(DXGI_FORMAT_B8G8R8A8_UNORM, 1, D3D11_BIND_RENDER_TARGET)?;
            let (mut rtv, mut dsv) = (None, None);
            self.dev.CreateRenderTargetView(&color, None, Some(&mut rtv))?;
            self.dev.CreateDepthStencilView(&depth, None, Some(&mut dsv))?;
            self.target = Some(Target { w, h, color, rtv: rtv.unwrap(), dsv: dsv.unwrap(), flat });
        }
        Ok(())
    }

    fn fill<T>(&self, b: &ID3D11Buffer, data: &[T]) {
        unsafe {
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            if self.ctx.Map(b, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut m)).is_ok() {
                std::ptr::copy_nonoverlapping(data.as_ptr() as *const u8, m.pData as *mut u8, std::mem::size_of_val(data));
                self.ctx.Unmap(b, 0);
            }
        }
    }

    /// Draw a scene. `rect` is the piece of desktop (pixels) being drawn, `ppu` pixels per world unit.
    pub fn draw(&mut self, rect: RECT, ppu: f32, scene: &Scene, bones: &[Mat4]) -> Result<()> {
        let (w, h) = ((rect.right - rect.left).max(1) as u32, (rect.bottom - rect.top).max(1) as u32);
        self.ensure(w, h)?;
        for d in &scene.draws {
            self.mesh(d.mesh);
        }
        let (sp, cp) = cam();
        // world -> pixels on the desktop -> this rect -> clip space; nearer things get smaller z
        let (cx, cy) = (rect.left as f32, rect.top as f32);
        let depth_mid = (cy + h as f32 * 0.5) / ppu / sp; // roughly the middle of what's in view
        let near = 24.0;
        let kx = 2.0 / w as f32;
        let ky = 2.0 / h as f32;
        let vp = Mat4::from_cols_array(&[
            ppu * kx, 0.0, 0.0, 0.0, //
            0.0, ppu * cp * ky, -sp / near, 0.0, //
            0.0, -ppu * sp * ky, -cp / near, 0.0, //
            -cx * kx - 1.0, cy * ky + 1.0, 0.5 + cp * depth_mid / near, 1.0,
        ]);
        unsafe {
            let t = self.target.as_ref().unwrap();
            let c = &self.ctx;
            c.OMSetRenderTargets(Some(&[Some(t.rtv.clone())]), &t.dsv);
            c.ClearRenderTargetView(&t.rtv, &[0.0; 4]);
            c.ClearDepthStencilView(&t.dsv, D3D11_CLEAR_DEPTH.0 as u32, 1.0, 0);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT { TopLeftX: 0.0, TopLeftY: 0.0, Width: w as f32, Height: h as f32, MinDepth: 0.0, MaxDepth: 1.0 }]));
            c.RSSetState(&self.raster);
            c.OMSetBlendState(&self.blend, None, u32::MAX);
            c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            self.fill(&self.cbs[0], &[FrameCb { vp, view: [0.0, sp, cp, 0.0], info: [ppu, 0.0, 2.0 / w as f32, 2.0 / h as f32] }]);
            let cbs: Vec<_> = self.cbs.iter().map(|b| Some(b.clone())).collect();
            c.VSSetConstantBuffers(0, Some(&cbs));
            c.PSSetConstantBuffers(0, Some(&cbs));
        }
        self.quads(rect, &scene.under);
        if !bones.is_empty() {
            let mut rows = [[0f32; 4]; 120];
            for (i, m) in bones.iter().enumerate().take(40) {
                let t = m.transpose().to_cols_array_2d();
                rows[i * 3..i * 3 + 3].copy_from_slice(&t[..3]);
            }
            self.fill(&self.cbs[2], &rows);
        }
        unsafe {
            let c = &self.ctx;
            c.IASetInputLayout(&self.layout);
            c.VSSetShader(&self.vs, None);
            c.PSSetShader(&self.ps, None);
            c.OMSetDepthStencilState(&self.depth_on, 0);
            for d in &scene.draws {
                let Some(m) = self.meshes.get(d.mesh) else { continue };
                self.fill(&self.cbs[1], &[ObjCb { model: d.model, tint: [d.tint[0], d.tint[1], d.tint[2], !d.coat as u8 as f32], opt: [d.skinned as u8 as f32, d.shells as f32, d.alpha, d.wet] }]);
                c.IASetVertexBuffers(0, 1, Some(&Some(m.vb.clone())), Some(&32), Some(&0));
                c.IASetIndexBuffer(&m.ib, DXGI_FORMAT_R16_UINT, 0);
                c.DrawIndexedInstanced(m.n, d.shells + 1, 0, 0, 0);
            }
        }
        self.quads(rect, &scene.over);
        unsafe {
            let t = self.target.as_ref().unwrap();
            if self.samples > 1 {
                self.ctx.ResolveSubresource(&t.flat, 0, &t.color, 0, DXGI_FORMAT_B8G8R8A8_UNORM);
            } else {
                self.ctx.CopyResource(&t.flat, &t.color);
            }
        }
        Ok(())
    }

    fn quads(&self, rect: RECT, quads: &[Quad]) {
        if quads.is_empty() {
            return;
        }
        let mut v: Vec<QuadV> = Vec::with_capacity(quads.len() * 6);
        for q in quads.iter().take(QUADS) {
            let (s, c) = q.rot.sin_cos();
            let at = |sx: f32, sy: f32| {
                let (x, y) = (sx * q.h.x, sy * q.h.y);
                QuadV {
                    p: [q.c.x + x * c - y * s - rect.left as f32, q.c.y + x * s + y * c - rect.top as f32],
                    uv: [if sx < 0.0 { q.uv[0] } else { q.uv[2] }, if sy < 0.0 { q.uv[1] } else { q.uv[3] }],
                    c: q.col,
                    k: [q.kind as u8 as f32, q.h.x / q.h.y.max(1e-3)],
                }
            };
            let (a, b, d, e) = (at(-1.0, -1.0), at(1.0, -1.0), at(-1.0, 1.0), at(1.0, 1.0));
            v.extend([a, b, d, d, b, e]);
        }
        self.fill(&self.qvb, &v);
        unsafe {
            let c = &self.ctx;
            c.IASetInputLayout(&self.qlayout);
            c.VSSetShader(&self.qvs, None);
            c.PSSetShader(&self.qps, None);
            c.OMSetDepthStencilState(&self.depth_off, 0);
            c.IASetVertexBuffers(0, 1, Some(&Some(self.qvb.clone())), Some(&(std::mem::size_of::<QuadV>() as u32)), Some(&0));
            // one draw per run of quads that share a texture
            let tex_of = |q: &Quad| match q.kind {
                Q::Picture => 1 + q.tex,
                _ => 0,
            };
            let n = quads.len().min(QUADS);
            let mut i = 0;
            while i < n {
                let t = tex_of(&quads[i]);
                let mut j = i;
                while j < n && tex_of(&quads[j]) == t {
                    j += 1;
                }
                let srv = if t == 0 { Some(self.font.clone()) } else { self.textures.get(t - 1).cloned().flatten() };
                if srv.is_some() {
                    c.PSSetShaderResources(0, Some(&[srv]));
                    c.Draw(((j - i) * 6) as u32, (i * 6) as u32);
                }
                i = j;
            }
        }
    }

    /// Letters as quads, centred on `at`. `size` is the text height in pixels.
    pub fn text(&self, s: &str, at: Vec2, size: f32, col: [f32; 4]) -> Vec<Quad> {
        let k = size / FONT_H as f32;
        let aw = self.glyphs.get(&'\0').map_or(1.0, |g| g.0);
        let width: f32 = s.chars().filter_map(|c| self.glyphs.get(&c)).map(|g| g.1 * k).sum();
        let mut x = at.x - width / 2.0;
        let mut out = Vec::new();
        for g in s.chars().filter_map(|c| self.glyphs.get(&c)) {
            let w = g.1 * k;
            let mut q = Quad::new(Q::Text, Vec2::new(x + w / 2.0, at.y), Vec2::new(w / 2.0, size / 2.0), col);
            q.uv = [g.0 / aw, 0.0, (g.0 + g.1) / aw, 1.0];
            out.push(q);
            x += w;
        }
        out
    }

    /// Keep a picture (straight RGBA) on the GPU; returns its slot.
    pub fn add_texture(&mut self, w: u32, h: u32, rgba: &[u8]) -> Option<usize> {
        unsafe {
            // full mip chain, so photos stay smooth when small
            let mut t = None;
            self.dev.CreateTexture2D(&D3D11_TEXTURE2D_DESC { Width: w, Height: h, MipLevels: 0, ArraySize: 1, Format: DXGI_FORMAT_R8G8B8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_DEFAULT, BindFlags: (D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0) as u32, MiscFlags: D3D11_RESOURCE_MISC_GENERATE_MIPS.0 as u32, ..Default::default() }, None, Some(&mut t)).ok()?;
            let t = t?;
            self.ctx.UpdateSubresource(&t, 0, None, rgba.as_ptr() as _, w * 4, 0);
            let mut srv = None;
            self.dev.CreateShaderResourceView(&t, None, Some(&mut srv)).ok()?;
            self.ctx.GenerateMips(srv.as_ref()?);
            let slot = self.textures.iter().position(|t| t.is_none()).unwrap_or(self.textures.len());
            if slot == self.textures.len() {
                self.textures.push(srv);
            } else {
                self.textures[slot] = srv;
            }
            Some(slot)
        }
    }

    pub fn drop_texture(&mut self, slot: usize) {
        if let Some(t) = self.textures.get_mut(slot) {
            *t = None;
        }
    }

    /// What was just drawn, as straight-alpha RGBA (thumbnails, photo mode, tests).
    pub fn read(&self, w: u32, h: u32) -> Vec<u8> {
        unsafe {
            let t = self.target.as_ref().unwrap();
            let mut st = None;
            let _ = self.dev.CreateTexture2D(&D3D11_TEXTURE2D_DESC { Width: t.w, Height: t.h, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_STAGING, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..Default::default() }, None, Some(&mut st));
            let Some(st) = st else { return vec![0; (w * h * 4) as usize] };
            self.ctx.CopyResource(&st, &t.flat);
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            let mut out = vec![0u8; (w * h * 4) as usize];
            if self.ctx.Map(&st, 0, D3D11_MAP_READ, 0, Some(&mut m)).is_ok() {
                for y in 0..h as usize {
                    let row = std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), w as usize * 4);
                    for x in 0..w as usize {
                        let (b, g, r, a) = (row[x * 4], row[x * 4 + 1], row[x * 4 + 2], row[x * 4 + 3]);
                        let un = |c: u8| if a == 0 { 0 } else { (c as u32 * 255 / a as u32).min(255) as u8 };
                        out[(y * w as usize + x) * 4..][..4].copy_from_slice(&[un(r), un(g), un(b), a]);
                    }
                }
                self.ctx.Unmap(&st, 0);
            }
            out
        }
    }
}

/// White letters on black in one strip, drawn once by GDI: enough for "+5" and "Good boy!".
fn font_atlas(dev: &ID3D11Device) -> Result<(ID3D11ShaderResourceView, HashMap<char, (f32, f32, f32)>)> {
    unsafe {
        let dc = CreateCompatibleDC(None);
        let font = CreateFontW(FONT_H - 6, 0, 0, 0, 800, 0, 0, 0, 1, 0, 0, 4, 0, w!("Segoe UI"));
        let old = SelectObject(dc, font);
        let chars: Vec<char> = (' '..='~').collect();
        let mut at = Vec::new();
        let mut x = 0i32;
        for &c in &chars {
            let mut s = SIZE::default();
            let _ = GetTextExtentPoint32W(dc, &[c as u16], &mut s);
            at.push((x, s.cx));
            x += s.cx + 4;
        }
        let bmi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: x, biHeight: -FONT_H, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        let bmp = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0)?;
        let oldb = SelectObject(dc, bmp);
        SetTextColor(dc, COLORREF(0xFFFFFF));
        SetBkColor(dc, COLORREF(0));
        for (&c, &(px, _)) in chars.iter().zip(&at) {
            let _ = TextOutW(dc, px, 0, &[c as u16]);
        }
        let _ = GdiFlush();
        let (mut t, mut srv) = (None, None);
        dev.CreateTexture2D(&D3D11_TEXTURE2D_DESC { Width: x as u32, Height: FONT_H as u32, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_IMMUTABLE, BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32, ..Default::default() }, Some(&D3D11_SUBRESOURCE_DATA { pSysMem: bits, SysMemPitch: x as u32 * 4, SysMemSlicePitch: 0 }), Some(&mut t))?;
        dev.CreateShaderResourceView(&t.unwrap(), None, Some(&mut srv))?;
        SelectObject(dc, oldb);
        SelectObject(dc, old);
        let _ = DeleteObject(bmp);
        let _ = DeleteObject(font);
        let _ = DeleteDC(dc);
        let mut map: HashMap<char, (f32, f32, f32)> = chars.iter().zip(&at).map(|(&c, &(px, w))| (c, (px as f32, w as f32, 0.0))).collect();
        map.insert('\0', (x as f32, 0.0, 0.0));
        Ok((srv.unwrap(), map))
    }
}

// ---- on the desktop --------------------------------------------------------------------------

/// The overlay window's composition tree.
pub struct Stage {
    dcomp: IDCompositionDevice,
    _target: IDCompositionTarget,
    root: IDCompositionVisual,
    dirty: bool,
}

/// One small moving picture on the desktop.
pub struct Sprite {
    visual: IDCompositionVisual,
    surface: Option<IDCompositionSurface>,
    cap: (u32, u32),
    at: (i32, i32),
    shown: bool,
}

impl Stage {
    pub fn new(r: &Renderer, hwnd: HWND) -> Result<Stage> {
        unsafe {
            let dxgi: IDXGIDevice = r.dev.cast()?;
            let dcomp: IDCompositionDevice = DCompositionCreateDevice(&dxgi)?;
            let target = dcomp.CreateTargetForHwnd(hwnd, true)?;
            let root = dcomp.CreateVisual()?;
            target.SetRoot(&root)?;
            dcomp.Commit()?;
            Ok(Stage { dcomp, _target: target, root, dirty: false })
        }
    }

    pub fn sprite(&self) -> Result<Sprite> {
        unsafe { Ok(Sprite { visual: self.dcomp.CreateVisual()?, surface: None, cap: (0, 0), at: (i32::MIN, 0), shown: false }) }
    }

    /// Put these on screen, back to front, and nothing else.
    pub fn arrange(&mut self, order: &mut [&mut Sprite]) {
        unsafe {
            let _ = self.root.RemoveAllVisuals();
            for s in order.iter_mut() {
                let _ = self.root.AddVisual(&s.visual, false, None);
                s.shown = true;
            }
        }
        self.dirty = true;
    }

    /// Copy what the renderer just drew into a sprite. `at` is relative to the overlay window.
    pub fn put(&mut self, r: &Renderer, s: &mut Sprite, at: (i32, i32), size: (u32, u32)) -> Result<()> {
        let t = r.target.as_ref().unwrap();
        unsafe {
            if s.cap.0 < size.0 || s.cap.1 < size.1 || s.surface.is_none() || s.cap.0 > t.w || s.cap.1 > t.h || s.cap.0 * s.cap.1 > size.0 * size.1 * 4 + 128 * 128 {
                let cap = (size.0.div_ceil(32) * 32, size.1.div_ceil(32) * 32);
                let sf = self.dcomp.CreateSurface(cap.0, cap.1, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_ALPHA_MODE_PREMULTIPLIED)?;
                s.visual.SetContent(&sf)?;
                s.surface = Some(sf);
                s.cap = cap;
            }
            let sf = s.surface.as_ref().unwrap();
            // the surface may be a little bigger than the picture: the target is clear out there
            let mut off = POINT::default();
            let tex: ID3D11Texture2D = sf.BeginDraw(None, &mut off)?;
            let (cw, ch) = (s.cap.0.min(t.w), s.cap.1.min(t.h));
            r.ctx.CopySubresourceRegion(&tex, 0, off.x as u32, off.y as u32, 0, &t.flat, 0, Some(&D3D11_BOX { left: 0, top: 0, front: 0, right: cw, bottom: ch, back: 1 }));
            sf.EndDraw()?;
        }
        self.place(s, at);
        self.dirty = true;
        Ok(())
    }

    pub fn place(&mut self, s: &mut Sprite, at: (i32, i32)) {
        if s.at != at {
            unsafe {
                let _ = s.visual.SetOffsetX2(at.0 as f32);
                let _ = s.visual.SetOffsetY2(at.1 as f32);
            }
            s.at = at;
            self.dirty = true;
        }
    }

    /// Show only part of a sprite (hiding behind a window), in sprite pixels.
    pub fn clip(&mut self, s: &Sprite, r: Option<(f32, f32, f32, f32)>) {
        use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
        let (l, t, rr, b) = r.unwrap_or((-1e5, -1e5, 1e5, 1e5));
        unsafe {
            let _ = s.visual.SetClip2(&D2D_RECT_F { left: l, top: t, right: rr, bottom: b });
        }
        self.dirty = true;
    }

    pub fn commit(&mut self) -> Result<()> {
        if std::mem::take(&mut self.dirty) {
            unsafe { self.dcomp.Commit()? }
        }
        Ok(())
    }
}
