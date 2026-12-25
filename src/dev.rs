//! Pictures and numbers for checking the work: `Levi --shot out.bmp [what]`.
use crate::{body::Body, render::*, rig};
use glam::{Mat4, Vec2, Vec3};
use crate::win::RECT;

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
    d.flat = wear.iter().fold(0, |f, w| f | crate::catalog::flat(w.0));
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
        r.draw(rect, ppu, &levi_scene(b, wear, 18), &b.solved.skin).unwrap();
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
        // each trick and a few moods, whole and facing you, for menus: see art/ux.py
        "tricks" => {
            use rig::*;
            r.hair(&vec![120; r.lib().points()]);
            let happy = Pose { jaw: 0.5, tongue: 0.6, head_p: -0.14, ..SIT };
            let mut all = vec![("sit", happy, 0.2), ("glad", Pose { lid: 0.85, head_r: 0.2, ..happy }, 0.2), ("belly", BACK, 0.5), ("lie", Pose { head_p: -0.1, ..LIE }, 0.5)];
            all.extend(crate::catalog::TRICKS.iter().map(|t| (t.id, trick(t.id).0, trick(t.id).1)));
            for (n, p, yaw) in all.into_iter().chain([            ]) {
                let b = settle(Pose { wag: 0.0, ..p }, yaw);
                std::fs::write(format!("{path}/{n}.png"), crate::photos::png(900, 900, &render(&mut r, &b, 600.0, 900, 900, &collar))).unwrap();
            }
            return;
        }
        // every picture of him on the download page, twice the size: see art/site.py
        "site" => {
            use rig::*;
            // a touch shorter than on the desktop, so his face reads this close up
            r.hair(&vec![138; r.lib().points()]);
            let tan = ("collar", [1.0f32; 3]);
            let mut snap = |name: &str, p: Pose, yaw: f32, ppu: f32, w: i32, h: i32, down: f32, wear: &[(&'static str, [f32; 3])], item: Option<&'static str>| {
                let b = settle(Pose { wag: 0.0, ..p }, yaw);
                let head = b.joint(b::HEAD);
                let (sp, cp) = cam();
                let (cx, cy) = (head.x * ppu, (head.z * sp - (head.y - down) * cp) * ppu);
                let rect = RECT { left: cx as i32 - w / 2, top: cy as i32 - h / 2, right: cx as i32 - w / 2 + w, bottom: cy as i32 - h / 2 + h };
                let mut s = levi_scene(&b, wear, 72);
                if let Some(i) = item {
                    let (at, turn) = b.mouth();
                    s.draws.push(Draw::new(i, Mat4::from_rotation_translation(glam::Quat::from_rotation_y(yaw) * turn * glam::Quat::from_rotation_x(0.2), at - Vec3::Y * if i == "old_soccer_ball" { 0.045 } else { 0.012 })));
                }
                r.draw(rect, ppu, &s, &b.solved.skin).unwrap();
                std::fs::write(format!("{path}/{name}.png"), crate::photos::png(w as u32, h as u32, &r.read(w as u32, h as u32))).unwrap();
            };
            let face = Pose { jaw: 0.42, tongue: 0.55, lid: 0.0, head_p: -0.16, ..SIT };
            let big = 2480.0;
            for row in 0..3 {
                for col in 0..7 {
                    let (y, p) = ((col as f32 - 3.0) * 0.26, (row as f32 - 1.0) * 0.26);
                    snap(&format!("look-{row}{col}"), Pose { head_y: y * 0.9, head_p: face.head_p + p, ..face }, y * 0.12, big, 1920, 1610, 0.0, &[], None);
                }
            }
            snap("blink", Pose { lid: 1.0, ..face }, 0.0, big, 1920, 1610, 0.0, &[], None);
            snap("boop", Pose { lid: 1.0, jaw: 0.6, tongue: 0.8, head_p: -0.24, ..face }, 0.0, big, 1920, 1610, 0.0, &[], None);
            snap("ball", Pose { jaw: 0.55, tongue: 0.0, ..face }, 0.0, big, 1920, 1610, 0.0, &[], Some("tennis_ball"));
            snap("ballhappy", Pose { jaw: 0.55, tongue: 0.0, lid: 0.9, head_p: -0.26, ..face }, 0.0, big, 1920, 1610, 0.0, &[], Some("tennis_ball"));
            snap("end", Pose { jaw: 0.6, tongue: 0.8, head_p: -0.36, ..face }, 0.0, 2300.0, 1720, 1500, 0.02, &[], None);
            snap("fetch", Pose { jaw: 0.6, head_p: -0.12, head_r: 0.10, ..SIT }, 0.35, 2100.0, 1640, 1640, 0.10, &[tan], Some("old_soccer_ball"));
            snap("thief", Pose { jaw: 0.10, head_y: 0.45, head_p: -0.02, ..SIT }, 0.15, 1950.0, 1420, 1640, 0.10, &[tan], None);
            snap("finds", Pose { jaw: 0.35, head_r: -0.24, head_p: -0.14, ..SIT }, -0.1, 1950.0, 1460, 1640, 0.10, &[tan], Some("find_newspaper"));
            snap("nap", Pose { lid: 1.0, head_p: 0.30, neck: 0.35, ..LIE }, 0.30, 1350.0, 2000, 1600, 0.0, &[tan], None);
            for (n, m, c) in [("plain", "collar", 9), ("sunglasses", "sunglasses", 1), ("santa_hat", "santa_hat", 1), ("party_hat", "party_hat", 1), ("antlers", "antlers", 1), ("bow_tie", "bow_tie", 1), ("bandana", "bandana", 1)] {
                let tint = crate::catalog::COLOURS.get(c).map_or([1.0; 3], |c| c.1);
                let wear: Vec<_> = if n == "bandana" || n == "bow_tie" { vec![(m, tint)] } else if n == "plain" { vec![tan] } else { vec![tan, (m, tint)] };
                snap(&format!("wear-{n}"), Pose { jaw: 0.35, tongue: 0.5, head_p: -0.10, ..SIT }, 0.35, 1450.0, 1360, 1450, -0.04, &wear, None);
            }
            // what he's caught
            drop(snap);
            r.hair(&vec![170; r.lib().points()]);
            {
                use crate::wild::*;
                let k = get("deer").unwrap();
                measure(k, r.lib());
                let b = settle(Pose { jaw: 0.29, neck: -0.08, head_p: -0.10, tail: 0.85, ear: 0.1, ..STAND }, 0.55);
                let (at, turn) = b.mouth();
                let c = Critter::hung(k, at, turn);
                let mut s = levi_scene(&b, &[tan], 72);
                c.draws(&mut s);
                let mut skin = b.solved.skin.to_vec();
                c.skin(&mut skin);
                let k = 1400.0;
                let cy = (-0.52 * cam().1 * k) as i32;
                r.draw(RECT { left: -1300, right: 1300, top: cy - 950, bottom: cy + 1100 }, k, &s, &skin).unwrap();
                std::fs::write(format!("{path}/hunt.png"), crate::photos::png(2600, 2050, &r.read(2600, 2050))).unwrap();
            }
            // and one trip to the salon that went wrong
            let hair: Vec<u8> = r.lib().bytes("levi").unwrap().0.chunks_exact(32).map(|b| {
                let f = |k: usize| f32::from_le_bytes(b[k * 4..k * 4 + 4].try_into().unwrap());
                let p = Vec3::new(f(0), f(1), f(2));
                let near = |x: f32, y: f32, z: f32, r: f32| p.distance(Vec3::new(x, y, z)) < r;
                let slip = near(-0.10, 0.60, 0.02, 0.10) || near(-0.10, 0.58, -0.12, 0.09) || near(-0.06, 0.97, 0.36, 0.06) || near(-0.04, 1.0, 0.30, 0.055) || (p.z < -0.36 && p.y > 0.60 && p.y < 0.76);
                if slip { 0 } else { 170 }
            }).collect();
            r.hair(&hair);
            let b = settle(Pose { head_y: 0.30, head_p: 0.05, tail: 0.5, ..STAND }, 0.85);
            let k = 1500.0;
            let (sp, cp) = cam();
            let _ = sp;
            let cy = (-0.56 * cp * k) as i32;
            r.draw(RECT { left: -1000, right: 1000, top: cy - 900, bottom: cy + 900 }, k, &levi_scene(&b, &[tan], 72), &b.solved.skin).unwrap();
            std::fs::write(format!("{path}/cut.png"), crate::photos::png(2000, 1800, &r.read(2000, 1800))).unwrap();
            return;
        }
        // the wild animals: standing, going, going faster, in his mouth, done for. "wild fox" for one, big
        w if w.starts_with("wild") => {
            use crate::wild::*;
            let one = w.strip_prefix("wild ").map(|s| s.to_string());
            let kinds: Vec<_> = KINDS.iter().filter(|k| one.as_ref().is_none_or(|o| o == k.id)).collect();
            let mut world = crate::world::World::new(1);
            let cols: &[(Is, f32, f32, f32)] = if one.is_some() {
                &[(Is::Looking, 0.0, 0.0, 0.6), (Is::Looking, 0.0, 0.0, 2.6), (Is::Ambling, 0.5, 0.2, 1.57), (Is::Running, 1.0, 0.05, 1.3), (Is::Running, 1.0, 0.3, 1.3), (Is::Running, 1.0, 0.55, 1.3), (Is::Running, 1.0, 0.8, 1.3), (Is::Held, 0.0, 0.3, 1.57), (Is::Down, 0.0, 0.3, 1.57)]
            } else {
                &[(Is::Looking, 0.0, 0.0, 0.6), (Is::Running, 1.0, 0.05, 1.3), (Is::Running, 1.0, 0.4, 1.3), (Is::Running, 1.0, 0.7, -1.1), (Is::Held, 0.0, 0.3, 1.57), (Is::Down, 0.0, 0.3, 1.57)]
            };
            let (nc, cw, ch) = if one.is_some() { (3, 533, 333) } else { (12, 133, 250) };
            for (i, k) in kinds.iter().enumerate() {
                measure(k, r.lib());
                for (j, &(is, sp, ph, yaw)) in cols.iter().enumerate() {
                    let c = Critter::sat(k, is, sp * k.run, ph, yaw);
                    world.ppu = if one.is_some() { 100.0 } else { 100.0 };
                    let q = c.rect(&world);
                    let long = ((q.right - q.left) as f32 / cw as f32).max((q.bottom - q.top) as f32 / ch as f32);
                    world.ppu = (100.0 / long * 1.1).min(1400.0);
                    let q = c.rect(&world);
                    let (cx, cy) = ((q.left + q.right) / 2, (q.top + q.bottom) / 2);
                    let rect = RECT { left: cx - cw / 2, top: cy - ch / 2, right: cx - cw / 2 + cw, bottom: cy - ch / 2 + ch };
                    let mut s = Scene::default();
                    c.shadow(&world, &mut s);
                    c.draws(&mut s);
                    let mut sk = vec![];
                    c.skin(&mut sk);
                    r.draw(rect, world.ppu, &s, &sk).unwrap();
                    let n = i * cols.len() + j;
                    sheet.paste((n % nc) as u32 * cw as u32, (n / nc) as u32 * if one.is_some() { ch as u32 } else { 166 }, cw as u32, ch as u32, &r.read(cw as u32, ch as u32));
                }
            }
        }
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
                    r.draw(rect, ppu, &levi_scene(&b, &collar, 18), &b.solved.skin).unwrap();
                    sheet.paste(i as u32 * 533, j as u32 * 500, 530, 500, &r.read(530, 500));
                }
            }
        }
        "toys" | "food" | "home" | "wear" | "wear2" | "wear3" | "finds" => {
            use crate::catalog::*;
            let c = match what {
                "toys" => Cat::Toy,
                "food" => Cat::Food,
                "home" => Cat::Home,
                w if w.starts_with("wear") => Cat::Wear,
                _ => Cat::Find,
            };
            let mut all: Vec<_> = of(c).collect();
            if c == Cat::Wear {
                let from = match what { "wear" => 0, "wear2" => 35, _ => 70 };
                all = all.into_iter().skip(from).take(35).collect();
            }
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
            r.draw(rect, ppu, &levi_scene(&b, &collar, 18), &b.solved.skin).unwrap();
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
        // does everything he wears fit in the picture he's drawn into?
        "fit" => {
            use rig::*;
            let mut bad = 0;
            let mut w = crate::world::World::new(1);
            w.ppu = 100.0;
            for i in crate::catalog::of(crate::catalog::Cat::Wear) {
                let wear = [(i.mesh, [1.0; 3])];
                let mut worst = (0, "");
                for (p, n) in [(STAND, "stand"), (SIT, "sit"), (LIE, "lie"), (BOW, "bow"), (BACK, "back"), (BEG, "beg"), (HEAD_DOWN, "head down"), (SIDE, "side")] {
                    for yaw in [0.0f32, 0.8, 1.6, 2.4, 3.1, -1.2] {
                        let b = settle(p, yaw);
                        let q = crate::app::levi_box(&w, &b, &wear);
                        let big = RECT { left: q.left - 60, top: q.top - 60, right: q.right + 60, bottom: q.bottom + 60 };
                        let (bw, bh) = ((big.right - big.left) as usize, (big.bottom - big.top) as usize);
                        r.draw(big, 100.0, &levi_scene(&b, &wear, 2), &b.solved.skin).unwrap();
                        let px = r.read(bw as u32, bh as u32);
                        for y in 0..bh {
                            for x in 0..bw {
                                if px[(y * bw + x) * 4 + 3] > 20 {
                                    let out = (60 - x as i32).max(60 - y as i32).max(x as i32 + 61 - bw as i32).max(y as i32 + 61 - bh as i32);
                                    if out > worst.0 {
                                        worst = (out, n);
                                    }
                                }
                            }
                        }
                    }
                }
                if worst.0 > 0 {
                    bad += 1;
                    println!("cut off {} by {}% of his height, {}", i.id, worst.0, worst.1);
                }
            }
            println!("{bad} outfits cut off");
            return;
        }
        // whole outfits, sat, lying, running and rolled over: DRESS="hoodie,scarf;tutu,tiara"
        "dress" => {
            use rig::*;
            let all = std::env::var("DRESS").unwrap_or_default();
            for (row, set) in all.split(';').enumerate() {
                let wear: Vec<(&'static str, [f32; 3])> = set.split(',').filter_map(crate::catalog::get).map(|i| (i.mesh, crate::catalog::COLOURS[crate::catalog::dye(i.id).unwrap_or(1)].1)).collect();
                for (i, (p, yaw)) in [(STAND, 0.8), (STAND, 2.4), (SIT, 0.3), (LIE, 0.9), (BOW, 1.0), (CURL, 0.6), (BACK, 0.9)].iter().enumerate() {
                    let px = render(&mut r, &settle(*p, *yaw), 165.0, 200, 250, &wear);
                    sheet.paste(i as u32 * 200, row as u32 * 250, 200, 250, &px);
                }
                let mut b = Body::new(Vec2::ZERO);
                b.yaw = 1.3;
                b.vel = b.dir() * crate::body::RUN;
                for _ in 0..127 {
                    b.step(1.0 / 60.0);
                }
                let px = render(&mut r, &b, 165.0, 200, 250, &wear);
                sheet.paste(1400, row as u32 * 250, 200, 250, &px);
            }
        }
        // one stride in fifteen pictures, for a looping film: gait@3.6
        w if w.starts_with("gait@") => {
            let sp: f32 = w[5..].parse().unwrap();
            let mut b = Body::new(Vec2::ZERO);
            b.yaw = 1.2;
            b.vel = b.dir() * sp;
            for _ in 0..480 {
                b.step(1.0 / 240.0);
            }
            for i in 0..15 {
                let px = render(&mut r, &b, 170.0, 260, 240, &collar);
                sheet.paste(i % 3 * 262, i / 3 * 200, 260, 199, &px[..260 * 199 * 4]);
                for _ in 0..10 {
                    b.step(1.0 / (0.95 + sp * 0.84).min(3.18) / 150.0);
                }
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
                    // eight pictures to one stride
                    for _ in 0..(30.0 / (0.95 + sp * 0.84).min(3.18)).round() as i32 {
                        b.step(1.0 / 240.0);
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

fn stage(what: &str, ppu: f32) -> crate::brain::Game {
    use crate::{brain::Game, catalog, save::*, world::Hold};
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
    if !arg.is_empty() && kind != "trick" {
        for a in arg.split(',') {
            g.take_out(a, false);
        }
        // give things their final places, clear of each other
        for (i, t) in g.w.things.iter_mut().enumerate() {
            t.pos.x = 7.6 + i as f32 * 1.2;
        }
        g.l.parked = true;
        run(&mut g, 1.2);
        g.l.parked = false;
    }
    g.command(Cmd::Come);
    g.l.todo.clear();
    match kind {
        "retrieve" => {
            // A side view keeps the jaws, the floor contact and the turn visible.
            let id = g.w.things[0].id;
            let kind = g.w.things[0].kind;
            g.w.remove(id);
            let p = g.l.body.pos;
            let id = g.w.spawn(kind, Vec3::new(p.x+1.52, crate::world::World::radius(kind)+0.02, p.y));
            g.w.cursor = Vec2::new(715.0,610.0);
            use crate::brain::Do;
            g.l.todo.extend([Do::GoThing(id,crate::body::TROT,0.38), Do::Take(id), Do::BringIt(0.0)]);
        }
        "settle" => {
            use crate::brain::Do;
            g.w.cursor = Vec2::new(1500.0,620.0);
            g.l.todo.extend([Do::Face(g.l.body.pos+Vec2::X),Do::Be(rig::SIT,1.3),Do::Be(rig::LIE,1.4),
                Do::Be(rig::HEAD_DOWN,1.0),Do::Be(rig::CURL,1.9),Do::Be(rig::LIE,0.85),Do::Be(rig::STAND,1.25)]);
        }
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
        "tempt" => g.w.things[0].hold = Hold::Cursor,
        "critter" => { g.w.things[0].on=8.0; g.idea("critter"); }
        "held" => g.pick_up(),
        // a tiny screen, all of it in the picture
        "seek" => {
            let m = RECT { left: 0, top: 0, right: 960, bottom: 600 };
            g.w.screens = vec![(m, m)];
            g.l.body.pos = g.w.to_floor(Vec2::new(480.0, 420.0));
            g.l.body.replant();
            g.command(Cmd::Seek);
        }
        // rip17: hole number 17, on a tiny screen
        k if k.starts_with("rip") => {
            let m = RECT { left: 0, top: 0, right: 960, bottom: 600 };
            g.w.screens = vec![(m, m)];
            g.l.body.pos = g.w.to_floor(Vec2::new(400.0, 400.0));
            g.l.body.replant();
            g.command(Cmd::Dig);
            g.next_rip = k[3..].parse().ok();
        }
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
    g
}

/// Play out a scene with nobody watching and print it as a film strip:
/// `Levi --film out.png <idea or toy scene> [seconds between frames] [ppu]`
pub fn film(out: &str, what: &str, gap: f32, ppu: f32) {
    use crate::app;
    let mut r = Renderer::new().unwrap();
    let mut g = stage(what, ppu);
    let kind = what.split(':').next().unwrap();
    // `--film some_folder/ ...` writes every frame at a steady camera instead of a sheet
    let reel = out.ends_with('/');
    let n = if reel { std::env::var("FRAMES").ok().and_then(|f| f.parse().ok()).unwrap_or(120) } else { 16 };
    let (w, h) = (400u32, 300u32);
    let mut sheet = if reel { Sheet::new(960, 600) } else { Sheet::new(1600, 1200) };
    let mut fluff = None;
    let mut eye = g.w.to_screen(Vec3::new(g.l.body.pos.x, 0.45, g.l.body.pos.y));
    for i in 0..n {
        // Round cumulative time, so .0333 is two physics ticks, not one.
        let frame = |n: u32| (n as f32 * gap * 60.0).round() as u32;
        for _ in frame(i)..frame(i+1) {
            g.update(1.0 / 60.0);
        }
        let t = (i + 1) as f32 * gap;
        if kind=="held" && t>=3.0 && g.l.held { g.put_down(None); }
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
            // the camera drifts after him
            if kind == "seek" || kind.starts_with("rip") {
                eye = Vec2::new(480.0, 300.0);
            } else {
            eye += (g.w.to_screen(Vec3::new(bd.pos.x, 0.45, bd.pos.y)) - eye) * 0.07;
            }
            let q = RECT { left: eye.x as i32 - 480, top: eye.y as i32 - 300, right: eye.x as i32 + 480, bottom: eye.y as i32 + 300 };
            sheet.px.chunks_exact_mut(4).for_each(|p| p.copy_from_slice(&[232, 234, 238, 255]));
            if kind.starts_with("rip") {
                // half a white page, half wallpaper
                for (i, p) in sheet.px.chunks_exact_mut(4).enumerate() {
                    let (x, y) = (i % 960, i / 960);
                    let c = if x < 480 && y > 60 { if y % 34 < 9 && x > 40 && x < 430 { [205, 210, 217] } else { [252, 252, 251] } } else { [96 - (y / 14) as u8, 140 - (y / 14) as u8, 158 - (y / 20) as u8] };
                    p[..3].copy_from_slice(&c);
                }
                let tex = fluff.get_or_insert_with(|| { let (w, h, p) = crate::rip::sheet(); r.add_texture(w, h, &p).unwrap() });
                if std::env::var("MEND").ok().and_then(|m| m.parse::<f32>().ok()).is_some_and(|m| t >= m) {
                    g.w.rips.iter_mut().for_each(|r| { r.mend(); });
                }
                for air in [false, true] {
                    if air {
                        r.draw(q, g.w.ppu, &s, &bd.solved.skin).unwrap();
                        sheet.paste(0, 0, 960, 600, &r.read(960, 600));
                    }
                    let mut rips = std::mem::take(&mut g.w.rips);
                    for p in &mut rips {
                        let mut s = Scene { loose_tex: *tex, ..Default::default() };
                        let b = p.scene(&g.w, &mut s.loose, air);
                        // the whole film frame at once, so shift it there
                        s.loose.iter_mut().for_each(|v| v.p = [v.p[0] + (b.left - q.left) as f32, v.p[1] + (b.top - q.top) as f32]);
                        r.draw(q, g.w.ppu, &s, &[]).unwrap();
                        sheet.paste(0, 0, 960, 600, &r.read(960, 600));
                    }
                    g.w.rips = rips;
                }
            }
            r.draw(q, g.w.ppu, &s, &bd.solved.skin).unwrap();
            if !kind.starts_with("rip") {
                sheet.paste(0, 0, 960, 600, &r.read(960, 600));
            }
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

#[cfg(test)]
mod motion_tests {
    use super::*;
    use crate::rig::{b, N};
    const SCENES: &[&str] = &[
        "retrieve:stick","settle","wander","sit","lie","nap","chase","sniff","toy:plush_duck","bring:tennis_ball",
        "zoom","dig","scratch","stretch","tail","love","hungry","hide","bark","roll","present",
        "hydrant:fire_hydrant","pool:kiddie_pool","leaves:leaf_pile","box:cardboard_box","den:crate_den",
        "obstacle:agility_jump","sprinkler:sprinkler","butterfly:butterfly","critter:windup_mouse",
        "launcher:ball_launcher,tennis_ball","photo","course:agility_jump","held","bath:kiddie_pool",
        "throw:old_soccer_ball","throw:frisbee","eat:kibble","tug:rope","tempt:tennis_ball",
        "trick:roll","trick:paw","trick:spin","trick:speak","trick:beg","trick:bow","trick:dead",
    ];

    #[test]
    fn scene_smoothness() {
        for hz in [60,30] {
            let dt = 1.0 / hz as f32;
            let mut worst = [0.0f32; 5];
            for &name in SCENES {
                let mut g = stage(name, 170.0);
                let mut prev = std::array::from_fn::<_,N,_>(|j| g.l.body.joint(j));
                let mut last = [Vec3::ZERO; N];
                let mut rotation = g.l.body.solved.rot;
                let mut angle = (0.0f32,0,0);
                let mut planted = [false; 4];
                let mut toy: Option<(u32,Vec3,Vec3)> = None;
                let mut peak = [0.0f32; 5];
                let mut when = [(0,0); 5];
                let secs = match name {"hide" => 47, "nap" | "lie" => 30, "photo" => 22, _ => 13};
                for frame in 0..hz*secs {
                    let time = frame as f32 * dt;
                    match name {
                        "held" if frame == 3*hz => g.put_down(None),
                        "held" | "tug:rope" | "tempt:tennis_ball" => {
                            g.w.cursor = Vec2::new(990.0 + 170.0 * (time*2.0).sin(), 530.0);
                            g.w.cursor_v = Vec2::new(340.0 * (time*2.0).cos(), 0.0);
                        }
                        "bath:kiddie_pool" => {
                            g.w.cursor = g.w.to_screen(g.l.body.joint(b::SPINE));
                            g.w.cursor_v = Vec2::new(400.0,0.0);
                        }
                        _ => {}
                    }
                    let old = g.w.things.first().map(|t| {
                        let bite = if name=="tug:rope" && g.l.mouth.is_none() {crate::world::ROPE_N-1-t.hold_end} else {t.bite};
                        (t.id, g.w.bead(t,bite))
                    });
                    let unseen = g.l.hidden;
                    g.update(dt);
                    if unseen {
                        // off the screen he can be anywhere he likes
                        prev = std::array::from_fn(|j| g.l.body.joint(j));
                        (last, rotation, planted) = ([Vec3::ZERO; N], g.l.body.solved.rot, [false; 4]);
                        continue;
                    }
                    if std::mem::take(&mut g.want_photo) {
                        g.add_photo(crate::photos::Src::Baked(0), 0, Vec2::new(300.0,220.0));
                    }
                    let bd = &g.l.body;
                    let mut record = |i:usize, v:f32, j:usize| {
                        assert!(v.is_finite(), "{name} {frame} {j}");
                        if v > peak[i] { peak[i]=v; when[i]=(frame,j); }
                    };
                    for (i,j) in [15,18,22,26].into_iter().enumerate() {
                        let down = bd.planted(i);
                        if down && planted[i] {
                            let d = bd.joint(j)-prev[j];
                            record(4, Vec2::new(d.x,d.z).length(), j);
                        }
                        planted[i]=down;
                    }
                    for j in 0..N {
                        let q = bd.solved.rot[j];
                        let change = rotation[j].angle_between(q);
                        if change>angle.0 { angle=(change,frame,j); }
                        rotation[j]=q;
                        let p = bd.joint(j);
                        let delta = p-prev[j];
                        record(0,delta.length(),j);
                        if frame>0 {record(1,(delta-last[j]).length(),j);}
                        last[j]=delta;
                        prev[j]=p;
                    }
                    if let Some(t) = g.l.mouth.and_then(|id| g.w.get(id)) {
                        let p=g.w.bead(t,t.bite);
                        if let Some((id,q,d))=toy.filter(|(id,_,_)| *id==t.id) {
                            let step:Vec3=p-q;
                            record(2,step.length(),0);
                            record(3,(step-d).length(),0);
                            toy=Some((id,p,step));
                        } else {
                            let step=p-old.filter(|(id,_)| *id==t.id).map_or(p,|(_,q)| q);
                            record(2,step.length(),0);
                            toy=Some((t.id,p,step));
                        }
                    } else { toy=None; }
                }
                println!("motion {hz} {name} {peak:.5?} {when:?} rot={angle:.4?}");
                for i in 0..5 { worst[i]=worst[i].max(peak[i]); }
            }
            println!("worst {hz} {worst:.6?}");
            // joint: step, change of step; carried toy: the same; planted paws: slip
            let limit = if hz == 60 { [0.20, 0.12, 0.12, 0.04, 0.005] } else { [0.42, 0.27, 0.24, 0.10, 0.005] };
            assert!((0..5).all(|i| worst[i] < limit[i]), "something snapped at {hz} Hz: {worst:?}");
        }
    }

    #[test]
    fn ground_contact_for_every_portable_toy() {
        use crate::{brain::Do, catalog::{self,Cat,Shape}};
        let mut failures = vec![];
        for k in catalog::of(Cat::Toy).filter(|k| !matches!(k.shape,Shape::Fixed(_))) {
            let mut g=stage(&format!("retrieve:{}",k.id),170.0);
            let mut caught = false;
            let mut opened = false;
            let mut released = false;
            for frame in 0..720 {
                let taking = matches!(g.l.todo.front(),Some(Do::Take(_)));
                opened |= taking && g.l.body.pose.jaw>0.55;
                let before = g.l.mouth;
                g.update(1.0/60.0);
                if let Some(id) = g.l.mouth {
                    let t=g.w.get(id).unwrap();
                    let p=g.w.bead(t,t.bite);
                    let gap=p.distance(g.l.body.mouth().0);
                    if before.is_none() {
                        println!("bite {} {frame} {gap:.3}",k.id);
                        assert!(taking && opened && gap<0.075,"{} {frame} {gap}",k.id);
                        caught=true;
                    }
                } else if before.is_some() { released=true; break; }
            }
            if !caught || !released { failures.push(k.id); }
        }
        assert!(failures.is_empty(),"missed pickups or releases: {failures:?}");
    }

    #[test]
    fn steady_gaits_and_idle() {
        use crate::body::{WALK,TROT,RUN};
        for speed in [WALK,TROT,RUN] {
            let mut bd=Body::new(Vec2::ZERO);
            bd.vel=bd.dir()*speed;
            let mut count=[0;4];
            let mut order=vec![];
            let mut previous=[false;4];
            for frame in 0..540 {
                bd.step(1.0/60.0);
                for i in 0..4 {
                    let planted=bd.planted(i);
                    if frame>=120 && planted {
                        count[i]+=1;
                        if !previous[i] { order.push((i,frame)); }
                    }
                    previous[i]=planted;
                }
            }
            // whatever he was doing before, each paw keeps its own beat: nobody lands together at a run
            if speed==RUN {
                for from in [0.0,0.4,WALK,1.2,TROT,2.6] {
                    let mut bd=Body::new(Vec2::ZERO);
                    let mut last=[0.0f32;4];
                    let mut was=[true;4];
                    for frame in 0..900 {
                        let t=frame as f32/120.0;
                        bd.vel=bd.dir()*if t<1.3 {from} else {(from+(t-1.3)*9.0).min(RUN)};
                        bd.step(1.0/120.0);
                        for i in 0..4 { let now=bd.planted(i); if now && !was[i] {last[i]=t;} was[i]=now; }
                        if t>3.0 && (0..4).all(|i| was[i]==bd.planted(i)) {
                            let cycle=1.0/3.18;
                            for i in 0..4 { for j in 0..i {
                                let gap=((last[i]-last[j])/cycle).rem_euclid(1.0);
                                assert!(gap.min(1.0-gap)>0.14 || (last[i]-last[j]).abs()>cycle,"paws {j} and {i} land together after {from}: {gap}");
                            }}
                        }
                    }
                }
            }
            println!("gait {speed} {:?} {:?}",count.map(|n| n as f32/420.0),&order[..order.len().min(16)]);
        }
        for pose in [rig::SIT,rig::CURL] {
            let mut bd=Body::new(Vec2::ZERO);
            bd.target=pose;
            for _ in 0..240 {bd.step(1.0/60.0);}
            assert!(bd.motion<=0.5);
        }
    }
}
