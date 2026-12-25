//! Offscreen pictures for art/rip/make.py, through the app's own renderer. No window.
//! riplook <left> <top> <w> <h> <ppu> <out.rgba> levi <x> <z> <yaw> <phase>
//! riplook <left> <top> <w> <h> <ppu> <out.rgba> mesh <tilt> <x> <y> <z> name:kind ...
#![allow(dead_code)]
mod win {
    #[path = "../../../../../src/win/gpu.rs"]
    pub mod gpu;
    pub use windows::Win32::Foundation::RECT;
    pub struct Windows { pub overlay: windows::Win32::Foundation::HWND }
}
#[path = "../../../../src/render.rs"]
mod render;
#[path = "../../../../src/rig.rs"]
mod rig;
#[path = "../../../../src/body.rs"]
mod body;
#[path = "../../../../src/hair.rs"]
mod hair;
mod save { pub fn dir() -> std::path::PathBuf { "none".into() } }
use glam::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let f = |i: usize| a[i].parse::<f32>().unwrap();
    let (l, t, w, h, ppu) = (f(0) as i32, f(1) as i32, f(2) as i32, f(3) as i32, f(4));
    let rect = win::RECT { left: l, top: t, right: l + w, bottom: t + h };
    let mut r = render::Renderer::new().unwrap();
    let mut s = render::Scene::default();
    let mut bones = vec![];
    if a[6] == "levi" {
        r.hair(&vec![125; r.lib().points()]);
        let mut b = body::Body::new(Vec2::new(f(7), f(8)));
        b.yaw = f(9);
        let mut p = rig::DIG;
        for i in 0..2 {
            let k = f(10) + i as f32 * std::f32::consts::PI;
            p.foot[i] = [0.0, 0.05 + 0.05 * k.sin(), 0.045 + 0.105 * k.cos()];
        }
        p.wag = 0.0;
        // looking up from it, pleased with himself
        if a.len() > 11 { p.neck = f(11); p.head_p = f(12); p.head_y = f(13); p.jaw = 0.45; p.tongue = 0.5; }
        if f(10) < 0.0 { p = rig::Pose { jaw: 0.4, tongue: 0.5, wag: 0.0, head_r: 0.25, neck: 0.2, ..rig::SIT }; }
        b.target = p; b.pose = p; b.replant();
        for _ in 0..90 { b.step(1.0 / 60.0); }
        b.blink = 0.0; b.step(1.0 / 60.0);
        for (m, sh) in [("levi", 40), ("collar", 0)] {
            let mut d = render::Draw::new(m, b.model());
            d.skinned = true; d.shells = sh;
            s.draws.push(d);
        }
        bones = b.solved.skin.to_vec();
    } else {
        let m = Mat4::from_translation(Vec3::new(f(8), f(9), f(10))) * Mat4::from_rotation_x(f(7));
        for n in &a[11..] {
            let (n, k) = n.split_once(':').unwrap();
            let mut d = render::Draw::new(Box::leak(n.to_string().into_boxed_str()), m);
            d.flat = k.parse().unwrap();
            s.draws.push(d);
        }
    }
    r.draw(rect, ppu, &s, &bones).unwrap();
    std::fs::write(&a[5], r.read(w as u32, h as u32)).unwrap();
}
