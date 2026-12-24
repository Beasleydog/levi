//! Pictures and numbers for checking the work: `Levi --shot out.bmp [what]`.
use crate::{body::Body, render::*, rig};
use glam::{Mat4, Vec2, Vec3};
use windows::Win32::Foundation::RECT;

pub fn save_bmp(path: &str, w: u32, h: u32, px: &[u8]) {
    let mut o = vec![0u8; 54];
    o[0..2].copy_from_slice(b"BM");
    o[2..6].copy_from_slice(&(54 + w * h * 4).to_le_bytes());
    o[10] = 54;
    o[14] = 40;
    o[18..22].copy_from_slice(&w.to_le_bytes());
    o[22..26].copy_from_slice(&(-(h as i32)).to_le_bytes());
    o[26] = 1;
    o[28] = 32;
    for p in px.chunks_exact(4) {
        o.extend([p[2], p[1], p[0], 255]);
    }
    std::fs::write(path, o).unwrap();
}

pub struct Sheet {
    w: u32,
    h: u32,
    px: Vec<u8>,
}
impl Sheet {
    pub fn new(w: u32, h: u32) -> Sheet {
        let mut px = vec![255u8; (w * h * 4) as usize];
        // half light, half dark, like real windows
        for y in 0..h {
            for x in 0..w {
                let c = if x < w / 2 { [246u8, 246, 248] } else { [24, 25, 30] };
                px[((y * w + x) * 4) as usize..][..3].copy_from_slice(&c);
            }
        }
        Sheet { w, h, px }
    }
    pub fn paste(&mut self, x0: u32, y0: u32, w: u32, h: u32, s: &[u8]) {
        for y in 0..h.min(self.h.saturating_sub(y0)) {
            for x in 0..w.min(self.w.saturating_sub(x0)) {
                let a = &s[((y * w + x) * 4) as usize..][..4];
                let d = &mut self.px[(((y + y0) * self.w + x + x0) * 4) as usize..][..4];
                for k in 0..3 {
                    d[k] = ((a[k] as u32 * a[3] as u32 + d[k] as u32 * (255 - a[3] as u32)) / 255) as u8;
                }
            }
        }
    }
    pub fn save(&self, path: &str) {
        save_bmp(path, self.w, self.h, &self.px);
    }
}

pub fn levi_scene(b: &Body, wear: &[(&'static str, [f32; 3])], shells: u32) -> Scene {
    let mut s = Scene::default();
    let mut d = Draw::new("levi", b.model());
    d.skinned = true;
    d.shells = shells;
    s.draws.push(d);
    for &(m, tint) in wear {
        let mut d = Draw::new(m, b.model());
        d.skinned = true;
        d.tint = tint;
        s.draws.push(d);
    }
    s
}

pub fn shot(path: &str, what: &str) {
    let mut r = Renderer::new().unwrap();
    let collar = [("collar", [1.0; 3])];
    fn render(r: &mut Renderer, b: &Body, ppu: f32, w: u32, h: u32, wear: &[(&'static str, [f32; 3])]) -> Vec<u8> {
        let (sp, cp) = cam();
        let (cx, cy) = (b.pos.x * ppu, b.pos.y * ppu * sp - 0.42 * ppu * cp);
        let rect = RECT { left: cx as i32 - w as i32 / 2, top: cy as i32 - h as i32 / 2, right: cx as i32 + w as i32 / 2, bottom: cy as i32 + h as i32 / 2 };
        r.draw(rect, ppu, &levi_scene(b, wear, 14), &b.solved.skin).unwrap();
        r.read(w, h)
    }
    let mut sheet = Sheet::new(1600, 1000);
    let settle = |p: rig::Pose, yaw: f32| {
        let mut b = Body::new(Vec2::ZERO);
        b.yaw = yaw;
        b.target = p;
        b.pose = p;
        b.replant();
        for _ in 0..90 {
            b.step(1.0 / 60.0);
        }
        b.blink = 0.0;
        b.step(1.0 / 60.0);
        b
    };
    match what {
        "look" => {
            for (i, yaw) in [0.0f32, 0.7, 1.57, 2.6, 0.35, -0.7].iter().enumerate() {
                let px = render(&mut r, &settle(rig::STAND, *yaw), 430.0, 530, 500, &collar);
                sheet.paste((i as u32 % 3) * 533, (i as u32 / 3) * 500, 530, 500, &px);
            }
        }
        "face" => {
            for (i, yaw) in [0.0f32, 0.6, 1.57].iter().enumerate() {
                for (j, lid) in [0.08f32, 0.45].iter().enumerate() {
                    let b = settle(rig::Pose { lid: *lid, jaw: j as f32 * 0.5, tongue: j as f32 * 0.8, head_p: -0.12, ..rig::SIT }, *yaw);
                    let h = b.joint(rig::b::HEAD);
                    let (sp, cp) = cam();
                    let ppu = 900.0;
                    let (cx, cy) = (h.x * ppu, h.z * ppu * sp - (h.y + 0.02) * ppu * cp);
                    let rect = RECT { left: cx as i32 - 265, top: cy as i32 - 250, right: cx as i32 + 265, bottom: cy as i32 + 250 };
                    r.draw(rect, ppu, &levi_scene(&b, &collar, 14), &b.solved.skin).unwrap();
                    sheet.paste(i as u32 * 533, j as u32 * 500, 530, 500, &r.read(530, 500));
                }
            }
        }
        "toys" | "food" | "home" | "wear" | "finds" => {
            use crate::catalog::*;
            let c = match what {
                "toys" => Cat::Toy,
                "food" => Cat::Food,
                "home" => Cat::Home,
                "wear" => Cat::Wear,
                _ => Cat::Find,
            };
            let all: Vec<_> = of(c).collect();
            let cols = if all.len() > 15 { 7 } else { 5 };
            let k = 1600 / cols;
            for (i, it) in all.iter().enumerate() {
                let Some(img) = crate::house::thumb(&mut r, it) else { continue };
                let [w, h] = img.size;
                let px: Vec<u8> = img.pixels.iter().flat_map(|p| p.to_srgba_unmultiplied()).collect();
                let (x, y) = (i as u32 % cols * k + (k.saturating_sub(w as u32)) / 2, i as u32 / cols * if all.len() > 15 { 195 } else { 300 } + 6);
                sheet.paste(x, y, w as u32, h as u32, &px);
            }
        }
        "logo" => {
            let b = settle(rig::Pose { jaw: 0.3, tongue: 0.55, lid: 0.05, head_p: -0.10, head_r: 0.10, ..rig::SIT }, 0.30);
            let h = b.joint(rig::b::HEAD);
            let (sp, cp) = cam();
            let ppu = 1000.0;
            let (cx, cy) = (h.x * ppu + 30.0, h.z * ppu * sp - (h.y + 0.03) * ppu * cp);
            let rect = RECT { left: cx as i32 - 256, top: cy as i32 - 256, right: cx as i32 + 256, bottom: cy as i32 + 256 };
            r.draw(rect, ppu, &levi_scene(&b, &collar, 16), &b.solved.skin).unwrap();
            std::fs::write(path, crate::photos::png(512, 512, &r.read(512, 512))).unwrap();
            return;
        }
        "poses" => {
            use rig::*;
            let all = [STAND, SIT, LIE, HEAD_DOWN, CURL, SIDE, BACK, BOW, SNIFF, DIG, STRETCH, CROUCH, HELD, BEG, PAW, LEG_UP, EAT, DEAD, PULL, STAND];
            for (i, p) in all.iter().enumerate() {
                let px = render(&mut r, &settle(*p, 0.9), 210.0, 320, 250, &collar);
                sheet.paste((i as u32 % 5) * 320, (i as u32 / 5) * 250, 320, 250, &px);
            }
        }
        "gait" => {
            for (row, sp) in [crate::body::WALK, crate::body::TROT, crate::body::RUN].iter().enumerate() {
                let mut b = Body::new(Vec2::ZERO);
                b.yaw = 1.57;
                b.vel = b.dir() * *sp;
                for _ in 0..120 {
                    b.step(1.0 / 60.0);
                }
                for i in 0..8 {
                    let px = render(&mut r, &b, 180.0, 200, 230, &collar);
                    sheet.paste(i * 200, row as u32 * 250, 200, 230, &px);
                    for _ in 0..4 {
                        b.step(1.0 / 60.0);
                    }
                }
            }
        }
        _ => {
            // his real size on screen
            for (i, yaw) in [0.4f32, 1.2, -0.9, 0.0].iter().enumerate() {
                for (j, p) in [rig::STAND, rig::SIT, rig::LIE].iter().enumerate() {
                    let px = render(&mut r, &settle(*p, *yaw), 150.0, 260, 220, &collar);
                    sheet.paste(100 + i as u32 * 400, 80 + j as u32 * 280, 260, 220, &px);
                }
            }
        }
    }
    let _ = (Mat4::IDENTITY, Vec3::ZERO);
    sheet.save(path);
}

/// Play out a scene with nobody watching and print it as a film strip:
/// `Levi --film out.png <idea or toy scene> [seconds between frames] [ppu]`
pub fn film(out: &str, what: &str, gap: f32, ppu: f32) {
    use crate::{app, brain::Game, catalog, save::*, world::Hold};
    let mut r = Renderer::new().unwrap();
    let full = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
    let mut s = Save::default();
    for i in catalog::ITEMS {
        s.owned.insert(i.id.into(), 3);
    }
    s.settings.presents = false;
    s.settings.photos = false;
    let mut g = Game::new(s, 5, vec![(full, RECT { bottom: 1032, ..full })], ppu);
    g.l.body.pos = g.w.to_floor(Vec2::new(900.0, 620.0));
    g.l.body.replant();
    g.w.cursor = Vec2::new(1150.0, 560.0);
    let run = |g: &mut Game, s: f32| {
        for _ in 0..(s * 60.0) as usize {
            g.update(1.0 / 60.0);
        }
    };
    let (kind, arg) = what.split_once(':').unwrap_or((what, ""));
    if !arg.is_empty() {
        for a in arg.split(',') {
            g.take_out(a, false);
        }
        // give things their final places, clear of each other
        for (i, t) in g.w.things.iter_mut().enumerate() {
            t.pos.x = 7.6 + i as f32 * 1.2;
        }
        run(&mut g, 1.2);
    }
    g.command(Cmd::Come);
    g.l.todo.clear();
    match kind {
        "throw" => {
            let id = g.w.things[0].id;
            g.w.kick(id, Vec3::new(3.0, 3.6, -3.0), Vec3::splat(4.0));
        }
        "eat" => {}
        "tug" => {
            let t = &mut g.w.things[0];
            t.hold = Hold::Cursor;
            t.age = 1.0;
        }
        "held" => g.pick_up(),
        "bath" => g.command(Cmd::Bath),
        "course" => g.command(Cmd::Course),
        "trick" => {
            for t in catalog::TRICKS {
                g.s.tricks.insert(t.id.into(), 1.0);
            }
            g.trick(arg);
        }
        "photo" => {
            g.has_photos = true;
            g.idea("photo");
        }
        k => g.idea(Box::leak(k.to_string().into_boxed_str())),
    }
    // `--film some_folder/ ...` writes every frame at a steady camera instead of a sheet
    let reel = out.ends_with('/');
    let n = if reel { std::env::var("FRAMES").ok().and_then(|f| f.parse().ok()).unwrap_or(120) } else { 16 };
    let (w, h) = (400u32, 300u32);
    let mut sheet = if reel { Sheet::new(960, 600) } else { Sheet::new(1600, 1200) };
    let eye = g.w.to_screen(Vec3::new(g.l.body.pos.x, 0.45, g.l.body.pos.y));
    for i in 0..n {
        run(&mut g, gap);
        let t = i as f32 * gap;
        match kind {
            "tug" => g.w.cursor = Vec2::new(1150.0 + 130.0 * (t * 2.0).sin(), 560.0),
            "held" => {
                g.w.cursor = Vec2::new(900.0 + 200.0 * (t * 2.0).sin(), 500.0);
                g.w.cursor_v = Vec2::new(500.0 * (t * 2.0).cos(), 0.0);
            }
            "bath" => {
                g.w.cursor = g.w.to_screen(g.l.body.joint(rig::b::SPINE));
                g.w.cursor_v = Vec2::new(400.0, 0.0);
            }
            _ => {}
        }
        if std::mem::take(&mut g.want_photo) {
            let px: Vec<u8> = (0..300 * 220).flat_map(|i| [(i % 300) as u8, 150, (i / 300) as u8, 255]).collect();
            let t = r.add_texture(300, 220, &px).unwrap();
            g.add_photo(crate::photos::Src::Baked(0), t, Vec2::new(300.0, 220.0));
        }
        let mut s = Scene::default();
        for p in &g.w.photos {
            app::photo_quads(p, &mut s);
        }
        let bd = &g.l.body;
        g.w.shadow(Vec3::new(bd.pos.x, bd.y, bd.pos.y), 0.3, 0.4, &mut s);
        for t in &g.w.things {
            g.w.thing_scene(t, &mut s);
        }
        if !g.l.hidden {
            app::levi_draws(bd, &[("collar", [1.0; 3])], 11, g.l.wet, &mut s);
        }
        let mut rects = vec![];
        for p in &g.w.puffs {
            rects.push(app::puff_quads(&g.w, p, &r, &mut s));
        }
        if reel {
            let q = RECT { left: eye.x as i32 - 480, top: eye.y as i32 - 300, right: eye.x as i32 + 480, bottom: eye.y as i32 + 300 };
            r.draw(q, g.w.ppu, &s, &bd.solved.skin).unwrap();
            sheet = Sheet::new(960, 600);
            sheet.px.chunks_exact_mut(4).for_each(|p| p.copy_from_slice(&[232, 234, 238, 255]));
            sheet.paste(0, 0, 960, 600, &r.read(960, 600));
            let _ = std::fs::create_dir_all(out);
            std::fs::write(format!("{out}{i:04}.png"), crate::photos::png(960, 600, &sheet.px)).unwrap();
            continue;
        }
        let c = g.w.to_screen(Vec3::new(bd.pos.x, 0.45, bd.pos.y));
        let q = RECT { left: c.x as i32 - 200, top: c.y as i32 - 150, right: c.x as i32 + 200, bottom: c.y as i32 + 150 };
        r.draw(q, g.w.ppu, &s, &bd.solved.skin).unwrap();
        sheet.paste(i % 4 * w, i / 4 * h, w, h, &r.read(w, h));
        println!("{t:.1}s {:?}", g.l.todo.front());
    }
    if reel {
        return;
    }
    std::fs::write(out, crate::photos::png(sheet.w, sheet.h, &sheet.px)).unwrap();
}
