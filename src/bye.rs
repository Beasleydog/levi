//! Uninstalling him. He takes it badly. There's a way in from his Settings, and on Windows from the system's own
//! list of apps.
use super::*;
use crate::{body, update};
use std::path::Path;

pub const TITLE: &str = "Give away Levi?";
const BIN: &str = if cfg!(windows) { "Recycle Bin" } else { "Trash" };

/// Open the question in a window of its own.
pub fn ask() {
    if let Ok(e) = std::env::current_exe() {
        let _ = std::process::Command::new(e).arg("--uninstall").spawn();
    }
}

pub fn run() {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/logo.png")).unwrap_or_default();
    let view = ViewportBuilder::default().with_inner_size([440.0, 560.0]).with_resizable(false).with_maximize_button(false).with_icon(icon);
    let opts = eframe::NativeOptions { viewport: view, wgpu_options: gpu(), centered: true, ..Default::default() };
    let _ = eframe::run_native(TITLE, opts, Box::new(|cc| {
        style(&cc.egui_ctx);
        win::at_home();
        let s = Save::load();
        let mut r = Renderer::new().ok();
        if let Some(r) = &mut r {
            // never so long that it hides his eyes
            let len: Vec<_> = crate::hair::Hair::load(r.lib().points()).len.iter().map(|l| (*l).min(crate::hair::CUT)).collect();
            r.hair(&len);
        }
        Ok(Box::new(Bye { wear: app::wearing(&s), r, body: posed(sad(0.0), 0.0), pic: None, t: 0.0, last: Instant::now(), stay: None, why: None, away: None, packing: None, sent: false }))
    }));
}

struct Bye {
    wear: Vec<(&'static str, [f32; 3])>,
    r: Option<Renderer>,
    body: Body,
    pic: Option<TextureHandle>,
    t: f32,
    last: Instant,
    /// you said no: when, on his clock
    stay: Option<f32>,
    why: Option<String>,
    away: Option<Instant>,
    /// yes: how many pictures ago
    packing: Option<u8>,
    /// he was sent home but his things wouldn't go
    sent: bool,
}

/// Head low, ears down, and a sob every couple of seconds.
fn sad(t: f32) -> rig::Pose {
    let k = t % 2.6;
    let sob = if k < 0.9 { (k * 21.0).sin().max(0.0) * (1.0 - k / 0.9) } else { 0.0 };
    rig::Pose { head_p: 0.10 - 0.10 * sob, head_r: 0.13 * (t * 0.7).sin(), head_y: 0.06 * (t * 0.43).sin(), neck: 0.05 - 0.06 * sob, ear: -0.35, lid: 0.30 + 0.25 * sob, jaw: 0.05 + 0.16 * sob, ..rig::SIT }
}
const GLAD: rig::Pose = rig::Pose { head_p: -0.12, ear: 0.25, jaw: 0.5, tongue: 0.7, wag: 1.0, wag_hz: 3.6, ..rig::SIT };

fn drop(p: &Painter, c: Pos2, r: f32, dir: Vec2, a: f32) {
    let d = dir.normalized();
    let n = vec2(-d.y, d.x);
    // round in front, coming to a point behind
    let shape = |r: f32, c: Pos2| -> Vec<Pos2> {
        (0..28).map(|i| {
            let w = i as f32 / 28.0 * std::f32::consts::TAU;
            let along = w.cos();
            let tail = (-along).max(0.0).powi(3);
            c + d * r * (along - tail * 1.1) + n * r * w.sin() * (1.0 - tail * 0.75)
        }).collect()
    };
    let al = |k: f32| (k * a) as u8;
    p.add(Shape::convex_polygon(shape(r * 1.14, c), Color32::from_rgba_unmultiplied(38, 118, 176, al(230.0)), Stroke::NONE));
    p.add(Shape::convex_polygon(shape(r, c), Color32::from_rgba_unmultiplied(128, 205, 246, al(245.0)), Stroke::NONE));
    p.add(Shape::convex_polygon(shape(r * 0.62, c + d * r * 0.22), Color32::from_rgba_unmultiplied(186, 231, 253, al(200.0)), Stroke::NONE));
    p.circle_filled(c + vec2(-0.32, -0.12) * r, r * 0.22, Color32::from_white_alpha(al(250.0)));
}

impl Bye {
    fn face(&mut self, ui: &mut Ui, w: f32, h: f32) {
        let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        let dt = self.last.elapsed().as_secs_f32().min(0.1);
        self.last = Instant::now();
        self.t += dt;
        self.body.target = if self.stay.is_some() { GLAD } else { sad(self.t) };
        for _ in 0..((dt * 60.0).round() as usize).clamp(1, 6) {
            self.body.step(1.0 / 60.0);
        }
        let scale = ui.ctx().pixels_per_point();
        let (pw, ph) = ((w * scale) as i32 / 2 * 2, (h * scale) as i32 / 2 * 2);
        let ppu = ph as f32 / 0.70;
        // the window stays still while his head moves in it
        let (cx, cy) = (0, ((0.16 * cam().0 - 0.92 * cam().1) * ppu) as i32);
        let q = RECT { left: cx - pw / 2, right: cx + pw / 2, top: cy - ph / 2, bottom: cy + ph / 2 };
        if let Some(r) = &mut self.r {
            let mut s = Scene::default();
            app::levi_draws(&self.body, &self.wear, 16, 0.0, &mut s);
            if r.draw(q, ppu, &s, &self.body.solved.skin).is_ok() {
                let img = ColorImage::from_rgba_unmultiplied([pw as usize, ph as usize], &r.read(pw as u32, ph as u32));
                match &mut self.pic {
                    Some(t) => t.set(img, TextureOptions::LINEAR),
                    None => self.pic = Some(ui.ctx().load_texture("levi", img, TextureOptions::LINEAR)),
                }
            }
        }
        let p = ui.painter().with_clip_rect(rect);
        p.rect_filled(rect, 18, Color32::from_rgb(222, 231, 238));
        if let Some(t) = &self.pic {
            p.image(t.id(), rect, FULL, Color32::WHITE);
        }
        self.tears(&p, rect, q, ppu, scale);
        ui.ctx().request_repaint_after(Duration::from_millis(16));
    }

    /// They well up under each eye, run down his cheek, and fall.
    fn tears(&self, p: &Painter, rect: Rect, q: RECT, ppu: f32, scale: f32) {
        let fade = self.stay.map_or(1.0, |t| (1.0 - (self.t - t) * 3.0).max(0.0));
        if fade <= 0.0 {
            return;
        }
        let head = glam::Quat::from_rotation_y(self.body.yaw) * self.body.solved.rot[rig::b::HEAD];
        let at = |v: V3| {
            let (x, y) = (v.x * ppu - q.left as f32, (v.z * cam().0 - v.y * cam().1) * ppu - q.top as f32);
            rect.min + vec2(x, y) / scale
        };
        let size = rect.height() / 330.0;
        for s in 0..2 {
            let eye = self.body.joint(rig::b::EYE[s]);
            let out = if (head.inverse() * (eye - self.body.joint(rig::b::HEAD))).x > 0.0 { 1.0 } else { -1.0 };
            // down his cheek, in his head's own directions, so they stay on his face when it moves
            let path: Vec<Pos2> = (0..=12).map(|i| {
                let k = i as f32 / 12.0;
                at(eye + head * V3::new(out * (0.004 + 0.030 * k * k), -0.034 - 0.127 * k, 0.030 - 0.02 * k))
            }).collect();
            for (w, c) in [(5.0, Color32::from_rgba_unmultiplied(120, 190, 230, (70.0 * fade) as u8)), (2.0, Color32::from_rgba_unmultiplied(225, 244, 255, (120.0 * fade) as u8))] {
                p.add(Shape::line(path.clone(), Stroke::new(w * size, c)));
            }
            // brimming
            let brim = 0.85 + 0.15 * (self.t * 5.0 + s as f32).sin();
            p.add(Shape::ellipse_filled(path[0], vec2(8.0, 4.2) * size * brim, Color32::from_rgba_unmultiplied(170, 222, 250, (225.0 * fade) as u8)));
            p.circle_filled(path[0] + vec2(-2.6, -1.2) * size, 1.5 * size, Color32::from_white_alpha((245.0 * fade) as u8));
            const EVERY: f32 = 0.78;
            let clock = self.t + s as f32 * 0.37;
            for n in 0..5 {
                let age = clock % EVERY + n as f32 * EVERY;
                let born = clock - age;
                if born < 0.0 {
                    continue;
                }
                // no two the same size
                let big = 6.6 + 2.4 * ((clock / EVERY).floor() - n as f32 + s as f32 * 7.0).mul_add(2.399, 0.0).sin();
                let r = big * size * (age / 0.35).min(1.0);
                let k = ((age - 0.25).max(0.0) / 1.05).powf(1.5);
                if k < 1.0 {
                    let i = ((k * 12.0) as usize).min(11);
                    let c = path[i].lerp(path[i + 1], k * 12.0 - i as f32);
                    drop(p, c, r, path[i + 1] - path[i], fade);
                } else {
                    // off his chin and down
                    let f = age - 1.30;
                    let c = path[12] + vec2(out * 14.0 * f, 190.0 * f + 520.0 * f * f) * size;
                    drop(p, c, r, vec2(0.0, 1.0), fade);
                }
            }
        }
    }
}

impl Bye {
    /// It didn't work, so he comes home.
    fn back(&mut self) {
        if std::mem::take(&mut self.sent) && !win::running() {
            if let Ok(e) = std::env::current_exe() {
                let _ = std::process::Command::new(e).spawn();
            }
        }
    }
}

impl eframe::App for Bye {
    fn raw_input_hook(&mut self, ctx: &Context, raw: &mut eframe::egui::RawInput) {
        crate::house::pretend(ctx, raw);
    }
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        // and he's not out on the desktop, or he'd sit on the buttons
        if self.away.is_none_or(|t| t.elapsed() > Duration::from_secs(2)) {
            self.away = Some(Instant::now());
            win::send(&Cmd::Away);
        }
        // a moment to see how pleased he is
        if self.stay.is_some_and(|t| self.t - t > 1.5) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) && self.stay.is_none() {
            self.stay = Some(self.t);
        }
        CentralPanel::default().frame(Frame::new().fill(BG).inner_margin(20)).show(ctx, |ui| {
            self.face(ui, 400.0, 330.0);
            ui.add_space(12.0);
            ui.vertical_centered(|ui| {
                if self.stay.is_some() {
                    ui.label(bold("He's staying!", 28.0));
                    return;
                }
                ui.label(bold(TITLE, 28.0));
                let t = self.why.clone().unwrap_or_else(|| format!("This uninstalls Levi. His coins, toys and clothes go to the {BIN}. Photos you took of him stay in Pictures."));
                if let Some(n) = &mut self.packing {
                    ui.label(soft("Packing his things..."));
                    *n += 1;
                    ctx.request_repaint();
                    // drawn first, since this takes a moment
                    if *n > 2 {
                        self.packing = None;
                        match gone(&mut self.sent) {
                            Ok(()) => ctx.send_viewport_cmd(ViewportCommand::Close),
                            Err(e) => {
                                self.why = Some(e.into());
                                self.back();
                            }
                        }
                    }
                    return;
                }
                ui.label(soft(t));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    let z = vec2((ui.available_width() - 12.0) / 2.0, 48.0);
                    if ui.add_sized(z, Button::new(bold("Yes", 17.0)).corner_radius(12)).clicked() {
                        self.packing = Some(0);
                    }
                    let no = ui.add_sized(z, Button::new(bold("No", 17.0).color(Color32::WHITE)).fill(TAG).stroke(Stroke::NONE).corner_radius(12));
                    if ui.memory(|m| m.focused().is_none()) {
                        no.request_focus();
                    }
                    if no.clicked() {
                        self.stay = Some(self.t);
                    }
                });
            });
        });
    }
}

/// Everything he put on this computer. Pictures you took of him are yours, and stay in Pictures.
fn gone(sent: &mut bool) -> Result<(), &'static str> {
    let app = update::home_of().ok_or("Levi's program file couldn't be found. Nothing was removed.")?;
    let checking = std::env::var_os("LEVI_DATA").is_some();
    if !checking {
        win::shut_house();
    }
    // he saves on his way out, so his things go after he has
    *sent = win::send(&Cmd::Quit);
    let t = Instant::now();
    while win::running() {
        if t.elapsed() > Duration::from_secs(6) {
            return Err("Levi didn't close. Quit him from his menu, then try again. Nothing was removed.");
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let things = save::dir();
    if things.is_dir() && (checking || things.file_name().is_some_and(|n| n == "LeviScreen")) && !win::bin(&things) {
        return Err("Levi's files are open in another program. Close it, then try again. Nothing was removed.");
    }
    if !checking {
        win::autostart(false);
        win::listed(false);
        win::start_menu(false);
    }
    leave(&app);
    Ok(())
}
#[cfg(not(windows))]
fn leave(app: &Path) {
    // straight from the download there's nothing installed to remove
    if app.extension().is_some_and(|e| e == "app") {
        win::bin(app);
    }
}
/// A running program can't be deleted, so something small waits for this one to close.
#[cfg(windows)]
fn leave(app: &Path) {
    use std::os::windows::process::CommandExt;
    let sys = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into())).join("System32");
    for x in ["old", "new"] {
        let _ = std::fs::remove_file(app.with_extension(x));
    }
    let _ = std::process::Command::new(sys.join("cmd.exe"))
        .raw_arg(r#"/d /v:off /c "for /l %i in (1,1,40) do @if exist "%LEVI_GONE%" (del /f /q "%LEVI_GONE%" & ping -n 2 127.0.0.1 >nul)""#)
        .env("LEVI_GONE", app.to_string_lossy().replace('/', "\\"))
        .current_dir(&sys)
        .creation_flags(0x0800_0000)
        .spawn();
}
