//! The 3D renderer. One Direct3D 11 device draws a small scene (Levi, a toy, a photo)
//! into a shared multisampled target, which is copied into that thing's own
//! DirectComposition surface. Pixels and position land in the same commit, so nothing
//! jitters, and the empty part of the screen never costs anything.

use crate::render::*;
use glam::Mat4;
use std::collections::HashMap;
use windows::core::{s, w, Interface, PCSTR};
pub use windows::core::Result;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectComposition::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Gdi::*;

static SHADERS: [&[u8]; 4] = [
    include_bytes!(concat!(env!("OUT_DIR"), "/vs.cso")),
    include_bytes!(concat!(env!("OUT_DIR"), "/ps.cso")),
    include_bytes!(concat!(env!("OUT_DIR"), "/qvs.cso")),
    include_bytes!(concat!(env!("OUT_DIR"), "/qps.cso")),
];


struct Mesh {
    vb: ID3D11Buffer,
    ib: ID3D11Buffer,
    n: u32,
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
    lvb: Option<(ID3D11Buffer, usize)>,
    blend: ID3D11BlendState,
    raster: ID3D11RasterizerState,
    depth_on: ID3D11DepthStencilState,
    depth_off: ID3D11DepthStencilState,
    target: Option<Target>,
    font: ID3D11ShaderResourceView,
    pub glyphs: Glyphs,
    pub textures: Vec<Option<ID3D11ShaderResourceView>>,
    samples: u32,
}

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
                dynamic(168 * 16, D3D11_BIND_CONSTANT_BUFFER)?,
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
            Ok(Renderer { lib: Library::new(), meshes: HashMap::new(), vs: vs.unwrap(), ps: ps.unwrap(), qvs: qvs.unwrap(), qps: qps.unwrap(), layout: layout.unwrap(), qlayout: qlayout.unwrap(), cbs, qvb, lvb: None, blend: blend.unwrap(), raster: raster.unwrap(), depth_on, depth_off, target: None, font, glyphs, textures: Vec::new(), samples, dev, ctx })
        }
    }

    pub fn lost(&self) -> bool {
        unsafe { self.dev.GetDeviceRemovedReason().is_err() }
    }

    fn mesh(&mut self, name: &'static str) -> Option<()> {
        if self.meshes.contains_key(name) {
            return Some(());
        }
        let (verts, tris) = self.lib.bytes(name)?;
        let buf = |bytes: &[u8], bind: D3D11_BIND_FLAG| unsafe {
            let mut b = None;
            self.dev.CreateBuffer(&D3D11_BUFFER_DESC { ByteWidth: bytes.len() as u32, Usage: D3D11_USAGE_IMMUTABLE, BindFlags: bind.0 as u32, ..Default::default() }, Some(&D3D11_SUBRESOURCE_DATA { pSysMem: bytes.as_ptr() as _, ..Default::default() }), Some(&mut b)).ok()?;
            b
        };
        let m = Mesh { vb: buf(&verts, D3D11_BIND_VERTEX_BUFFER)?, ib: buf(tris, D3D11_BIND_INDEX_BUFFER)?, n: tris.len() as u32 / 2 };
        self.meshes.insert(name, m);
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
        self.lvb = None;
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
        if self.lib.dress(&scene.draws) {
            self.meshes.remove("levi");
        }
        for d in &scene.draws {
            self.mesh(d.mesh);
        }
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
            self.fill(&self.cbs[0], &[FrameCb::new(rect, ppu)]);
            let cbs: Vec<_> = self.cbs.iter().map(|b| Some(b.clone())).collect();
            c.VSSetConstantBuffers(0, Some(&cbs));
            c.PSSetConstantBuffers(0, Some(&cbs));
        }
        self.quads(rect, &scene.under);
        self.loose(&scene.loose, scene.loose_tex)?;
        if !bones.is_empty() {
            let rows = bone_rows(bones);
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
                self.fill(&self.cbs[1], &[ObjCb::new(d)]);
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

    fn loose(&mut self, v: &[QuadV], tex: usize) -> Result<()> {
        if v.is_empty() {
            return Ok(());
        }
        // room for the biggest so far; `trim` lets go of it
        if self.lvb.as_ref().map_or(0, |b| b.1) < v.len() {
            let n = v.len().next_multiple_of(6000);
            let mut b = None;
            unsafe { self.dev.CreateBuffer(&D3D11_BUFFER_DESC { ByteWidth: (n * std::mem::size_of::<QuadV>()) as u32, Usage: D3D11_USAGE_DYNAMIC, BindFlags: D3D11_BIND_VERTEX_BUFFER.0 as u32, CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32, ..Default::default() }, None, Some(&mut b))? };
            self.lvb = b.map(|b| (b, n));
        }
        let (Some((b, _)), Some(srv)) = (&self.lvb, self.textures.get(tex).cloned().flatten()) else { return Ok(()) };
        self.fill(b, v);
        unsafe {
            let c = &self.ctx;
            c.IASetInputLayout(&self.qlayout);
            c.VSSetShader(&self.qvs, None);
            c.PSSetShader(&self.qps, None);
            c.OMSetDepthStencilState(&self.depth_off, 0);
            c.IASetVertexBuffers(0, 1, Some(&Some(b.clone())), Some(&(std::mem::size_of::<QuadV>() as u32)), Some(&0));
            c.PSSetShaderResources(0, Some(&[Some(srv)]));
            c.Draw(v.len() as u32, 0);
        }
        Ok(())
    }

    fn quads(&self, rect: RECT, quads: &[Quad]) {
        if quads.is_empty() {
            return;
        }
        let v = quad_verts(rect, quads);
        self.fill(&self.qvb, &v);
        unsafe {
            let c = &self.ctx;
            c.IASetInputLayout(&self.qlayout);
            c.VSSetShader(&self.qvs, None);
            c.PSSetShader(&self.qps, None);
            c.OMSetDepthStencilState(&self.depth_off, 0);
            c.IASetVertexBuffers(0, 1, Some(&Some(self.qvb.clone())), Some(&(std::mem::size_of::<QuadV>() as u32)), Some(&0));
            // one draw per run of quads that share a texture
            for (t, i, j) in quad_runs(quads) {
                let srv = if t == 0 { Some(self.font.clone()) } else { self.textures.get(t - 1).cloned().flatten() };
                if srv.is_some() {
                    c.PSSetShaderResources(0, Some(&[srv]));
                    c.Draw(((j - i) * 6) as u32, (i * 6) as u32);
                }
            }
        }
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
fn font_atlas(dev: &ID3D11Device) -> Result<(ID3D11ShaderResourceView, Glyphs)> {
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
        let first = std::slice::from_raw_parts(bits as *const u8, (x * FONT_H * 4) as usize).to_vec();
        let mips = crate::render::halved(first, x as usize, FONT_H as usize, 4);
        let data: Vec<D3D11_SUBRESOURCE_DATA> = mips.iter().map(|m| D3D11_SUBRESOURCE_DATA { pSysMem: m.1.as_ptr() as *const _, SysMemPitch: m.0 as u32 * 4, SysMemSlicePitch: 0 }).collect();
        dev.CreateTexture2D(&D3D11_TEXTURE2D_DESC { Width: x as u32, Height: FONT_H as u32, MipLevels: data.len() as u32, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_IMMUTABLE, BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32, ..Default::default() }, Some(data.as_ptr()), Some(&mut t))?;
        dev.CreateShaderResourceView(&t.unwrap(), None, Some(&mut srv))?;
        SelectObject(dc, oldb);
        SelectObject(dc, old);
        let _ = DeleteObject(bmp);
        let _ = DeleteObject(font);
        let _ = DeleteDC(dc);
        let mut map: Glyphs = chars.iter().zip(&at).map(|(&c, &(px, w))| (c, (px as f32, w as f32))).collect();
        map.insert('\0', (x as f32, 0.0));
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
    pub fn new(r: &Renderer, on: &super::Windows) -> Result<Stage> {
        unsafe {
            let dxgi: IDXGIDevice = r.dev.cast()?;
            let dcomp: IDCompositionDevice = DCompositionCreateDevice(&dxgi)?;
            let target = dcomp.CreateTargetForHwnd(on.overlay, true)?;
            let root = dcomp.CreateVisual()?;
            target.SetRoot(&root)?;
            dcomp.Commit()?;
            Ok(Stage { dcomp, _target: target, root, dirty: false })
        }
    }

    /// The screens changed; one window covers them all here, so there's nothing to do.
    pub fn refit(&mut self, _: &super::Windows) {}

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
    pub fn clip(&mut self, s: &mut Sprite, r: Option<(f32, f32, f32, f32)>) {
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
