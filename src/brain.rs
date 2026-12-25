//! What goes on in his head. A queue of small things to do (walk there, pick that up, sit a
//! while), refilled by `think` whenever it runs dry. Anything you do can interrupt it.

use crate::body::{self, wrap, Body, RUN, TROT, WALK};
use crate::catalog::{self, Cat, Does};
use crate::render::{cam, Q};
use crate::rig::{self, b, Pose};
use crate::save::{self, Cmd, Goal, Save, Stat};
use crate::sound::Snd;
use crate::wild;
use crate::world::{Hold, Noise, Photo, World, ROPE_N, TALL};
use glam::{Quat, Vec2, Vec3};
use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// hold a pose this long
    Be(Pose, f32),
    Go(Vec2, f32, f32),
    GoThing(u32, f32, f32),
    Face(Vec2),
    /// dig right through the screen here
    Tear(Vec2),
    Take(u32),
    Drop,
    Eat(u32, f32),
    /// after the cursor (or whatever's in your hand)
    Chase(f32),
    Pounce(Vec2, f32),
    Fetch(u32, f32),
    BringIt(f32),
    Tug(u32, f32),
    Zoom(f32),
    Dig(f32),
    Nap(f32),
    /// leap to a spot this high, over this many seconds
    Leap(Vec2, f32, f32),
    Spin(f32),
    Roll(f32),
    Scratch(f32),
    Shake(f32),
    Kill(f32),
    Bark(u32),
    Hearts(usize),
    Did(Stat, u32),
    Splash,
    Leaves(u32),
    /// off the side of the screen, to fetch something
    Leave(f32, bool),
    Haul(f32, f32),
    Bring(&'static str, f32),
    Hide(f32),
    Bath(u32, f32),
    CourseEnd(f32),
    Launch(u32),
    Stay,
    /// asked for this, did that instead ("" if he got it)
    Learn(&'static str, &'static str),
    Say(&'static str),
    Knock(u32),
    Wait(f32),
    Steal(Vec2, f32),
    /// eyes on whatever you're holding, for as long as you hold it
    Tempt(u32),
    /// after a wild animal: freeze, sneak, run it down
    Hunt(u32),
    Bite(u32),
    /// look what I got
    Trophy(u32),
}

/// Sitting on top of a window.
#[derive(Clone, Copy, Debug)]
pub struct Perch {
    pub hwnd: isize,
    pub dx: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Hiding {
    /// what's to the right of this edge shows (+1), or to the left (-1), or above it (0)
    pub side: f32,
    pub edge: f32,
    pub found: bool,
    pub step: Seek,
    /// seconds into this step, and how long it lasts
    t: f32,
    last: f32,
    at: Vec2,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Seek {
    Running,
    Away,
    Out,
}

#[derive(Default)]
struct Grip {
    at: Vec3,
    rotation: Quat,
    velocity: Vec3,
    elapsed: f32,
    release: Vec3,
}

pub struct Levi {
    pub body: Body,
    pub todo: VecDeque<Do>,
    /// seconds spent on the current thing
    t: f32,
    pub held: bool,
    pub parked: bool,
    /// down behind the bottom edge of the screen, with just his head over it (he's parked too)
    pub peek: bool,
    /// how far that edge has closed over him, 0..1
    pub dip: f32,
    /// ducking out of sight for a moment
    duck: f32,
    peek_dx: f32,
    pub perch: Option<Perch>,
    pub hiding: Option<Hiding>,
    pub mouth: Option<u32>,
    /// the animal he's caught, while it's in his mouth
    pub prey: Option<u32>,
    drip: f32,
    pub pet: f32,
    rub: f32,
    rub_dir: f32,
    pet_time: f32,
    pub asleep: bool,
    pub wet: f32,
    ignore: f32,
    tug: f32,
    look: Option<(Vec2, f32)>,
    idle: f32,
    last_idea: &'static str,
    voiced: Option<std::mem::Discriminant<Do>>,
    next_noise: f32,
    puffed: f32,
    course: Option<f32>,
    zed: f32,
    scratch: f32,
    from: Vec2,
    pub hidden: bool,
    zoom_at: Vec2,
    scrub: f32,
    fall_from: f32,
    grip: Grip,
    approach: Option<Vec2>,
    bite_time: f32,
    jump_origin: f32,
}

pub struct Game {
    pub w: World,
    pub l: Levi,
    pub s: Save,
    pub snd: Vec<Snd>,
    /// his hair's changed: have another look
    pub trim: bool,
    /// minutes since midnight, and the month
    pub clock: (f32, u32, u32),
    pub cursor_idle: f32,
    pub user_away: f32,
    /// the app fills these in when he asks
    pub want_photo: bool,
    pub photo_in: f32,
    pub present_in: f32,
    pub no_photos: bool,
    /// seconds until the next animal wanders in
    pub wild_in: f32,
    /// caught one: the app takes the picture
    pub trophy: Option<u32>,
    /// what the next hole he tears will look like
    pub next_rip: Option<u64>,
    /// is there anything in the album at all?
    pub has_photos: bool,
    pub dirty: bool,
    bark_in: f32,
    think_wait: f32,
    pub snap: bool,
    /// where he's taking your cursor, if he's allowed
    pub steal: Option<Vec2>,
    /// what he's saying, and for how long he's been saying it
    pub words: Option<(String, f32)>,
    /// how long the mouse has been resting on him
    over: f32,
    /// his card is open
    asked: bool,
    /// got the last trick wrong
    missed: bool,
}
/// How long he takes to say something.
pub fn saying(s: &str) -> f32 {
    2.4 + s.len() as f32 * 0.04
}

fn yaw_to(from: Vec2, to: Vec2) -> f32 {
    let d = to - from;
    d.x.atan2(d.y)
}

impl Levi {
    pub fn new(at: Vec2) -> Levi {
        Levi { body: Body::new(at), todo: VecDeque::new(), t: 0.0, held: false, parked: false, peek: false, dip: 0.0, duck: 0.0, peek_dx: 0.0, perch: None, hiding: None, mouth: None, prey: None, drip: 0.0, pet: 0.0, rub: 0.0, rub_dir: 0.0, pet_time: 0.0, asleep: false, wet: 0.0, ignore: 0.0, tug: 0.0, look: None, idle: 0.0, last_idea: "", voiced: None, next_noise: 0.0, puffed: 0.0, course: None, zed: 0.0, scratch: 0.0, from: at, hidden: false, zoom_at: at, scrub: 0.0, fall_from: 0.0, grip: Grip::default(), approach: None, bite_time: 0.0, jump_origin: 0.0 }
    }
    pub fn head(&self) -> Vec3 {
        self.body.joint(b::HEAD) + Vec3::Y * 0.2
    }
    fn set(&mut self, p: Pose) {
        self.body.target = p;
    }
}

/// Seconds of rubbing that earn a belly rub.
const FULL_RUB: f32 = 3.5;

impl Game {
    pub fn new(s: Save, seed: u64, screens: Vec<(crate::win::RECT, crate::win::RECT)>, ppu: f32) -> Game {
        let mut w = World::new(seed);
        w.screens = screens;
        w.ppu = ppu;
        let at = s.pos.map(|(x, z)| Vec2::new(x, z)).unwrap_or_else(|| {
            let r = w.screens.first().map_or((960.0, 900.0), |q| ((q.1.left + q.1.right) as f32 / 2.0, q.1.bottom as f32 - 60.0));
            w.to_floor(Vec2::new(r.0, r.1))
        });
        let at = w.clamp(at, 0.4, TALL);
        let mut g = Game { w, l: Levi::new(at), s, snd: vec![], trim: false, clock: (720.0, 6, 1), cursor_idle: 0.0, user_away: 0.0, want_photo: false, photo_in: 0.0, present_in: 0.0, no_photos: false, wild_in: 0.0, trophy: None, next_rip: None, has_photos: false, dirty: false, bark_in: 0.0, think_wait: 0.0, snap: false, steal: None, words: None, over: 0.0, asked: false, missed: false };
        g.l.parked = g.s.parked;
        if g.s.peek {
            (g.l.parked, g.l.peek, g.l.dip) = (true, true, 1.0);
            g.l.body.pos = g.peek_spot(at.x);
            g.l.body.replant();
        }
        g.photo_in = g.s.settings.photo_minutes * 60.0 * 0.25;
        g.present_in = 60.0 * 14.0;
        // the first one comes along before long
        let mut r = crate::world::Rng(seed.rotate_left(17) | 1);
        g.wild_in = 60.0 * if g.s.kills.is_empty() { r.range(9.0, 14.0) } else { r.range(14.0, 40.0) };
        for o in g.s.out.clone() {
            if let Some(k) = catalog::get(&o.id) {
                let p = g.w.clamp(Vec2::new(o.x, o.z), World::radius(k), 0.1);
                g.w.spawn(k, Vec3::new(p.x, World::radius(k), p.y));
            }
        }
        g
    }

    /// What goes in the save about where everything is.
    pub fn note(&mut self) {
        self.s.out = self.w.things.iter().filter(|t| !t.loose && !t.gone).map(|t| crate::save::Out { id: t.kind.id.into(), x: t.pos.x, z: t.pos.z }).collect();
        self.s.pos = Some((self.l.body.pos.x, self.l.body.pos.y));
        self.s.parked = self.l.parked;
        self.s.peek = self.l.peek;
        self.s.doing = self.doing();
        if crate::photos::DEV && !self.w.rips.is_empty() {
            self.s.doing += &format!(" [{}]", self.w.rips.len());
        }
    }

    pub fn doing(&self) -> String {
        let l = &self.l;
        if l.held {
            return "Being carried about".into();
        }
        if l.asleep {
            return "Fast asleep".into();
        }
        if l.pet > 0.0 {
            return "Being petted".into();
        }
        if l.peek {
            return "Peeking over the edge".into();
        }
        if l.parked {
            return "Staying put, like you asked".into();
        }
        match l.todo.front() {
            Some(Do::Hunt(_) | Do::Bite(_)) => "Hunting",
            Some(Do::Trophy(_)) => "Very pleased with himself",
            Some(Do::Chase(_)) | Some(Do::Pounce(..)) => "Hunting your cursor",
            Some(Do::Fetch(..)) => "Playing fetch",
            Some(Do::Eat(..)) => "Eating",
            Some(Do::Tug(..)) => "Winning at tug",
            Some(Do::Zoom(_)) => "Having the zoomies",
            Some(Do::Dig(_)) => "Digging",
            Some(Do::Tear(_)) => "Ripping up your screen",
            Some(Do::Hide(_)) => "Hiding. You can't see him",
            Some(Do::Haul(..)) | Some(Do::Leave(..)) => "Fetching something to show you",
            Some(Do::Bath(..)) => "In the bath",
            Some(Do::Tempt(_)) => "Watching what's in your hand",
            Some(Do::BringIt(_)) => "Bringing you something",
            _ => match l.last_idea {
                "nap" => "Settling down for a nap",
                "sit" | "lie" => "Taking it easy",
                "toy" => "Busy with a toy",
                _ => "Pottering about",
            },
        }
        .into()
    }

    // ---- asked by you ------------------------------------------------------------------------------

    fn clear(&mut self) {
        self.steal = None;
        self.l.todo.clear();
        self.l.t = 0.0;
        self.l.asleep = false;
        self.l.hidden = false;
        self.l.course = None;
        let bd = &mut self.l.body;
        (bd.shake, bd.shake_head, bd.chew, bd.paddle) = (0.0, 0.0, 0.0, 0.0);
        self.l.scratch = 0.0;
        self.l.bite_time = 0.0;
        self.l.approach = None;
        for p in &mut self.w.photos {
            p.hauled = false;
        }
        if let Some(h) = self.l.hiding.take() {
            // step out from behind whatever it was
            let p = self.l.body.pos;
            if h.side == 0.0 || (p.x - h.edge) * h.side < 0.4 {
                self.l.approach = Some(self.seen(h));
            }
        }
    }
    fn plan(&mut self, d: impl IntoIterator<Item = Do>) {
        self.clear();
        if self.l.peek || self.l.dip > 0.0 && self.l.body.pos.y > self.w.bottom(self.l.body.pos) + 0.1 {
            // out he hops first
            self.up();
            let p = self.l.body.pos;
            self.l.todo.push_back(Do::Leap(self.w.clamp(Vec2::new(p.x, self.w.bottom(p) - 0.3), 0.4, TALL), 0.45, 0.5));
        }
        self.l.todo.extend(d);
    }
    fn letgo(&mut self) {
        if let Some(c) = self.l.prey.take().and_then(|id| self.w.beast_mut(id)) {
            c.drop();
            let (id, p) = (c.id, c.pos);
            self.w.stain(id, p, 0.12);
            self.snd.push(Snd::Squish);
        }
        if let Some(id) = self.l.mouth.take() {
            let v = self.l.grip.release.clamp_length_max(5.0);
            if let Some(t) = self.w.get_mut(id) {
                if t.hold == Hold::Levi {
                    t.hold = Hold::Free;
                    self.w.kick(id, v, Vec3::ZERO);
                    if let Some(t) = self.w.get_mut(id) {
                        t.thrown = 0.0;
                    }
                }
            }
        }
    }
    fn up(&mut self) {
        self.l.parked = false;
        self.l.peek = false;
        self.l.perch = None;
    }

    /// One click on him: a pat on the head.
    pub fn pat(&mut self) {
        if self.l.hiding.is_some_and(|h| !h.found) {
            return self.click();
        }
        let at = self.l.head();
        self.w.hearts(at, 1);
        self.s.needs.love = (self.s.needs.love + 0.01).min(1.0);
        if !self.hint("rub", "Now rub me back and forth!") {
            self.hint("card", "Right-click me for treats and tricks!");
        }
        if !self.l.asleep && !self.l.parked && !self.busy() && self.l.mouth.is_none() {
            let me = self.l.body.pos;
            self.plan([Do::Face(me + Vec2::Y), Do::Be(Pose { wag: 1.0, wag_hz: 3.4, lid: 0.5, ear: -0.08, head_p: -0.15, ..rig::SIT }, 1.4)]);
        }
    }
    /// Something you couldn't have guessed. He says it once, ever.
    pub fn hint(&mut self, id: &str, s: &str) -> bool {
        let n = self.s.hints.entry(id.into()).or_insert(0);
        if *n > 0 || self.words.is_some() {
            return false;
        }
        *n += 1;
        self.dirty = true;
        self.tell(s);
        true
    }
    /// The card's open: he waits to hear what you want.
    pub fn attend(&mut self, on: bool) {
        self.asked = on;
        let wait = Do::Be(Pose { wag: 0.6, tongue: 0.3, jaw: 0.2, head_p: -0.12, ..rig::SIT }, 90.0);
        if on {
            if !self.l.asleep && !self.l.parked && !self.busy() && self.l.hiding.is_none() && !self.l.hidden && self.l.mouth.is_none() {
                let me = self.l.body.pos;
                self.plan([Do::Face(me + Vec2::Y), wait]);
            }
        } else if self.l.todo.back() == Some(&wait) {
            self.clear();
        }
    }
    /// A treat from you, eaten where he sits if that's where he's been told to stay.
    pub fn feed(&mut self, id: &str) {
        if self.s.needs.food >= 0.97 {
            return self.tell("I'm full! Maybe later.");
        }
        let Some(t) = self.take_out(id, false) else { return };
        if self.l.parked && !self.l.peek || !self.busy() {
            let me = self.l.body.pos;
            // on the side with more room
            let mid = self.w.screen_at(self.w.to_screen(Vec3::new(me.x, 0.0, me.y))).1;
            let side = if me.x * self.w.ppu < (mid.left + mid.right) as f32 / 2.0 { 1.0 } else { -1.0 };
            let to = self.w.clamp(me + Vec2::new(side * 0.5, 0.05), 0.1, 0.1);
            self.w.shove(t, Vec3::new(to.x, 0.12, to.y));
            self.letgo();
            self.plan([Do::Eat(t, 0.0)]);
        }
    }
    /// Get this toy out and start a game with it.
    pub fn play(&mut self, id: &str) {
        let Some(k) = catalog::get(id) else { return };
        let Some(t) = self.take_out(id, false) else { return };
        match k.does {
            Does::Rope => {
                self.hint("rope", "Drag one end and pull!");
                return;
            }
            Does::Laser | Does::Wand | Does::Bubbles => {
                self.hint("wave", "Pick it up and wave it about!");
                return;
            }
            _ if matches!(k.shape, catalog::Shape::Fixed(_)) => return,
            Does::WindUp | Does::Drive => {
                if self.w.get(t).is_some_and(|t| t.on <= 0.0) {
                    self.poke(t);
                }
                return;
            }
            _ => {}
        }
        self.up();
        self.letgo();
        let me = self.l.body.pos;
        let mid = self.w.screen_at(self.w.to_screen(Vec3::new(me.x, 0.0, me.y))).1;
        let side = if me.x * self.w.ppu < (mid.left + mid.right) as f32 / 2.0 { 1.0 } else { -1.0 };
        let v = Vec3::new(side * self.w.rng.range(3.0, 4.2), 3.6, self.w.rng.range(-1.2, 0.2));
        self.w.kick(t, v, Vec3::splat(5.0));
        self.snd.push(Snd::Bark);
        self.plan([Do::Fetch(t, 0.0)]);
    }
    /// How full the heart is while you rub him.
    pub fn rubbed(&self) -> Option<f32> {
        (self.l.pet > 0.0 && self.l.pet_time > 0.0 && !self.l.held).then(|| (self.l.pet_time / FULL_RUB).min(1.0))
    }

    /// Sit and stay, or up you get.
    pub fn click(&mut self) {
        if let Some(h) = &mut self.l.hiding {
            if h.step != Seek::Out {
                return;
            }
            if !h.found {
                h.found = true;
                let at = self.l.head();
                let _ = at;
                self.reward(Stat::Seek, 4);
                self.snd.push(Snd::Bark);
                let to = self.seen(*self.l.hiding.as_ref().unwrap());
                self.plan([Do::Leap(to, 0.35, 0.5), Do::Spin(0.6), Do::Be(rig::BOW, 1.2)]);
                self.l.approach = None;
                return;
            }
        }
        if self.l.parked {
            self.up();
            self.plan([Do::Be(rig::STRETCH, 1.1), Do::Be(rig::STAND, 0.4)]);
        } else {
            self.letgo();
            self.clear();
            self.l.parked = true;
            self.snd.push(Snd::Click);
        }
        self.dirty = true;
    }

    pub fn place(&mut self) {
        if self.l.parked {
            return self.click();
        }
        self.letgo();
        self.l.last_idea = "corner";
        let p = self.l.body.pos;
        let px = self.w.to_screen(Vec3::new(p.x, 0.0, p.y));
        let r = self.w.screen_at(px).1;
        // whichever corner is nearer
        let x = if px.x < (r.left + r.right) as f32 / 2.0 { r.left as f32 / self.w.ppu + 0.65 } else { r.right as f32 / self.w.ppu - 0.65 };
        let to = Vec2::new(x, self.w.bottom(p));
        self.plan([Do::Go(to, RUN * 0.8, 0.12), Do::Face(to + Vec2::new(if px.x < (r.left + r.right) as f32 / 2.0 { 0.6 } else { -0.6 }, 1.0)), Do::Stay]);
    }

    pub fn come(&mut self) {
        self.up();
        let to = self.beside_cursor(0.55);
        self.plan([Do::Go(to, TROT * 1.3, 0.25), Do::Face(self.w.to_floor(self.w.cursor)), Do::Be(Pose { wag: 0.9, wag_hz: 3.2, ..rig::SIT }, 3.0)]);
    }

    fn beside_cursor(&self, off: f32) -> Vec2 {
        let c = self.w.to_floor(self.w.cursor);
        let d = (self.l.body.pos - c).normalize_or(Vec2::X);
        self.w.clamp(c + d * off + Vec2::Y * 0.3, 0.4, TALL)
    }

    /// The bottom of the screen he's peeking over, in pixels.
    pub fn edge(&self) -> f32 {
        self.w.screen_at(self.w.to_screen(Vec3::new(self.l.body.pos.x, 0.95, self.l.body.pos.y))).1.bottom as f32
    }
    /// Where he sits so that only his head and shoulders show.
    fn peek_spot(&self, x: f32) -> Vec2 {
        let r = self.w.screen_at(self.w.to_screen(Vec3::new(x, 0.95, self.l.body.pos.y))).1;
        let (lo, hi) = (r.left as f32 / self.w.ppu + 0.26, r.right as f32 / self.w.ppu - 0.26);
        Vec2::new(x.clamp(lo, hi.max(lo)), (r.bottom as f32 / self.w.ppu + 0.33) / cam().0)
    }
    /// Go and peek over the bottom of the screen, from wherever he is.
    pub fn go_peek(&mut self) {
        self.letgo();
        self.clear();
        self.l.perch = None;
        (self.l.parked, self.l.peek, self.l.idle) = (true, true, 0.0);
        self.peek_dx();
        self.dirty = true;
    }
    fn peek_dx(&mut self) {
        self.l.peek_dx = self.l.body.pos.x - self.w.cursor.x / self.w.ppu;
    }
    /// A click while he's peeking: down he goes, and up again.
    pub fn boop(&mut self) {
        if self.l.duck <= 0.0 {
            self.l.duck = 1.0;
            self.l.idle = 0.0;
            self.l.asleep = false;
            self.snd.push(Snd::Click);
        }
    }
    /// Head and shoulders over the edge, watching you.
    fn peep(&mut self, dt: f32) {
        let held = self.l.held;
        let to = self.peek_spot(if held { self.w.cursor.x / self.w.ppu + self.l.peek_dx } else { self.l.body.pos.x });
        let was = self.l.duck;
        self.l.duck = (was - dt / 1.1).max(0.0);
        if was > 0.0 && self.l.duck == 0.0 {
            let at = self.l.head();
            self.w.hearts(at, 1);
        }
        if !held {
            self.sit_tight(dt);
        }
        let l = &mut self.l;
        let hide = (PI * l.duck).sin().powf(0.7) * 0.95 + if l.asleep { 0.10 } else { 0.0 };
        let d = to + Vec2::Y * hide - l.body.pos;
        // a walk down if he's far off, a quick slide if he's there
        let far = d.y > 0.5 && l.duck <= 0.0 && !held;
        l.body.vel = if held { (d * 14.0).clamp_length_max(14.0) } else { (d * 9.0).clamp_length_max(if far { RUN * 0.8 } else { 4.2 }) };
        l.body.turn(if far { d.x.atan2(d.y) } else { 0.0 }, 7.0, dt);
        if far {
            l.set(rig::STAND);
            l.idle = 0.0;
        } else {
            let t = l.body.target;
            // sat up straight the whole time; only his face does anything
            let mut p = Pose { head_p: t.head_p, head_y: t.head_y * 0.6, head_r: t.head_r, jaw: t.jaw, tongue: t.tongue, lid: t.lid, ..rig::SIT };
            if l.asleep {
                (p.lid, p.head_p, p.head_r, p.head_y) = (1.0, 0.25, 0.12, 0.0);
            } else if held {
                (p.head_p, p.head_r, p.lid, p.jaw, p.tongue) = (-0.05, (-d.x * 0.5).clamp(-0.35, 0.35), 0.05, 0.25, 0.4);
            }
            l.set(p);
        }
        if d.length() > 0.004 {
            l.body.motion = 1.0;
        }
    }

    pub fn pick_up(&mut self) {
        (self.l.pet, self.l.pet_time, self.l.rub) = (0.0, 0.0, 0.0);
        if self.l.peek {
            // slide him along; pull him up to have him out
            self.l.held = true;
            (self.l.duck, self.l.idle, self.l.asleep) = (0.0, 0.0, false);
            self.peek_dx();
            return;
        }
        self.letgo();
        self.clear();
        self.up();
        self.l.held = true;
        self.snd.push(Snd::Whine);
    }

    /// Let go of him. `ledge` is a window top under his paws, if there is one.
    pub fn put_down(&mut self, ledge: Option<(isize, f32, f32)>) {
        self.l.held = false;
        self.l.body.paddle = 0.0;
        if self.l.peek {
            self.dirty = true;
            return;
        }
        let bd = &mut self.l.body;
        if let Some((hwnd, left, top)) = ledge {
            let px = bd.pos.x * self.w.ppu;
            self.l.perch = Some(Perch { hwnd, dx: px - left });
            self.l.parked = true;
            self.l.approach = Some(self.w.to_floor(Vec2::new(px, top + 0.06 * self.w.ppu)));
            self.snd.push(Snd::Thud);
            self.dirty = true;
            return;
        }
        let bottom = self.w.bottom(bd.pos);
        let parked = bd.pos.y > bottom - 0.55;
        let mut place = self.w.clamp(bd.pos,0.4,TALL);
        if parked {
            place.y = bottom;
            self.l.parked = true;
        }
        self.l.approach = Some(place);
        self.l.fall_from = bd.y;
        self.l.todo.push_back(Do::Shake(0.7));
        self.dirty = true;
    }

    /// His window moved, or went away.
    pub fn perch_moved(&mut self, rect: Option<(f32, f32)>) {
        let Some(p) = self.l.perch else { return };
        match rect {
            Some((left, top)) => {
                let to = self.w.to_floor(Vec2::new(left + p.dx, top + 0.06 * self.w.ppu));
                let bd = &mut self.l.body;
                if to.distance(bd.pos) > 0.001 {
                    self.l.approach = Some(to);
                    bd.motion = 1.0;
                }
            }
            None => {
                self.l.perch = None;
                self.l.parked = false;
                let (s, c) = cam();
                let bd = &mut self.l.body;
                let to = self.w.clamp(bd.pos + Vec2::Y * (0.9*c/s),0.4,TALL);
                self.l.approach = None;
                self.l.todo.push_back(Do::Leap(to,0.20,0.58));
                self.l.todo.push_back(Do::Shake(0.6));
                self.snd.push(Snd::Whine);
            }
        }
    }

    pub fn tell(&mut self, s: &str) {
        self.words = Some((s.into(), 0.0));
    }

    pub fn reward(&mut self, stat: Stat, base: u32) {
        let base = if stat == Stat::Dig && self.s.wearing.contains_key("backpack") { base + 2 } else { base };
        let goals = self.s.goals.iter().filter(|g| g.paid).count();
        let n = self.s.did(stat, base);
        self.s.bond = (self.s.bond + 0.0025).min(1.0);
        let at = self.l.head();
        self.w.coins(at, n);
        if self.s.goals.iter().filter(|g| g.paid).count() > goals {
            self.snd.push(Snd::Cheer);
        } else if n > 0 {
            self.snd.push(Snd::Coin);
        }
        self.dirty = true;
    }

    pub fn command(&mut self, c: Cmd) {
        self.dirty = true;
        match c {
            Cmd::Buy(id) => {
                if self.s.buy(&id, self.clock.1).is_ok() {
                    self.snd.push(Snd::Buy);
                    let k = catalog::get(&id).unwrap();
                    match k.cat {
                        Cat::Wear => {
                            let c = catalog::dye(&id).unwrap_or(1);
                            self.wear(&id, c);
                        }
                        Cat::Toy | Cat::Home if self.w.find(&id).is_none() => {
                            self.take_out(&id, false);
                        }
                        _ => {}
                    }
                }
            }
            Cmd::TakeOut(id, held) => {
                self.take_out(&id, held);
            }
            Cmd::PutAway(id) => {
                if let Some(t) = self.w.find(&id) {
                    self.put_away(t);
                }
            }
            Cmd::PutAllAway => {
                for id in self.w.wild.iter().filter(|c| c.is == wild::Is::Down).map(|c| c.id).collect::<Vec<_>>() {
                    self.w.clean(id);
                }
                for id in self.w.things.iter().map(|t| t.id).collect::<Vec<_>>() {
                    self.put_away(id);
                }
            }
            Cmd::Wear(id, c) => self.wear(&id, c),
            Cmd::TakeOff(id) => {
                self.s.wearing.remove(&id);
            }
            Cmd::Settings(st) => {
                if !st.photos {
                    self.photo_in = f32::MAX;
                } else if st.photo_minutes != self.s.settings.photo_minutes || !self.s.settings.photos {
                    self.photo_in = st.photo_minutes * 60.0;
                }
                self.s.settings = st;
            }
            Cmd::Trick(id) => self.trick(&id),
            Cmd::Come => self.come(),
            Cmd::Place => self.place(),
            Cmd::Peek => self.go_peek(),
            Cmd::Hair(big) => {
                self.trim = true;
                if big && !self.l.held && !self.l.peek {
                    self.up();
                    self.l.todo.push_back(Do::Shake(1.2));
                }
            }
            Cmd::Bath => self.bath(),
            Cmd::Course => self.course(),
            Cmd::Seek => {
                self.up();
                self.letgo();
                self.plan([Do::Hide(60.0)]);
            }
            Cmd::Dig => {
                self.up();
                self.letgo();
                // two's plenty: the older one's mended to make room
                let torn: Vec<u32> = self.w.rips.iter().filter(|r| r.is == crate::rip::Is::Torn).map(|r| r.id).collect();
                if torn.len() > 1 {
                    self.mend(torn[0]);
                }
                self.plan([]);
                self.idea("dig");
            }
            Cmd::PhotoNow => {
                // asked for by name, so it doesn't wait for a good moment
                if self.has_photos {
                    self.photo_in = self.s.settings.photo_minutes * 60.0;
                    self.up();
                    self.clear();
                    self.idea("photo");
                }
            }
            Cmd::Stray(id) => self.stray(&id),
            Cmd::Surprise(d, what) => self.surprise(&d, &what),
            Cmd::PhotoMode => self.snap = true,
            Cmd::Quit | Cmd::Show | Cmd::Away | Cmd::Box(..) => {}
            // checks only, never on a real save
            Cmd::Dev(d) if std::env::var_os("LEVI_DATA").is_some() => self.dev(&d),
            Cmd::Dev(_) => {}
        }
    }

    fn dev(&mut self, d: &str) {
        let (a, v) = d.split_once(' ').unwrap_or((d, ""));
        match a {
            "coins" => self.s.coins += v.parse::<u32>().unwrap_or(1000),
            "do" => {
                self.up();
                self.clear();
                self.idea(Box::leak(v.to_string().into_boxed_str()));
            }
            "all" => {
                for i in catalog::ITEMS {
                    self.s.owned.entry(i.id.into()).or_insert(1);
                }
            }
            // mouse x y seconds down; x and y can be "levi" or a toy's name
            "mouse" => {
                let f: Vec<&str> = v.split(' ').collect();
                let n = |i: usize| f.get(i).and_then(|x| x.parse::<f32>().ok());
                let at = match n(0) {
                    Some(x) => Vec2::new(x, n(1).unwrap_or(0.0)),
                    None if f[0] == "body" => self.w.wild.iter().find(|c| c.is == wild::Is::Down).map_or(self.w.cursor, |c| self.w.to_screen(c.at())),
                    None if f[0] == "rip" => self.w.rips.last().map_or(self.w.cursor, |r| self.w.to_screen(Vec3::new(r.at.x, 0.0, r.at.y))),
                    None if f[0] == "levi" => self.w.to_screen(self.l.body.joint(b::SPINE)),
                    None => self.w.find(f[0]).and_then(|i| self.w.get(i)).map_or(self.w.cursor, |t| self.w.to_screen(t.pos)),
                };
                crate::pretend::slide((at.x, at.y), n(2).unwrap_or(0.0), n(3) == Some(1.0));
            }
            "present" => self.present_in = 0.0,
            "throw" => {
                if let Some(id) = self.w.find(v) {
                    let away = Vec2::from_angle(self.w.rng.range(0.0, TAU)) * 5.0;
                    self.w.kick(id, Vec3::new(away.x, 4.0, away.y), Vec3::splat(3.0));
                }
            }
            "need" => {
                let mut f = v.split(' ');
                let (n, x) = (f.next().unwrap_or(""), f.next().and_then(|x| x.parse().ok()).unwrap_or(0.5));
                match n {
                    "energy" => self.s.needs.energy = x,
                    "food" => self.s.needs.food = x,
                    _ => self.s.needs.fun = x,
                }
            }
            _ => {}
        }
    }

    fn wear(&mut self, id: &str, c: usize) {
        if self.s.has(id) == 0 {
            return;
        }
        let slot = catalog::slot(id);
        self.s.wearing.retain(|k, _| catalog::slot(k) != slot);
        self.s.wearing.insert(id.into(), c);
        self.l.body.motion = 1.0;
        if !self.l.parked && self.l.todo.is_empty() {
            self.plan([Do::Spin(0.7), Do::Be(rig::SIT, 1.5)]);
        }
    }

    /// Dropped back in the box by hand.
    pub fn stow(&mut self, id: u32) {
        self.put_away(id);
        self.snd.push(Snd::Thud);
        self.dirty = true;
    }

    fn put_away(&mut self, id: u32) {
        if self.l.mouth == Some(id) {
            self.l.mouth = None;
        }
        if let Some(t) = self.w.get(id) {
            // uneaten food goes back in the cupboard
            if t.kind.cat == Cat::Food && t.wear < 0.05 && !t.loose {
                *self.s.owned.entry(t.kind.id.into()).or_insert(0) += 1;
            }
            let at = t.pos + Vec3::Y * 0.1;
            self.w.burst(at, 8, Q::Glow, [0.8, 0.8, 0.85, 0.5], 0.05, 0.6);
        }
        self.w.remove(id);
    }

    pub fn take_out(&mut self, id: &str, held: bool) -> Option<u32> {
        let k = catalog::get(id)?;
        if k.cat == Cat::Wear || self.s.has(id) == 0 && !self.s.finds.contains(id) {
            return None;
        }
        if k.cat == Cat::Food {
            *self.s.owned.get_mut(id)? -= 1;
        } else if let Some(t) = self.w.find(id) {
            if held {
                self.w.remove(t);
            } else {
                return Some(t);
            }
        }
        // a dozen loose things is plenty: the oldest goes back in the box
        if self.w.things.iter().filter(|t| !t.gone).count() >= 12 {
            if let Some(old) = self.w.things.iter().filter(|t| t.hold == Hold::Free && t.kind.cat != Cat::Home).max_by(|a, b| a.age.total_cmp(&b.age)).map(|t| t.id) {
                self.put_away(old);
            }
        }
        let r = World::radius(k);
        let at = if held {
            self.w.to_floor(self.w.cursor)
        } else {
            // beside him, not on top of him or anything else
            let mut p = self.l.body.pos;
            for _ in 0..24 {
                let a = self.w.rng.range(0.0, TAU);
                let far = 0.75 + r + self.w.rng.range(0.0, 0.9);
                p = self.w.clamp(self.l.body.pos + Vec2::from_angle(a) * far, r + 0.1, TALL * 0.8);
                let clear = self.w.things.iter().all(|t| Vec2::new(t.pos.x, t.pos.z).distance(p) > r + World::radius(t.kind)) && p.distance(self.l.body.pos) > 0.45 + r * 0.7;
                if clear {
                    break;
                }
            }
            p
        };
        let t = self.w.spawn(k, Vec3::new(at.x, if held { 0.45 } else { r + 0.5 }, at.y));
        if held {
            if let Some(t) = self.w.get_mut(t) {
                t.hold = Hold::Cursor;
            }
        } else {
            self.w.burst(Vec3::new(at.x, 0.15, at.y), 8, Q::Glow, [0.85, 0.85, 0.9, 0.5], 0.05, 0.7);
        }
        Some(t)
    }

    /// A toy was clicked without being dragged.
    pub fn poke(&mut self, id: u32) {
        let Some(t) = self.w.get_mut(id) else { return };
        match t.kind.does {
            Does::WindUp => {
                t.on = 9.0;
                self.snd.push(Snd::Wind);
            }
            Does::Drive => t.on = if t.on > 0.0 { 0.0 } else { 1e9 },
            Does::Sprinkler => t.on = if t.on > 0.0 { 0.0 } else { 25.0 },
            Does::Launch => self.launch(id),
            Does::Squeak => {
                self.snd.push(Snd::Squeak);
                self.w.kick(id, Vec3::Y * 1.2, Vec3::splat(1.0));
                if let Some(t) = self.w.get_mut(id) {
                    t.thrown = 0.0;
                }
                if !self.l.parked && !self.busy() {
                    let p = self.at(id);
                    self.plan([Do::Face(p), Do::Be(Pose { head_r: 0.35, ear: 0.3, ..rig::STAND }, 0.9), Do::GoThing(id, TROT, 0.35)]);
                }
            }
            Does::Honk => self.snd.push(Snd::Honk),
            _ => {
                // a torn plush gets stitched up
                if t.wear > 0.3 {
                    t.wear = 0.0;
                    let p = t.pos;
                    self.w.burst(p, 10, Q::Sparkle, [1.0, 0.95, 0.6, 1.0], 0.03, 0.9);
                    self.w.say(p + Vec3::Y * 0.2, "Good as new", [1.0, 0.95, 0.7, 1.0]);
                } else if t.kind.cat == Cat::Toy {
                    self.w.kick(id, Vec3::Y * 1.3, Vec3::splat(1.5));
                    if let Some(t) = self.w.get_mut(id) {
                        t.thrown = 0.0;
                    }
                    self.hint("throw", "Drag it and let go to throw it!");
                }
            }
        }
    }

    /// Somewhere to settle that isn't on top of what you're doing: usually along the bottom.
    fn aside(&mut self, me: Vec2) -> Vec2 {
        let low = self.w.bottom(me);
        if low - me.y < 0.9 || self.w.rng.chance(0.2) { me } else { self.w.clamp(Vec2::new(me.x, low - 0.15), 0.4, TALL) }
    }

    fn launch(&mut self, id: u32) {
        let Some(t) = self.w.get(id) else { return };
        let at = t.pos + Vec3::new(0.0, 0.24, 0.22);
        let ball = match self.w.find("tennis_ball") {
            Some(b) if self.w.get(b).is_some_and(|t| t.hold == Hold::Free) => b,
            _ => match self.take_out("tennis_ball", false) {
                Some(b) => b,
                None => return,
            },
        };
        let k = catalog::get("tennis_ball").unwrap();
        let was = self.w.get(ball).map(|t| t.kind.id);
        if was.is_some() {
            self.w.remove(ball);
            let b = self.w.spawn(k, at);
            let x = self.w.rng.range(-3.5, 3.5);
            let p = self.w.to_screen(at);
            let (m, _) = self.w.screen_at(p);
            // away from whichever edge is close
            let dz = if p.y > (m.top + m.bottom) as f32 / 2.0 { -5.5 } else { 5.0 };
            self.w.kick(b, Vec3::new(x, 5.2, dz), Vec3::splat(5.0));
            self.w.burst(at, 8, Q::Glow, [0.9, 0.9, 0.95, 0.6], 0.05, 0.9);
            self.snd.push(Snd::Launch);
        }
    }

    pub fn trick(&mut self, id: &str) {
        let Some(tr) = catalog::TRICKS.iter().find(|t| t.id == id) else { return };
        if self.l.asleep {
            self.l.asleep = false;
        }
        let stay = (self.l.parked || self.l.todo.contains(&Do::Stay)) && !self.l.peek && self.l.perch.is_none();
        self.up();
        self.letgo();
        let know = self.s.tricks.get(id).copied().unwrap_or(0.0);
        // he does it for you, not for the mouse; some are better from the side
        let me = self.l.body.pos;
        let face = me + Vec2::new(match tr.id { "bow" | "roll" | "dead" => 0.9, "beg" | "paw" => 0.4, _ => 0.0 }, 1.0);
        // early on he often gives you something else entirely, but never twice running
        let got = self.missed || self.w.rng.chance(0.5 + know * 0.5);
        self.missed = !got;
        let mut d = vec![Do::Face(face)];
        let mut did = "";
        if !got {
            let mut wrong = vec![("", Do::Be(Pose { head_r: 0.45, ear: 0.2, ..rig::SIT }, 1.6), "Hmm? What was that?"), ("speak", Do::Bark(1), "That was a bark. Not quite!"), ("bow", Do::Be(rig::BOW, 1.1), "That was a bow. Not quite!"), ("", Do::Scratch(1.4), "Just a scratch. Not quite!")];
            wrong.retain(|w| w.0 != tr.id);
            let w = wrong.swap_remove(self.w.rng.below(wrong.len()));
            d.push(w.1);
            did = w.2;
        } else {
            match tr.id {
                "paw" => d.extend([Do::Be(rig::SIT, 0.5), Do::Be(rig::PAW, 1.5), Do::Be(rig::SIT, 0.5)]),
                "spin" => d.push(Do::Spin(0.75)),
                "speak" => d.extend([Do::Be(rig::SIT, 0.4), Do::Bark(1)]),
                "beg" => d.extend([Do::Be(rig::SIT, 0.4), Do::Be(rig::BEG, 1.8), Do::Be(rig::SIT, 0.3)]),
                "roll" => d.extend([Do::Be(rig::LIE, 0.6), Do::Roll(1.3), Do::Be(rig::LIE, 0.3)]),
                "bow" => d.push(Do::Be(rig::BOW, 1.5)),
                _ => d.extend([Do::Be(rig::STAND, 0.25), Do::Be(rig::DEAD, 2.8)]),
            }
        }
        d.push(Do::Learn(tr.id, did));
        d.push(Do::Be(if got { Pose { wag: 1.0, wag_hz: 3.4, tongue: 0.4, jaw: 0.25, ..rig::SIT } } else { rig::SIT }, 2.2));
        if stay {
            d.push(Do::Stay);
        }
        self.plan(d);
    }

    fn bath(&mut self) {
        if self.s.has("kiddie_pool") == 0 {
            return self.tell("Get the Kiddie Pool in the Shop first!");
        }
        self.up();
        self.letgo();
        let Some(id) = self.w.having(Does::Pool).or_else(|| self.take_out("kiddie_pool", false)) else { return };
        let at = self.at(id);
        self.l.scrub = 0.0;
        self.plan([Do::GoThing(id, TROT, 0.85), Do::Leap(at, 0.35, 0.5), Do::Splash, Do::Bath(id, 40.0)]);
    }

    fn course(&mut self) {
        if self.s.has("agility_jump") == 0 {
            return self.tell("Get the Agility Jump in the Shop first!");
        }
        self.up();
        self.letgo();
        for id in ["agility_jump", "tunnel"] {
            if self.s.has(id) > 0 && self.w.find(id).is_none() {
                self.take_out(id, false);
            }
        }
        let mut obs: Vec<(u32, Does, Vec2)> = self.w.things.iter().filter(|t| matches!(t.kind.does, Does::Jump | Does::Tunnel)).map(|t| (t.id, t.kind.does, Vec2::new(t.pos.x, t.pos.z))).collect();
        obs.sort_by(|a, b| a.2.x.total_cmp(&b.2.x));
        let mut d = vec![];
        for _ in 0..2 {
            for &(id, does, p) in &obs {
                d.extend(self.obstacle(id, does, p, RUN * 0.85));
            }
            obs.reverse();
        }
        d.push(Do::CourseEnd(0.0));
        d.extend([Do::Leap(self.l.body.pos, 0.3, 0.45), Do::Be(rig::BOW, 1.2)]);
        self.plan(d);
        self.l.course = Some(0.0);
    }

    fn obstacle(&mut self, id: u32, does: Does, p: Vec2, speed: f32) -> Vec<Do> {
        let me = self.l.body.pos;
        if does == Does::Tunnel {
            let s = if me.x < p.x { -1.0 } else { 1.0 };
            let (a, z) = (self.w.clamp(p + Vec2::X * s * 0.95, 0.35, TALL), self.w.clamp(p - Vec2::X * s * 0.95, 0.35, TALL));
            vec![Do::Go(a, speed, 0.15), Do::Go(z, speed, 0.15)]
        } else {
            let s = if me.y < p.y { -1.0 } else { 1.0 };
            let (a, z) = (self.w.clamp(p + Vec2::Y * s * 0.75, 0.35, TALL), self.w.clamp(p - Vec2::Y * s * 0.75, 0.35, TALL));
            let skill = self.s.stats.get(&Stat::Course).copied().unwrap_or(0) as f32;
            let clean = self.w.rng.chance(0.7 + (skill * 0.02).min(0.27));
            let mut v = vec![Do::Go(a, speed, 0.12), Do::Leap(z, if clean { 0.52 } else { 0.30 }, 0.62)];
            if !clean {
                v.insert(1, Do::Knock(id));
            }
            v
        }
    }

    fn at(&self, id: u32) -> Vec2 {
        self.w.get(id).map_or(self.l.body.pos, |t| Vec2::new(t.pos.x, t.pos.z))
    }
    /// Is he in the middle of something you started?
    pub fn busy(&self) -> bool {
        self.l.held || self.l.course.is_some() || self.l.todo.iter().any(|d| matches!(d, Do::Haul(..) | Do::Leave(..) | Do::Bring(..) | Do::Bath(..) | Do::Learn(..) | Do::Hide(_) | Do::Eat(..) | Do::Stay | Do::Tug(..) | Do::Hunt(_) | Do::Bite(_) | Do::Trophy(_)) || self.l.prey.is_some())
    }

    // ---- every frame ----------------------------------------------------------------------------------

    pub fn update(&mut self, dt: f32) {
        self.needs(dt);
        self.petting(dt);
        if let Some(w) = &mut self.words {
            w.1 += dt;
            if w.1 > saying(&w.0) {
                self.words = None;
            }
        }
        self.l.t += dt;
        let was = self.l.body.pos;
        let old_v = self.l.body.vel;
        self.l.look = None;
        self.l.body.stiff = 9.0;
        self.l.body.breath_hz = 0.38;
        self.l.wet = (self.l.wet - dt * 0.02).max(0.0);
        let puffed = ((0.35 - self.s.needs.energy) * 2.0).clamp(0.0, 1.0);
        let ran = self.l.body.vel.length() > 2.0;
        let pant = if self.l.asleep || self.l.mouth.is_some() || self.l.prey.is_some() { 0.0 } else if ran { 0.8 } else { puffed * 0.7 };
        self.l.body.pant += (pant - self.l.body.pant) * (1.0 - (-dt * if pant > self.l.body.pant { 1.5 } else { 0.35 }).exp());
        self.bark_in -= dt;
        if let Some(c) = &mut self.l.course {
            *c += dt;
        }
        let dip = self.l.dip;
        self.l.dip = (dip + dt * if self.l.peek { 5.0 } else { -3.0 }).clamp(0.0, 1.0);
        if self.l.dip != dip {
            self.l.body.motion = 1.0;
        }
        if self.l.held {
            self.carried(dt);
        } else if self.l.body.y > 0.0 && !matches!(self.l.todo.front(), Some(Do::Leap(..))) {
            // falling
            let bd = &mut self.l.body;
            bd.vel *= (-dt*8.0).exp();
            bd.vy -= crate::world::G * dt;
            bd.y += bd.vy * dt;
            bd.target = rig::STAND;
            if bd.y <= 0.0 {
                bd.y = 0.0;
                bd.land(-bd.vy);
                bd.vy = 0.0;
                self.snd.push(Snd::Thud);
            }
        } else if self.l.pet > 0.0 && !matches!(self.l.todo.front(), Some(Do::Bath(..))) {
            self.enjoy(dt);
        } else {
            self.prowl();
            self.notice();
            if let Some(d) = self.l.todo.front().cloned() {
                if self.act(&d, dt) {
                    self.l.t = 0.0;
                    if self.l.todo.front() == Some(&d) || matches!((&d, self.l.todo.front()), (Do::Tug(..), Some(Do::Tug(..)))) {
                        self.l.todo.pop_front();
                    }
                }
            } else if self.l.peek {
                self.peep(dt);
            } else if self.l.parked {
                self.sit_tight(dt);
            } else {
                self.l.body.vel *= (-dt * 9.0).exp();
                self.l.set(rig::STAND);
                self.think_wait -= dt;
                if self.think_wait <= 0.0 {
                    self.think_wait = 0.25;
                    self.think();
                }
            }
        }
        if let Some(to) = self.l.approach {
            let bd = &mut self.l.body;
            let error = to-bd.pos;
            bd.vel = (error*8.0).clamp_length_max(4.2);
            if error.length() < 0.003 { self.l.approach = None; }
        }
        // whatever he's up to, all of him stays below the top of the screen
        if !self.l.held && self.l.perch.is_none() {
            let p = self.l.body.pos;
            let top = self.w.top(p, TALL + self.l.body.y * 0.9);
            if p.y < top {
                self.l.body.pos.y = top.min(p.y + dt * 3.5);
            }
        }
        self.gaze(dt);
        if self.l.mouth.is_some() || self.l.prey.is_some() {
            self.l.body.target.jaw = self.l.body.target.jaw.max(0.28);
        }
        // Interruptions may change the desired speed abruptly. The paws and
        // centre of mass should still decelerate together.
        if !self.l.held && !matches!(self.l.todo.front(),Some(Do::Leap(..))) {
            self.l.body.vel = old_v + (self.l.body.vel-old_v).clamp_length_max(15.0*dt);
        }
        self.l.body.step(dt);
        if self.l.body.step_sound && self.l.body.vel.length() > 0.4 {
            self.snd.push(Snd::Paw(self.l.body.vel.length()));
        }
        self.l.puffed = if self.l.body.vel.length() > 2.2 { self.l.puffed + dt } else { (self.l.puffed - dt * 0.1).max(0.0) };
        let solid = !self.l.held && !self.l.peek && !self.l.hidden && self.l.perch.is_none() && self.l.mouth.is_none() && !matches!(self.l.todo.front(), Some(Do::Fetch(..) | Do::Take(_) | Do::Eat(..)));
        let (pos, y, yaw) = (self.l.body.pos, self.l.body.y, self.l.body.yaw);
        self.w.step(dt, pos, y, yaw, solid);
        // Apply the mouth constraint after physics, including on a rope bead.
        if let Some(id) = self.l.mouth {
            let (p,q) = self.l.body.mouth();
            if let Some(t) = self.w.get(id) {
                let grip = &mut self.l.grip;
                let before = self.w.bead(t,t.bite);
                grip.elapsed += dt;
                let u = (grip.elapsed / 0.20).min(1.0);
                let start = grip.at + grip.velocity * (grip.elapsed.min(0.20)*(1.0-u*0.5));
                let v = (pos-was)/dt.max(1e-4);
                self.w.carry(id,p,q,Vec3::new(v.x,0.0,v.y),start,grip.rotation,body::smooth(u));
                let t = self.w.get(id).unwrap();
                grip.release = (self.w.bead(t,t.bite)-before)/dt.max(1e-4);
            } else { self.l.mouth=None; }
        }
        self.beasts(dt);
        self.w.step_rips(dt);
        self.happenings();
    }

    /// From the site, to everybody. Your own settings still have the last word.
    pub fn surprise(&mut self, d: &str, what: &str) {
        let st = &self.s.settings;
        if st.calm || self.quiet_now() || self.l.hidden {
            return;
        }
        if d == "animal" {
            if st.wild && self.w.wild.iter().filter(|c| c.alive()).count() < 3 {
                self.stray(what);
            }
            return;
        }
        if self.l.parked || self.l.held || self.l.peek || self.l.prey.is_some() {
            return;
        }
        let id = match d {
            "photo" if st.photos => return self.command(Cmd::PhotoNow),
            // already here and waiting off the side
            "image" if st.photos => "photo",
            "come" => return self.come(),
            "zoom" => "zoom",
            "bark" => "bark",
            "nap" => "nap",
            "roll" => "roll",
            _ => return,
        };
        self.up();
        self.clear();
        self.idea(id);
    }
    /// Something for him to chase comes in from the side.
    pub fn stray(&mut self, id: &str) {
        let kind = wild::get(id).unwrap_or_else(|| {
            let mut n = self.w.rng.f() * wild::KINDS.iter().map(|k| k.often).sum::<f32>();
            wild::KINDS.iter().find(|k| { n -= k.often; n <= 0.0 }).unwrap_or(&wild::KINDS[0])
        });
        let me = self.l.body.pos;
        self.w.stray(kind, me);
        self.wild_in = 60.0 * self.w.rng.range(25.0, 60.0);
    }
    /// The animals' own time: when they turn up, and the one he's holding.
    fn beasts(&mut self, dt: f32) {
        let st = &self.s.settings;
        let about = !self.l.parked && !self.l.held && !self.l.hidden && self.user_away < 60.0;
        if st.wild && !st.calm && about {
            self.wild_in -= dt;
            if self.wild_in <= 0.0 && !self.busy() && !self.quiet_now() && self.w.wild.is_empty() {
                self.stray("");
            }
        }
        if self.w.wild.is_empty() && self.w.stains.is_empty() {
            return;
        }
        if let Some(id) = self.l.prey {
            let (p, q) = self.l.body.mouth();
            match self.w.beast_mut(id) {
                Some(c) => c.carry(p, q),
                None => self.l.prey = None,
            }
            // it leaves a trail
            self.l.drip -= dt * (0.5 + self.l.body.vel.length());
            if self.l.drip < 0.0 {
                self.l.drip = self.w.rng.range(0.25, 0.7);
                let r = self.w.rng.range(0.022, 0.045);
                self.w.stain(id, Vec2::new(p.x, p.z), r);
            }
        }
        let hand = self.w.hand(0.5);
        for c in self.w.wild.iter_mut().filter(|c| c.by_hand) {
            c.carry(hand, Quat::IDENTITY);
        }
        let after = match self.l.todo.front() {
            Some(Do::Hunt(id) | Do::Bite(id)) => Some(*id),
            Some(Do::Leap(..)) => self.l.todo.iter().find_map(|d| if let Do::Bite(id) = d { Some(*id) } else { None }),
            _ => None,
        };
        let me = self.l.body.pos;
        self.w.step_wild(dt, me, after);
    }
    /// You clicked a rip: it's stitched up again.
    pub fn mend(&mut self, id: u32) {
        if self.w.rip_mut(id).is_some_and(|r| r.mend()) {
            self.snd.push(Snd::Stitch);
        }
    }
    /// An animal! Everything else can wait.
    fn prowl(&mut self) {
        if self.l.parked || self.l.held || self.l.peek || self.busy() {
            return;
        }
        let Some(id) = self.w.wild.iter().find(|c| c.alive() && c.age > 0.9 && self.w.shows(c.pos)).map(|c| c.id) else { return };
        self.letgo();
        self.plan([Do::Hunt(id)]);
    }

    /// The small noises a dog makes going about his day.
    fn voices(&mut self) {
        let now = self.l.todo.front().map(std::mem::discriminant);
        let t = self.w.time;
        if now != self.l.voiced {
            self.l.voiced = now;
            match self.l.todo.front() {
                Some(Do::Shake(_)) => self.snd.push(Snd::Shake),
                Some(Do::Nap(_)) => self.snd.push(Snd::Yawn),
                Some(Do::Be(..)) if self.l.puffed > 3.0 => {
                    self.l.puffed = 0.0;
                    self.snd.push(Snd::Pant);
                }
                _ => {}
            }
        }
        if let Some(Do::Be(p, _)) = self.l.todo.front() {
            let like = |q: &Pose| p.neck == q.neck && p.hip == q.hip && p.chest == q.chest;
            if like(&rig::SNIFF) && t > self.l.next_noise {
                self.l.next_noise = t + 1.1;
                self.snd.push(Snd::Sniff);
            } else if like(&rig::STRETCH) && t > self.l.next_noise {
                self.l.next_noise = t + 4.0;
                self.snd.push(Snd::Yawn);
            }
        }
        if self.l.asleep && t > self.l.next_noise {
            // only now and then; nobody wants a chainsaw
            self.l.next_noise = t + self.w.rng.range(14.0, 40.0);
            self.snd.push(Snd::Snore);
        }
    }

    fn happenings(&mut self) {
        self.voices();
        for n in std::mem::take(&mut self.w.noises) {
            self.snd.push(match n {
                Noise::Bounce(h) => Snd::Bounce(h),
                Noise::Squeak => Snd::Squeak,
                Noise::Honk => Snd::Honk,
                Noise::Splash => Snd::Splash,
                Noise::Pop => Snd::Pop,
                Noise::Thud => Snd::Thud,
            });
        }
        for p in std::mem::take(&mut self.w.treats) {
            let id = self.w.spawn(catalog::get("biscuit").unwrap(), p + Vec3::Y * 0.1);
            let v = Vec3::new(self.w.rng.range(-0.8, 0.8), 1.4, self.w.rng.range(-0.8, 0.8));
            self.w.kick(id, v, Vec3::splat(3.0));
            if let Some(t) = self.w.get_mut(id) {
                t.loose = true;
                t.thrown = 0.0;
            }
        }
        // photos he's shown you that you've looked at
        for i in 0..self.w.photos.len() {
            let p = &mut self.w.photos[i];
            if !p.seen && !p.hauled && (p.hover || p.held) {
                p.seen = true;
                self.reward(Stat::Photo, 3);
                if !self.busy() && !self.l.parked {
                    self.plan([Do::Hearts(3), Do::Be(Pose { wag: 1.0, wag_hz: 3.4, ..rig::STAND }, 1.6)]);
                }
            }
        }
    }

    fn needs(&mut self, dt: f32) {
        let st = &self.s.settings;
        let hour = dt / 3600.0;
        let n = &mut self.s.needs;
        let busy = (self.l.body.vel.length() / 3.0).min(1.0);
        if self.l.asleep {
            n.energy += hour * 3.2 * if self.w.having(Does::Bed).is_some() { 1.5 } else { 1.0 };
        } else if self.l.parked {
            n.energy += hour * 0.4;
        } else {
            n.energy -= hour * (0.30 + busy * 4.0) * (1.5 - st.energy);
        }
        n.food -= hour * 0.11 * (0.6 + st.greed * 0.8);
        n.fun -= hour * 0.35 * (0.5 + st.energy);
        n.love -= hour * 0.22 * (0.4 + st.cling);
        n.clean -= hour * 0.05;
        for v in [&mut n.energy, &mut n.food, &mut n.fun, &mut n.love, &mut n.clean] {
            *v = v.clamp(0.0, 1.0);
        }
        self.photo_in -= dt;
        self.present_in -= dt;
    }

    fn quiet_now(&self) -> bool {
        let s = &self.s.settings;
        let h = self.clock.0 / 60.0;
        s.quiet && if s.quiet_from <= s.quiet_to { h >= s.quiet_from && h < s.quiet_to } else { h >= s.quiet_from || h < s.quiet_to }
    }
    fn night(&self) -> bool {
        let h = self.clock.0 / 60.0;
        !(6.5..22.5).contains(&h)
    }

    // ---- being handled ----------------------------------------------------------------------------------

    /// Is this pixel on him? Measured against his actual body, not a box.
    pub fn on_him(&self, px: Vec2) -> bool {
        if self.l.hidden || self.l.peek && px.y > self.edge() {
            return false;
        }
        if let Some(h) = self.l.hiding {
            if if h.side == 0.0 { px.y / self.w.ppu > h.edge } else { (px.x / self.w.ppu - h.edge) * h.side < 0.0 } {
                return false;
            }
        }
        let bd = &self.l.body;
        let s = |i: usize| self.w.to_screen(bd.joint(i));
        let near = |a: Vec2, z: Vec2, r: f32| {
            let e = z - a;
            let t = ((px - a).dot(e) / e.length_squared().max(1e-3)).clamp(0.0, 1.0);
            (a + e * t).distance(px) < r * self.w.ppu
        };
        near(s(b::ROOT), s(b::CHEST), 0.19)
            || near(s(b::HEAD), s(b::HEAD) + (s(b::HEAD) - s(b::NECK)) * 0.5, 0.17)
            || near(s(b::HEAD), self.w.to_screen(bd.mouth().0), 0.10)
            || (0..4).any(|i| near(s(b::LEG[i]), s(b::LEG[i] + if i < 2 { 2 } else { 3 }), 0.08))
            || near(s(b::TAIL[0]), s(b::TAIL[2]), 0.08)
    }

    fn petting(&mut self, dt: f32) {
        let v = self.w.cursor_v / self.w.ppu;
        self.l.pet = (self.l.pet - dt).max(0.0);
        // no giving himself away at hide and seek
        if self.l.hiding.is_some_and(|h| !h.found) {
            return;
        }
        if self.l.held || self.l.ignore > 0.0 {
            self.l.ignore -= dt;
            self.l.rub = 0.0;
            return;
        }
        if v.length() > 0.5 && self.on_him(self.w.cursor) {
            // back and forth is a stroke; just passing over isn't
            let d = if v.x.abs() > v.y.abs() { v.x.signum() } else { v.y.signum() * 2.0 };
            if d != self.l.rub_dir {
                self.l.rub_dir = d;
                self.l.rub += 0.55;
            }
            self.l.rub += v.length().min(8.0) * dt * 0.35;
            if self.l.rub > 1.3 {
                if self.l.pet <= 0.0 && self.l.pet_time == 0.0 {
                    self.l.asleep = false;
                }
                self.l.pet = 1.3;
            }
        } else {
            self.l.rub = (self.l.rub - dt * 1.4).max(0.0);
        }
        // resting there, wondering what to do with him
        let there = self.on_him(self.w.cursor) && self.l.pet <= 0.0 && !self.l.asleep && !self.asked;
        self.over = if there { self.over + dt } else { 0.0 };
        if self.over > 0.6 && self.over - dt <= 0.6 && self.s.stats.get(&Stat::Pet).copied().unwrap_or(0) < 2 {
            self.hint("hover", "Rub my head!");
        }
    }

    fn enjoy(&mut self, dt: f32) {
        if self.l.pet_time == 0.0 {
            let at = self.l.head();
            self.w.hearts(at, 1);
            self.words = None;
        }
        let l = &mut self.l;
        l.body.vel = Vec2::ZERO;
        l.pet_time += dt;
        self.s.needs.love = (self.s.needs.love + dt * 0.03).min(1.0);
        let c = self.w.to_floor(self.w.cursor);
        let lean = (c.x - l.body.pos.x).signum() * 0.18;
        // keep it up and he rolls over for a belly rub
        let pose = if l.pet_time > FULL_RUB && l.perch.is_none() && !l.peek {
            rig::BACK
        } else if l.parked || l.pet_time > 1.4 {
            Pose { lid: 0.75, wag: 0.8, wag_hz: 3.0, head_r: lean, head_p: -0.22, ear: -0.08, ..rig::SIT }
        } else {
            Pose { lid: 0.7, wag: 1.0, wag_hz: 3.4, head_r: lean, head_p: -0.15, ..rig::STAND }
        };
        l.body.stiff = 7.0;
        l.set(pose);
        l.scratch += dt;
        if l.scratch > 0.55 {
            l.scratch = 0.0;
            let at = l.head();
            self.w.hearts(at, 1);
        }
        if l.pet_time > FULL_RUB && l.pet_time - dt <= FULL_RUB {
            let at = l.head();
            self.w.hearts(at, 6);
            self.reward(Stat::Pet, 1);
            self.hint("card", "Right-click me for treats and tricks!");
            self.s.bond = (self.s.bond + 0.004).min(1.0);
        }
        if self.l.pet <= dt * 1.5 {
            let long = self.l.pet_time > FULL_RUB;
            self.l.pet_time = 0.0;
            self.l.rub = 0.0;
            self.l.pet = 0.0;
            if !self.l.parked && !self.busy() {
                self.plan(if long { vec![Do::Be(rig::LIE, 0.7), Do::Shake(0.6)] } else { vec![Do::Be(Pose { wag: 0.9, ..rig::SIT }, 1.8)] });
            }
        }
    }

    fn carried(&mut self, dt: f32) {
        // right down at the bottom he slips behind the edge; pull him well up and he's out again
        let px = self.w.cursor;
        let (all, r) = self.w.screen_at(px);
        let up = (r.bottom as f32 - px.y) / self.w.ppu;
        if self.l.peek && up > 0.78 {
            (self.l.peek, self.l.parked) = (false, false);
            self.snd.push(Snd::Whine);
        } else if !self.l.peek && up < 0.32 {
            // not if there's another screen down there to go to
            let below = Vec2::new(px.x, all.bottom as f32 + 20.0);
            let next = self.w.screen_at(below).0;
            if !(below.y >= next.top as f32 && below.y < next.bottom as f32 && below.x >= next.left as f32 && below.x < next.right as f32) {
                (self.l.peek, self.l.parked, self.l.idle) = (true, true, 0.0);
                self.peek_dx();
                self.snd.push(Snd::Click);
                self.hint("peek", "Pull me up to get me out.");
            }
        }
        if self.l.peek {
            // under your hand, give or take where you took hold of him
            if self.l.peek_dx.abs() > 0.1 {
                self.l.peek_dx *= (-dt * 7.0).exp();
            }
            let bd = &mut self.l.body;
            bd.paddle = 0.0;
            bd.vy = 0.0;
            bd.y *= (-dt * 16.0).exp();
            if bd.y < 0.01 {
                bd.y = 0.0;
            }
            return self.peep(dt);
        }
        let (s, c) = cam();
        let v = self.w.cursor_v / self.w.ppu;
        let bd = &mut self.l.body;
        let e = (-dt*13.0).exp();
        let error = bd.y-0.34;
        let c0 = bd.vy+13.0*error;
        bd.y = 0.34+(error+c0*dt)*e;
        bd.vy = (bd.vy-13.0*c0*dt)*e;
        // hung by the scruff from the cursor, swinging a little
        let scruff = bd.dir() * 0.16;
        let to = Vec2::new(self.w.cursor.x / self.w.ppu, (self.w.cursor.y / self.w.ppu + (bd.y + 0.68) * c) / s) - scruff;
        let to = Vec2::new(to.x, to.y.max(self.w.top(to, TALL * 0.9 + bd.y)));
        let want = ((to-bd.pos)*9.0).clamp_length_max(7.0);
        bd.vel += (want-bd.vel).clamp_length_max(34.0*dt);
        let sway = (v.x * -0.05).clamp(-0.5, 0.5);
        if v.x.abs() > 1.2 {
            bd.turn(if v.x > 0.0 { 1.1 } else { -1.1 }, 5.0, dt);
        }
        bd.target = Pose { roll: sway, ..rig::HELD };
        bd.stiff = 12.0;
        let lively = (v.length() * 0.25 + 0.35).min(1.0);
        bd.paddle += (lively - bd.paddle) * dt * 4.0;
    }

    /// Parked: he stays put, whatever happens, but he's still alive.
    fn sit_tight(&mut self, dt: f32) {
        let sleepy = self.night() || self.quiet_now();
        let l = &mut self.l;
        l.body.vel = Vec2::ZERO;
        if l.perch.is_none() && l.fall_from > 0.0 { l.body.turn(0.0,4.0,dt); }
        l.idle += dt;
        let t = l.idle;
        // a slow drift from sitting to lying to asleep
        let phase = if sleepy { t * 4.0 } else { t };
        let pose = if phase < 100.0 {
            rig::SIT
        } else if phase < 240.0 {
            rig::LIE
        } else if phase < 420.0 {
            rig::HEAD_DOWN
        } else {
            rig::CURL
        };
        l.asleep = phase >= 420.0;
        l.body.stiff = 4.0;
        // now and then, some small sign of life
        let beat = (t * 0.11).floor();
        let r = ((beat * 78.233).sin() * 43758.547).fract().abs();
        let into = t * 0.11 - beat;
        let mut p = pose;
        if !l.asleep && into < 0.22 {
            match (r * 6.0) as u32 {
                0 => p.head_r = 0.4,
                1 => (p.jaw, p.lid, p.head_p) = (0.95, 0.95, -0.35),
                2 => p.head_y = 0.8,
                3 => p.head_y = -0.8,
                4 => p.wag = 0.7,
                _ => {
                    let lick = (PI*(into/0.052).min(1.0)).sin();
                    p.tongue = lick;
                    p.jaw = 0.32*lick;
                    p.head_r = 0.13*lick;
                    l.body.stiff = 15.0;
                }
            }
        }
        l.set(p);
        if l.asleep {
            self.snooze(dt);
        }
    }

    fn snooze(&mut self, dt: f32) {
        self.l.body.breath_hz = 0.22;
        self.l.zed -= dt;
        if self.l.zed < 0.0 {
            self.l.zed = self.w.rng.range(5.0, 9.0);
            let at = self.l.head();
            self.w.zed(at);
        }
    }

    /// Point his head and eyes at whatever's interesting.
    fn gaze(&mut self, dt: f32) {
        let l = &mut self.l;
        if l.asleep || l.held || l.body.target.lid > 0.6 || l.body.target.free > 0.5 {
            return;
        }
        let held = self.w.things.iter().find(|t| t.hold == Hold::Cursor && t.kind.cat != Cat::Home).map(|t| (Vec2::new(t.pos.x, t.pos.z), t.pos.y));
        let beast = self.w.wild.iter().find(|c| c.alive()).map(|c| (c.pos, 0.25));
        let at = l.look.or(held).or(beast).or_else(|| {
            // the cursor, when it's moving and near enough to care about
            (self.cursor_idle < 2.5).then(|| (self.w.to_floor(self.w.cursor), 0.3)).filter(|(c, _)| c.distance(l.body.pos) < 6.0)
        });
        let (mut hy, mut hp) = (0.0, 0.0);
        if l.peek {
            // he's looking out at you, so it's where it is on the screen that counts
            if let Some((p, h)) = at {
                let d = (self.w.to_screen(Vec3::new(p.x, h, p.y)) - self.w.to_screen(l.body.joint(b::HEAD))) / self.w.ppu;
                hy = (d.x * 0.35).clamp(-0.9, 0.9);
                hp = (d.y * 0.16).clamp(-0.55, 0.2);
            }
        } else if let Some((p, h)) = at {
            let d = p - l.body.pos;
            let far = d.length().max(0.35);
            hy = wrap(d.x.atan2(d.y) - l.body.yaw);
            // don't stare over his own shoulder
            hy = if hy.abs() > 2.3 { 0.0 } else { hy.clamp(-1.15, 1.15) };
            hp = -((h - 0.72) / far).atan().clamp(-0.6, 0.7) * 0.8;
        }
        let t = &mut l.body.target;
        if t.neck < 0.8 && !matches!(l.todo.front(),Some(Do::Take(_) | Do::Drop | Do::Roll(_))) {
            t.head_y = (t.head_y + hy * 0.85).clamp(-1.25,1.25);
            t.head_p = (t.head_p+hp).clamp(-0.85,1.25);
        }
        let e = Vec2::new((hy - t.head_y * 0.8).clamp(-0.35, 0.35), 0.0);
        l.body.eye += (e - l.body.eye) * (1.0 - (-dt * 10.0).exp());
    }

    /// Walk or run somewhere; true once he's there.
    fn go(&mut self, to: Vec2, speed: f32, near: f32, dt: f32) -> bool {
        let bd = &mut self.l.body;
        let want = to;
        let to = if self.l.hiding.is_some() || matches!(self.l.todo.front(),Some(Do::Leave(..))) { to } else { self.w.clamp(to,0.32,TALL) };
        // near the thing itself, not near the closest he can stand to it: in a corner those are different
        let near = if want == to { near } else { (near - want.distance(to)).max(near.min(0.07)) };
        let d = to - bd.pos;
        let dist = d.length();
        if dist < near {
            bd.vel *= (-dt * 12.0).exp();
            return bd.vel.length() < 0.5 || dist < near * 0.5;
        }
        let off = bd.turn(d.x.atan2(d.y), if speed > 2.0 { 8.0 } else { 4.6 }, dt).abs();
        let facing = (1.0 - off / 1.4).clamp(0.0, 1.0);
        let braking = (2.0*9.0*(dist-near+0.014).max(0.0)).sqrt();
        let rise = (1.0 + bd.pose.hip*2.7).clamp(0.12,1.0);
        let want = speed.min(braking)*facing*rise;
        let now = bd.vel.length();
        let sp = now + (want - now).clamp(-14.0 * dt, 6.5 * dt);
        bd.vel += (bd.dir()*sp-bd.vel).clamp_length_max(13.0*dt);
        bd.stiff = 11.0;
        let run = speed > 2.0;
        bd.target = Pose { tail: if run { 0.55 } else { 0.1 }, wag: if run { 0.1 } else { 0.35 }, ..rig::STAND };
        self.l.idle = 0.0;
        false
    }

    /// Things happening around him that he'd drop everything for.
    fn notice(&mut self) {
        if self.l.parked || self.l.held || self.busy() {
            return;
        }
        let me = self.l.body.pos;
        // something thrown
        let flying = self.w.things.iter().find(|t| t.thrown > 4.6 && t.hold == Hold::Free && !matches!(t.kind.cat, Cat::Home) && Some(t.id) != self.l.mouth).map(|t| (t.id, t.kind.cat, t.kind.joy, t.kind.does));
        if let Some((id, cat, joy, does)) = flying {
            if does == Does::Laser || does == Does::Wand || does == Does::Bubbles {
                return;
            }
            if !matches!(self.l.todo.front(), Some(Do::Fetch(i, _)) if *i == id) {
                let keen = joy * 0.6 + self.s.needs.energy * 0.6 + self.s.settings.energy * 0.4 + if self.l.asleep { -0.5 } else { 0.0 };
                let p = self.at(id);
                if cat == Cat::Food || keen > 0.45 {
                    self.letgo();
                    self.plan([if cat == Cat::Food { Do::Eat(id, 0.0) } else { Do::Fetch(id, 0.0) }]);
                } else {
                    // watches it go by
                    if let Some(t) = self.w.get_mut(id) {
                        t.thrown = 0.0;
                    }
                    self.tell("Too sleepy. Maybe later.");
                    self.plan([Do::Face(p), Do::Be(rig::LIE, 3.0)]);
                }
            }
            return;
        }
        // something interesting in your hand
        let held = self.w.things.iter().find(|t| t.hold == Hold::Cursor).map(|t| (t.id, t.kind.does, t.kind.cat, t.age, Vec2::new(t.pos.x, t.pos.z)));
        if let Some((id, does, cat, age, p)) = held {
            if age < 0.4 || cat == Cat::Home {
                return;
            }
            let on_it = matches!(self.l.todo.front(), Some(Do::Chase(_) | Do::Tug(..) | Do::Pounce(..)));
            if does == Does::Rope {
                if !on_it && p.distance(me) < 5.0 {
                    self.letgo();
                    self.l.tug = 0.0;
                    self.plan([Do::Tug(id, 0.0)]);
                }
            } else if matches!(does, Does::Laser | Does::Wand | Does::Bubbles) && !on_it {
                self.letgo();
                self.plan([Do::Chase(6.0)]);
            } else if !on_it && !self.l.asleep && !matches!(self.l.todo.front(), Some(Do::Tempt(_))) {
                self.letgo();
                self.plan([Do::Tempt(id)]);
            }
            return;
        }
        // food on the floor
        if !self.l.asleep && !matches!(self.l.todo.front(), Some(Do::Eat(..) | Do::Fetch(..))) {
            let greed = self.s.settings.greed;
            let hungry = self.s.needs.food < 0.97;
            if let Some((id, p)) = self.w.things.iter().find(|t| t.kind.cat == Cat::Food && t.hold == Hold::Free && t.wear < 1.0 && t.age > 0.5 && !(t.kind.does == Does::Refuse && t.on > 0.0)).map(|t| (t.id, Vec2::new(t.pos.x, t.pos.z))) {
                if hungry && (p.distance(me) < 2.0 + greed * 9.0) {
                    self.letgo();
                    self.plan([Do::Eat(id, 0.0)]);
                }
            }
        }
    }

    /// Carry on with one thing. True when it's finished.
    fn act(&mut self, d: &Do, dt: f32) -> bool {
        let t = self.l.t;
        let me = self.l.body.pos;
        let stop = |g: &mut Game| g.l.body.vel *= (-dt * 11.0).exp();
        match *d {
            Do::Tempt(id) => {
                let Some(th) = self.w.get(id).filter(|t| t.hold == Hold::Cursor) else { return true };
                let (p, y, food) = (Vec2::new(th.pos.x, th.pos.z), th.pos.y, th.kind.cat == Cat::Food);
                let speed = self.w.phys.vel(th.body.unwrap_or_default()).length();
                self.l.look = Some((p, y));
                let d = p.distance(me);
                // stays where he is for small moves, comes along for big ones
                let near = if self.l.body.vel.length() > 0.2 { 0.72 } else { 1.15 };
                if d > near {
                    let to = self.w.clamp(p + (me - p).normalize_or(Vec2::Y) * 0.6, 0.35, TALL);
                    if to.distance(me) > 0.15 {
                        self.go(to, (TROT + (d - 1.0).max(0.0) * 2.4).min(RUN), 0.1, dt);
                        return false;
                    }
                }
                stop(self);
                let yaw = yaw_to(me, p);
                let off = wrap(yaw - self.l.body.yaw);
                // the head goes first, the body follows once it's a stretch
                if off.abs() > 0.45 || self.l.body.vel.length() > 0.1 {
                    self.l.body.turn(yaw, 4.2, dt);
                }
                self.l.set(if off.abs() > 0.9 {
                    Pose { wag: 0.7, ..rig::STAND }
                } else if food {
                    Pose { wag: 0.9, tongue: 0.4, jaw: 0.25, ..rig::SIT }
                } else if speed > 1.5 {
                    // waving it about gets him ready to spring
                    Pose { wag: 1.0, wag_hz: 3.6, ..rig::BOW }
                } else {
                    Pose { wag: 0.9, wag_hz: 3.2, ..rig::STAND }
                });
                false
            }
            Do::Steal(to, s) => {
                let there = self.go(to, RUN * 0.7, 0.3, dt);
                self.l.body.target.jaw = 0.2;
                let m = self.l.body.mouth().0;
                self.steal = Some(self.w.to_screen(m));
                if there || t > s {
                    self.steal = None;
                    return true;
                }
                false
            }
            Do::Wait(s) => {
                stop(self);
                t > s
            }
            Do::Be(mut p, s) => {
                stop(self);
                if self.l.mouth.is_some() && p.chest < -0.26 {
                    // Work the toy between the wrists, pausing to regrip.
                    let chew = body::ease(t/0.7)*body::ease((s-t)/0.35);
                    let beat = t*15.0 + 0.7*(t*3.8).sin();
                    p.neck += 0.34*chew;
                    p.jaw += 0.16*chew*beat.sin();
                    p.head_r += 0.19*chew*(t*2.8).sin();
                    p.head_p += (0.26+0.055*beat.cos())*chew;
                } else if p==rig::STRETCH {
                    let open = body::smooth(t/0.57)*body::smooth((s-t)/0.48);
                    p.jaw *= open;
                    p.tongue *= open;
                    p.lid *= open;
                    p.head_p += 0.18*(1.0-open);
                }
                self.l.set(p);
                t > s
            }
            Do::Go(to, sp, near) => self.go(to, sp, near, dt) || t > 14.0,
            Do::GoThing(id, sp, near) => {
                let Some(th) = self.w.get(id) else { return true };
                let p = Vec2::new(th.pos.x, th.pos.z);
                self.l.look = Some((p, th.pos.y));
                let retrieve = matches!(self.l.todo.get(1), Some(Do::Take(_)));
                let arrived = self.go(p, sp, if retrieve {0.53} else {near}, dt);
                if retrieve {
                    let lower = body::ease((1.18-p.distance(me))/0.68);
                    self.l.body.target.neck = 0.66*lower;
                    self.l.body.target.chest = -0.062*lower;
                }
                arrived || t > 12.0
            }
            Do::Face(p) => {
                stop(self);
                self.l.set(rig::STAND);
                let yaw = yaw_to(me, p);
                self.l.body.turn(yaw, 5.0, dt).abs() < 0.08 || t > 1.5
            }
            Do::Take(id) => self.pick_toy_up(id, dt),
            Do::Drop if self.l.prey.is_some() => {
                stop(self);
                let mut p = Self::reach(0.16 + 0.10 * body::smooth((t - 0.6) / 0.3));
                p.jaw = 0.29 + 0.5 * body::smooth((t - 0.34) / 0.14);
                self.l.body.stiff = 14.0;
                self.l.set(p);
                if t >= 0.46 {
                    self.letgo();
                }
                t > 0.8
            }
            Do::Drop => {
                stop(self);
                if let Some(id) = self.l.mouth {
                    let Some(th) = self.w.get(id) else { return true };
                    let y = Self::bite_height(th.kind);
                    let mut p = Self::reach(y+0.48*y);
                    p.jaw = 0.29 + 0.44*body::smooth((t-0.40)/0.18);
                    self.l.body.stiff = 14.0;
                    self.l.set(p);
                    if t>=0.55 { self.letgo(); }
                } else {
                    self.l.set(Pose { jaw: 0.14, neck: 0.64, head_p: 0.38, ..rig::STAND });
                }
                t > 0.78
            }
            Do::Eat(id, _) => self.eat(id, dt),
            Do::Chase(s) => self.chase(s, dt),
            Do::Pounce(to, _) => {
                self.l.look = Some((to, 0.0));
                if t < 0.55 {
                    // wiggle, wiggle...
                    stop(self);
                    self.l.set(Pose { bend: (t * 26.0).sin() * 0.12, wag: 0.7, wag_hz: 4.0, ..rig::CROUCH });
                    let y = yaw_to(me, to);
                    self.l.body.turn(y, 7.0, dt);
                    false
                } else {
                    self.l.todo.pop_front();
                    let end = self.w.clamp(to - (to - me).normalize_or_zero() * 0.25, 0.35, TALL);
                    self.l.todo.push_front(Do::Leap(end, 0.36, 0.42));
                    self.l.t = 0.0;
                    self.l.from = me;
                    false
                }
            }
            Do::Fetch(id, _) => self.fetch(id, dt),
            Do::BringIt(_) => {
                let Some(id) = self.l.mouth.or(self.l.prey) else { return true };
                let to = self.beside_cursor(0.55);
                if self.go(to, TROT * 1.25, 0.4, dt) || t > 9.0 {
                    let c = self.w.to_floor(self.w.cursor);
                    self.l.todo.extend([Do::Face(c), Do::Drop, Do::Go(me + (me - c).normalize_or(Vec2::X) * 0.35, WALK, 0.1), Do::Face(c), Do::Be(rig::BOW, 2.2), Do::Be(Pose { wag: 0.8, ..rig::STAND }, 3.0)]);
                    let _ = id;
                    return true;
                }
                false
            }
            Do::Tug(id, _) => self.tug(id, dt),
            Do::Zoom(s) => {
                if me.distance(self.l.zoom_at) < 0.7 || t < dt * 1.5 {
                    self.l.zoom_at = if self.s.settings.calm { Vec2::new(self.w.random_spot(me).x, self.w.bottom(me)) } else { self.w.random_spot(me) };
                }
                let to = self.l.zoom_at;
                self.go(to, RUN * 1.15, 0.3, dt);
                self.l.body.target.tail = 1.1;
                self.l.body.target.ear = 0.15;
                self.s.needs.fun = (self.s.needs.fun + dt * 0.03).min(1.0);
                t > s
            }
            Do::Tear(at) => {
                stop(self);
                const LONG: f32 = 4.3;
                if t <= dt * 1.5 && !self.w.rips.iter().any(|r| r.at == at) {
                    let Some(r) = self.next_rip.take() else { return true };
                    let flip = if at.x < me.x { -1.0 } else { 1.0 };
                    let id = self.w.fresh();
                    self.w.rips.push(crate::rip::Rip::new(id, at, flip, r));
                }
                let Some(rip) = self.w.rips.iter_mut().find(|r| r.at == at) else { return true };
                // you're already mending it
                if rip.is != crate::rip::Is::Torn {
                    return true;
                }
                let again = rip.tear(((t / LONG * 9.0).floor() + 1.0).min(9.0) / 9.0);
                let a = self.w.time * 17.0;
                let mut p = rig::DIG;
                for i in 0..2 {
                    let k = (a + i as f32 * PI).sin();
                    p.foot[i] = [0.0, 0.05 + 0.05 * k, 0.045 + 0.105 * (a + i as f32 * PI).cos()];
                }
                self.l.body.stiff = 26.0;
                self.l.set(p);
                if again {
                    self.snd.push(Snd::Tear);
                } else if self.w.rng.chance(dt * 7.0) {
                    self.snd.push(Snd::Scratch);
                }
                if t > LONG {
                    let base = 2 + self.w.rng.below(4) as u32;
                    self.reward(Stat::Dig, base);
                    return true;
                }
                false
            }
            Do::Dig(s) => {
                stop(self);
                let a = self.w.time * 17.0;
                let mut p = rig::DIG;
                for i in 0..2 {
                    let k = (a + i as f32 * PI).sin();
                    p.foot[i] = [0.0, 0.05 + 0.05 * k, 0.045 + 0.105 * (a + i as f32 * PI).cos()];
                }
                self.l.body.stiff = 26.0;
                self.l.set(p);
                if self.w.rng.chance(dt * 11.0) {
                    let f = self.l.body.dir();
                    let at = Vec3::new(me.x + f.x * 0.28, 0.03, me.y + f.y * 0.28);
                    self.w.burst(at, 2, Q::Glow, [0.52, 0.40, 0.28, 0.75], 0.035, 1.2);
                    self.snd.push(Snd::Scratch);
                }
                if t > s {
                    let base = 2 + self.w.rng.below(4) as u32;
                    self.reward(Stat::Dig, base);
                    return true;
                }
                false
            }
            Do::Nap(s) => {
                stop(self);
                let p = if t < 2.0 { rig::LIE } else if t < 6.0 { rig::HEAD_DOWN } else if (self.w.time * 0.004).fract() < 0.7 { rig::CURL } else { rig::SIDE };
                self.l.asleep = t > 6.0;
                self.l.body.stiff = 3.5;
                let mut p = p;
                if self.l.asleep {
                    // dreaming of squirrels
                    let k = (self.w.time * 0.13).fract();
                    if k < 0.12 {
                        self.l.body.paddle = 0.35;
                        p.wag = 0.3;
                    } else {
                        self.l.body.paddle = 0.0;
                    }
                    self.snooze(dt);
                }
                self.l.set(p);
                if t > s || (self.s.needs.energy > 0.97 && t > 40.0 && !self.night()) {
                    self.l.asleep = false;
                    self.l.body.paddle = 0.0;
                    self.reward(Stat::Nap, 2);
                    self.l.todo.extend([Do::Be(rig::STRETCH, 1.3), Do::Shake(0.5)]);
                    return true;
                }
                false
            }
            Do::Leap(to, h, s) => {
                let bd = &mut self.l.body;
                if t <= dt*1.5 {
                    self.l.from = me;
                    self.l.jump_origin = bd.y;
                }
                let to = self.w.clamp(to,0.32,TALL);
                let distance = self.l.from.distance(to);
                let load = 0.27;
                let flight = s.max(distance/3.5);
                let u = ((t-load)/flight).clamp(0.0,1.0);
                if distance>0.1 { bd.turn(yaw_to(self.l.from,to),7.0,dt); }
                bd.stiff = 16.0;
                if t < load {
                    bd.vel *= (-dt*17.0).exp();
                    let push = body::ease((t-0.16)/0.11);
                    bd.target = Pose { hip:-0.15, chest:-0.14+0.17*push, fwd:-0.056+0.09*push,
                        foot:[[0.0;3],[0.0;3],[0.015,0.0,0.078],[0.015,0.0,0.078]],
                        head_p:-0.10, tail:0.55, ..rig::STAND };
                    return false;
                }
                if t < load+dt { self.l.from=me; }
                // Short push-off and braking ramps around a nearly ballistic arc.
                let x = body::ease(u);
                let y = 4.0*u*(1.0-u);
                let height = h*y*y + self.l.jump_origin*(1.0-x);
                bd.vy = (height-bd.y)/dt.max(0.001);
                bd.y = height;
                bd.leap_phase = Some(u);
                bd.vel = (self.l.from.lerp(to,x)-me)/dt.max(0.001);
                bd.target = Pose { neck:0.08, head_p:0.13*(u-0.5), tail:0.64, ear:0.25, ..rig::STAND };
                if matches!(self.l.todo.get(1), Some(Do::Bite(_))) {
                    // paws out, jaws open
                    let k = body::ease(u / 0.5);
                    bd.target = Pose { neck: 0.10 + 0.45 * k * u, head_p: 0.1 + 0.25 * u, jaw: 0.95 * k, ear: 0.5, tail: 0.75, chest: 0.05 - 0.10 * u, ..rig::STAND };
                    for i in 0..2 {
                        bd.target.foot[i] = [0.0, 0.10 * k * (1.0 - u * 0.7), 0.14 * k];
                    }
                }
                if u >= 1.0 {
                    bd.land(4.0*h/flight);
                    self.snd.push(Snd::Thud);
                    return true;
                }
                false
            }
            Do::Spin(s) => {
                stop(self);
                // Integral over the two speed ramps and cruise is one turn.
                let len = s.max(0.90);
                let u = (t-0.5*dt)/len;
                let envelope = body::ease(u/0.2)*body::ease((1.0-u)/0.2);
                self.l.body.spin(TAU/len*envelope/0.80);
                self.l.set(Pose { bend: 0.26, head_y:0.44, wag:0.62, ..rig::STAND });
                t >= len
            }
            Do::Roll(s) => {
                let u = body::smooth(t/s);
                let bd = &mut self.l.body;
                if t<=dt*1.5 { self.l.from = me; }
                let mut p = rig::LIE.mix(&rig::BACK, (PI*u).sin().powi(2));
                p.roll = u * TAU;
                p.free = body::ease(u/0.22)*body::ease((1.0-u)/0.22);
                p.head_y = 0.32*(TAU*u).sin();
                p.bend = 0.21*(TAU*u).sin();
                p.foot[0][2] += 0.072*(TAU*u).sin();
                p.foot[3][1] += 0.045*p.free;
                bd.stiff = 19.0;
                bd.target = p;
                let side = Vec2::new(bd.yaw.cos(), -bd.yaw.sin());
                bd.vel = (self.l.from-side*(0.54*u)-me)*13.0;
                t > s
            }
            Do::Scratch(s) => {
                stop(self);
                let k = (self.w.time * 40.0).sin();
                let mut p = Pose { head_r: 0.45, head_y: 0.55, bend: 0.4, lid: 0.7, ..rig::SIT };
                p.foot[2] = [0.03, 0.34 + 0.035 * k, 0.30 + 0.03 * k];
                self.l.body.stiff = 17.0;
                self.l.set(p);
                self.l.body.motion = 1.0;
                t > s
            }
            Do::Shake(s) => {
                stop(self);
                self.l.set(rig::STAND);
                let u = (t / s).min(1.0);
                self.l.body.shake = (u * PI).sin();
                if self.l.wet > 0.05 && self.w.rng.chance(dt * 40.0) {
                    let at = self.l.body.joint(b::SPINE);
                    self.w.burst(at, 3, Q::Drop, [0.55, 0.80, 0.98, 0.9], 0.02, 2.2);
                }
                if t > s {
                    self.l.body.shake = 0.0;
                    self.l.wet *= 0.3;
                    return true;
                }
                false
            }
            Do::Hunt(id) => {
                let Some((p, v, scared, size)) = self.w.beast(id).filter(|c| c.alive()).map(|c| (c.pos, c.vel, c.is == wild::Is::Running, c.kind.thick())) else {
                    // got away
                    self.l.todo.extend([Do::Be(Pose { head_r: 0.4, ear: 0.2, ..rig::STAND }, 1.4)]);
                    return true;
                };
                self.l.look = Some((p, 0.2));
                let d = p.distance(me);
                if !self.w.shows(p) && t > 1.0 {
                    self.l.todo.extend([Do::Bark(2), Do::Be(rig::STAND, 0.6)]);
                    return true;
                }
                if t < 0.65 {
                    // what was that?
                    stop(self);
                    if t <= dt * 1.5 {
                        self.snd.push(Snd::Growl);
                        let at = self.l.head();
                        self.w.say(at, "!", [1.0, 0.86, 0.3, 1.0]);
                    }
                    self.l.body.stiff = 16.0;
                    self.l.set(Pose { ear: 0.55, tail: 0.9, neck: -0.05, wag: 0.0, ..rig::STAND });
                    self.l.body.turn(yaw_to(me, p), 7.0, dt);
                    return false;
                }
                // sneaks up while it hasn't seen him, then runs it down
                let sneak = !scared && d > 1.9 && t < 4.5;
                let lead = p + v * (d / RUN).min(0.6);
                let reach = 1.0 + v.length() * 0.12;
                if d < reach && self.l.body.turn(yaw_to(me, lead), 9.0, dt).abs() < 0.7 {
                    if let Some(c) = self.w.beast_mut(id) {
                        c.frozen = 1.1;
                    }
                    let to = p + v * 0.22;
                    let to = to - (to - me).normalize_or_zero() * (0.40 + size * 0.5);
                    self.l.todo.pop_front();
                    self.l.todo.push_front(Do::Bite(id));
                    self.l.todo.push_front(Do::Leap(to, 0.36, 0.34));
                    self.l.t = 0.0;
                    self.l.from = me;
                    return false;
                }
                self.go(lead, if sneak { WALK * 1.25 } else { RUN * 1.32 }, 0.05, dt);
                let g = &mut self.l.body.target;
                if sneak {
                    (g.hip, g.chest, g.neck, g.head_p, g.wag, g.tail) = (-0.10, -0.13, 0.42, -0.25, 0.0, 0.25);
                } else {
                    (g.ear, g.wag) = (0.35, 0.0);
                }
                t > 16.0
            }
            Do::Bite(id) => {
                stop(self);
                self.l.body.stiff = 20.0;
                let near = self.w.beast(id).filter(|c| c.alive()).map(|c| (c.at(), c.at().xz_().distance(self.l.body.mouth().0.xz_())));
                let Some((at, far)) = near else { return self.l.prey != Some(id) };
                if t <= dt * 1.5 && far > 0.75 {
                    // missed
                    self.l.todo.pop_front();
                    self.l.todo.push_front(Do::Hunt(id));
                    self.l.t = 0.66;
                    return false;
                }
                if let Some(c) = self.w.beast_mut(id) {
                    c.frozen = 0.5;
                }
                self.l.look = Some((at.xz_(), at.y));
                self.l.body.turn(yaw_to(me, at.xz_()), 10.0, dt);
                self.l.set(Pose { jaw: 1.0, wag: 0.0, tail: 0.8, ..Self::reach(at.y.clamp(0.06, 0.45)) });
                if t < 0.17 {
                    return false;
                }
                let (p, q) = self.l.body.mouth();
                if let Some(c) = self.w.beast_mut(id) {
                    c.grab(p, q);
                }
                self.l.prey = Some(id);
                self.w.bleed(id, at, 16, 2.3);
                self.w.say(at + Vec3::Y * 0.45, "CHOMP!", [1.0, 0.25, 0.2, 1.0]);
                self.snd.extend([Snd::Squish, Snd::Growl]);
                let c = self.w.to_floor(self.w.cursor);
                self.l.todo.extend([Do::Kill(1.5), Do::Trophy(id)]);
                if self.w.rng.chance(0.65) && c.distance(me) > 0.8 {
                    self.l.todo.push_back(Do::BringIt(0.0));
                } else {
                    let a = self.w.rng.range(0.0, TAU);
                    let to = self.w.clamp(me + Vec2::from_angle(a) * 0.9, 0.5, TALL);
                    self.l.todo.extend([Do::Go(to, WALK, 0.15), Do::Drop, Do::Be(rig::SNIFF, 1.0), Do::Be(Pose { wag: 0.8, wag_hz: 3.0, ..rig::SIT }, 4.0)]);
                }
                true
            }
            Do::Trophy(id) => {
                // chest out, for the picture
                stop(self);
                let side = if self.l.body.yaw.sin() >= 0.0 { 0.55 } else { -0.55 };
                self.l.body.turn(side, 6.0, dt);
                self.l.look = None;
                self.l.set(Pose { neck: -0.08, head_p: -0.10, ear: 0.1, tail: 0.85, wag: 0.55, wag_hz: 3.2, ..rig::STAND });
                if t >= 0.95 && t - dt < 0.95 && self.l.prey == Some(id) {
                    self.trophy = Some(id);
                }
                // paid once the picture's taken, so the coins aren't in it
                if t >= 1.15 && t - dt < 1.15 && self.l.prey == Some(id) {
                    let pay = self.w.beast(id).map_or(3, |c| c.kind.coins);
                    self.reward(Stat::Hunt, pay);
                    self.s.needs.fun = (self.s.needs.fun + 0.25).min(1.0);
                }
                t > 1.5
            }
            Do::Kill(s) => {
                // the squirrel is not getting away this time
                stop(self);
                self.l.set(Pose { neck: 0.4, ..rig::STAND });
                self.l.body.shake_head = body::ease(t/0.16)*body::ease((s-t)/0.20);
                if let Some(id) = self.l.prey {
                    let at = self.l.body.mouth().0;
                    if self.w.rng.chance(dt * 13.0) {
                        self.w.bleed(id, at, 3, 1.9);
                    }
                    if self.w.rng.chance(dt * 5.0) {
                        self.snd.push(Snd::Squish);
                    }
                }
                if let Some(id) = self.l.mouth {
                    let squeak = self.w.get(id).is_some_and(|t| t.kind.does == Does::Squeak);
                    if squeak && self.w.rng.chance(dt * 2.5) {
                        self.snd.push(Snd::Squeak);
                    }
                    if let Some(t) = self.w.get_mut(id).filter(|t| t.kind.id.starts_with("plush")) {
                        t.wear += dt * 0.12;
                        if t.wear > 0.4 && self.w.rng.chance(dt * 6.0) {
                            let at = self.l.body.mouth().0;
                            self.w.burst(at, 2, Q::Glow, [1.0, 1.0, 0.98, 0.95], 0.04, 0.9);
                        }
                    }
                }
                if t > s {
                    self.l.body.shake_head = 0.0;
                    return true;
                }
                false
            }
            Do::Bark(n) => {
                stop(self);
                let k = t / 0.42;
                let into = k.fract();
                let bark = body::ease(into/0.22)*body::ease((0.66-into)/0.36);
                let p = Pose { jaw:0.05+0.86*bark, head_p:-0.34*bark, wag:0.6, ear:0.24*bark, chest:0.03*bark, ..rig::STAND };
                self.l.body.stiff = 19.0;
                self.l.set(p);
                if into * 0.42 <= dt {
                    self.snd.push(Snd::Bark);
                }
                k >= n as f32
            }
            Do::Say(s) => {
                self.tell(s);
                true
            }
            Do::Hearts(n) => {
                let at = self.l.head();
                self.w.hearts(at, n);
                true
            }
            Do::Did(s, c) => {
                self.reward(s, c);
                true
            }
            Do::Splash => {
                let at = Vec3::new(me.x, 0.15, me.y);
                self.w.burst(at, 30, Q::Drop, [0.55, 0.80, 0.98, 0.9], 0.026, 2.8);
                self.l.wet = 1.0;
                self.snd.push(Snd::Splash);
                true
            }
            Do::Leaves(id) => {
                let at = self.w.get(id).map_or(me, |t| Vec2::new(t.pos.x, t.pos.z));
                for c in [[0.85, 0.33, 0.17], [0.91, 0.54, 0.17], [0.94, 0.73, 0.23], [0.71, 0.26, 0.16]] {
                    self.w.burst(Vec3::new(at.x, 0.12, at.y), 8, Q::Sparkle, [c[0], c[1], c[2], 1.0], 0.045, 2.6);
                }
                self.snd.push(Snd::Scratch);
                true
            }
            Do::Leave(side, photo) => {
                let px = self.w.to_screen(Vec3::new(me.x, 0.0, me.y));
                let m = self.w.screen_at(px).0;
                let edge = if side > 0.0 { m.right as f32 } else { m.left as f32 } / self.w.ppu + side * 1.0;
                self.go(Vec2::new(edge, me.y), TROT * 1.35, 0.2, dt);
                if (me.x - edge) * side > -0.25 {
                    self.l.body.vel = Vec2::ZERO;
                    self.l.hidden = true;
                    if photo {
                        self.want_photo = true;
                    }
                    return true;
                }
                false
            }
            Do::Haul(side, to) => self.haul(side, to, dt),
            Do::Bring(id, side) => {
                self.l.body.turn(-side*PI*0.5,5.2,dt);
                if t < 1.2 {
                    stop(self);
                    return false;
                }
                self.l.hidden = false;

                if let Some(k) = catalog::get(id) {
                    let known = self.w.find(id);
                    let t = known.unwrap_or_else(|| self.w.spawn(k, Vec3::new(me.x, 0.3, me.y)));
                    let mut new = false;
                    if k.cat == Cat::Find {
                        if let Some(t) = self.w.get_mut(t) {
                            t.loose = true;
                        }
                        if self.s.finds.insert(id.into()) {
                            self.dirty = true;
                            new = true;
                        }
                    }
                    self.take(t);
                    let name = k.name;
                    if new {
                        self.tell(name);
                    }
                }
                self.l.todo.push_back(Do::BringIt(0.0));
                true
            }
            Do::Hide(s) => self.hide(s, dt),
            Do::Bath(id, s) => {
                stop(self);
                let Some(_) = self.w.get(id) else { return true };
                self.l.wet = 1.0;
                let sad = 1.0 - self.l.scrub;
                self.l.set(Pose { ear: -0.12 * sad, head_p: 0.12 * sad, lid: 0.3 * sad, wag: 0.6 * self.l.scrub, ..rig::SIT });
                // scrub him with the cursor
                let v = self.w.cursor_v.length() / self.w.ppu;
                if v > 0.6 && self.on_him(self.w.cursor) {
                    self.l.scrub += dt * 0.16;
                    if self.w.rng.chance(dt * 16.0) {
                        let p = self.l.body.joint([b::SPINE, b::CHEST, b::HEAD, b::ROOT][self.w.rng.below(4)]);
                        let (x, y) = (self.w.rng.range(-0.2, 0.2), self.w.rng.range(0.0, 0.2));
                        let size = self.w.rng.range(0.03, 0.07);
                        self.w.add_bit(crate::world::Bit { p: p + Vec3::new(x, y, 0.1), v: Vec3::new(x, 0.25, 0.0), kind: Q::Bubble, size, grow: 0.0, col: [0.85, 0.94, 1.0, 0.95], life: 1.6, age: 0.0, g: 0.0, spin: 0.0, text: None }, true);
                    }
                }
                let clean = self.l.scrub >= 1.0;
                if clean || t > s {
                    if clean {
                        self.s.needs.clean = 1.0;
                        self.reward(Stat::Bath, 6);
                    }
                    let out = self.w.clamp(me + Vec2::new(0.2, 1.1), 0.4, TALL);
                    self.l.pet = 0.0;
                    self.l.todo.extend([Do::Leap(out, 0.35, 0.5), Do::Shake(1.5), Do::Zoom(6.0)]);
                    return true;
                }
                false
            }
            Do::CourseEnd(_) => {
                if let Some(c) = self.l.course.take() {
                    let best = self.s.best_course.is_none_or(|b| c < b);
                    if best {
                        self.s.best_course = Some(c);
                    }
                    self.tell(&if best { format!("{c:.1}s  new best!") } else { format!("{c:.1}s") });
                    self.reward(Stat::Course, if best { 8 } else { 4 });
                    let at = self.l.head();
                    if best {
                        self.w.confetti(at);
                    }
                }
                for t in &mut self.w.things {
                    if t.kind.does == Does::Jump {
                        t.on = 0.0;
                    }
                }
                true
            }
            Do::Launch(id) => {
                self.launch(id);
                true
            }
            Do::Stay => {
                self.l.parked = true;
                // sent to lie down, he lies down
                self.l.idle = if self.l.last_idea == "corner" { 100.0 } else { 0.0 };
                self.dirty = true;
                true
            }
            Do::Learn(tr, did) => {
                if !did.is_empty() {
                    self.tell(did);
                    return true;
                }
                let k = self.s.tricks.entry(tr.into()).or_insert(0.0);
                let was = *k;
                *k = if *k > 0.79 { 1.0 } else { *k + 0.2 };
                let left = crate::card::dots(*k);
                let learnt = was < 1.0 && *k >= 1.0;
                self.reward(Stat::Trick, if learnt { 15 } else { 1 });
                let name = catalog::TRICKS.iter().find(|t| t.id == tr).map_or("", |t| t.name);
                if was < 1.0 && !learnt {
                    self.tell(&format!("Got it! {} more and I'll know it.", 5 - left));
                }
                if learnt {
                    self.tell(&format!("I know \"{name}\" now!"));
                    let at = self.l.head();
                    self.w.confetti(at);
                }
                true
            }
            Do::Knock(id) => {
                if let Some(t) = self.w.get_mut(id) {
                    t.on = 1.0;
                }
                self.snd.push(Snd::Bounce(0.6));
                true
            }
        }
    }

    fn bite_height(k: &catalog::Item) -> f32 {
        use catalog::Shape::*;
        match k.shape {
            Ball(r) => r, Cap(_,r) => r, Box(_,y,_) | Disc(_,y) => y, Fixed(_) => 0.065,
        }
    }

    // At this neck angle a unit of chest drop lowers the muzzle by 1.55
    // units. Keep weight on the hind feet while opening the front elbows.
    fn reach(height: f32) -> Pose {
        let y = height.clamp(0.035,0.30);
        Pose { hip: -0.025, chest: -0.222 + 0.65*y, neck: 1.22, head_p: 0.88,
            foot: [[0.018,0.0,0.055],[0.018,0.0,0.023],[0.0;3],[0.0;3]],
            wag: 0.29, tail: 0.22, ..rig::STAND }
    }

    fn pick_toy_up(&mut self, id:u32, dt:f32) -> bool {
        let Some(th) = self.w.get(id) else { return true };
        if th.hold == Hold::Cursor || self.l.t>6.0 { return true; }
        let height = Self::bite_height(th.kind);
        let target = self.w.bead(th,ROPE_N/2);
        let bd = &mut self.l.body;
        bd.stiff = 15.0;
        if self.l.mouth == Some(id) {
            bd.vel *= (-dt*15.0).exp();
            let u = body::smooth((self.l.grip.elapsed-0.09)/0.32);
            let mut p = Self::reach(height).mix(&Pose { neck:0.10, wag:0.53, ..rig::STAND },u);
            p.jaw = 0.29;
            bd.target = p;
            return self.l.grip.elapsed>0.52;
        }
        let flat = target.xz_();
        self.l.look=Some((flat,target.y));
        let dir = (flat-bd.pos).normalize_or(bd.dir());
        let off = bd.turn(dir.x.atan2(dir.y),5.2,dt);
        let distance = flat.distance(bd.pos);
        let spacing = 0.45+0.19*height;
        let align = body::ease((1.05-distance)/0.42)*body::ease((1.25-off.abs())/0.85);
        bd.vel = dir*((distance-spacing)*7.0).clamp(-0.68,1.6) * off.cos().max(0.0);
        let mut p = rig::STAND.mix(&Self::reach(target.y),align);
        p.head_y = off.clamp(-0.5,0.5)*0.45;
        let gap = bd.mouth().0.distance(target);
        if gap < 0.066 && bd.vel.length()<0.38 {
            self.l.bite_time += dt;
        } else { self.l.bite_time=0.0; }
        p.jaw = align*(0.82 - 0.53*body::smooth(self.l.bite_time/0.14));
        bd.target=p;
        if self.l.bite_time>=0.15 {
            self.take(id);
            self.l.bite_time = 0.0;
        }
        false
    }

    fn start_grip(&mut self, id:u32) {
        if let Some(t) = self.w.get(id) {
            let velocity = t.body.or(t.chain.get(t.bite).copied()).map_or(Vec3::ZERO,|h| self.w.phys.vel(h));
            self.l.grip = Grip { at:self.w.bead(t,t.bite), rotation:t.rot, velocity, ..Default::default() };
            self.l.mouth=Some(id);
        }
    }

    fn take(&mut self, id: u32) {
        self.letgo();
        if let Some(t) = self.w.get_mut(id).filter(|t| t.hold == Hold::Free) {
            t.hold = Hold::Levi;
            t.thrown = 0.0;
            t.bite = ROPE_N / 2;
            self.start_grip(id);
        }
    }

    fn eat(&mut self, id: u32, dt: f32) -> bool {
        let Some(t) = self.w.get(id) else {
            self.l.body.chew = 0.0;
            return true;
        };
        if t.hold == Hold::Cursor || self.l.t > 25.0 {
            self.l.body.chew = 0.0;
            return true;
        }
        let k = t.kind;
        let p = Vec2::new(t.pos.x, t.pos.z);
        let (y, thrown) = (t.pos.y, t.thrown > 0.0);
        let me = self.l.body.pos;
        self.l.look = Some((p, y));
        let wear = t.wear;
        // snapped out of the air
        if thrown && y > 0.35 && t.pos.distance(self.l.body.mouth().0) < 0.115 {
            self.reward(Stat::Catch, 2);
            self.swallow(id);
            return true;
        }
        let reach = 0.52;
        if p.distance(me) > reach + 0.05 && self.l.body.chew == 0.0 {
            self.go(p, if thrown || self.s.settings.greed > 0.6 { RUN * 0.75 } else { TROT }, reach, dt);
            return false;
        }
        self.l.body.vel *= (-dt * 14.0).exp();
        let yaw = yaw_to(me, p);
        self.l.body.turn(yaw, 6.0, dt);
        if k.does == Does::Refuse && self.w.rng.chance(0.7) && self.l.body.chew == 0.0 {
            // sniffs it, looks at you, walks off
            if let Some(t) = self.w.get_mut(id) {
                t.on = 1.0;
            }
            let c = self.w.to_floor(self.w.cursor);
            self.l.todo.extend([Do::Be(rig::SNIFF, 1.3), Do::Face(c), Do::Be(Pose { head_r: 0.4, ..rig::STAND }, 1.6), Do::Go(self.w.clamp(me + (me - p).normalize_or(Vec2::X), 0.4, TALL), WALK, 0.1)]);
            self.tell("No thank you");
            return true;
        }
        let height = if k.does == Does::Bowl {0.105} else {y};
        let mut reach = Self::reach(height);
        reach.jaw = 0.22;
        // Use consumed food as the clock so the first dip waits for contact.
        let secs = if k.does == Does::Bowl { 5.0 } else { 0.9 + k.joy * 3.0 };
        let bite = wear*secs;
        let pause = body::ease((bite-2.04)/0.20)-body::ease((bite-2.61)/0.22);
        if self.l.body.chew > 0.0 {
            let beat = bite*8.8 + 0.82*(bite*3.7).sin();
            let lift = (0.5-0.5*beat.cos())*(1.0-pause)+pause;
            reach.neck -= 0.16*lift;
            reach.head_p -= 0.13*lift;
            reach.head_y = 0.105*(bite*3.3).sin();
            reach.chest += 0.033*lift-0.012;
            reach.fwd += 0.022*(1.0-lift);
            reach.jaw = 0.075;
            reach.tongue = 0.85*(body::ease((bite-2.30)/0.09)-body::ease((bite-2.45)/0.12));
        }
        self.l.body.stiff = 13.0;
        self.l.body.vel = (p-me).normalize_or_zero()*((p.distance(me)-0.46)*6.0).clamp(-0.65,0.65);
        self.l.set(reach);
        let gap = self.l.body.mouth().0.distance(Vec3::new(p.x,height,p.y));
        if gap > 0.22 { self.l.body.chew = 0.0; }
        if self.l.body.chew == 0.0 && gap>0.095 { return false; }
        self.l.body.chew = (1.0-0.98*pause)*(0.85+0.15*(bite*7.0).sin());
        let mut done = false;
        if let Some(t) = self.w.get_mut(id) {
            t.wear += dt / secs;
            done = t.wear >= 1.0;
        }
        if pause < 0.35 && self.w.rng.chance(dt * 5.0) {
            self.w.burst(Vec3::new(p.x, 0.06, p.y), 1, Q::Dot, [0.70, 0.48, 0.28, 1.0], 0.010, 0.8);
            self.snd.push(Snd::Munch);
        }
        if done {
            self.swallow(id);
            return true;
        }
        false
    }

    fn swallow(&mut self, id: u32) {
        let Some(k) = self.w.get(id).map(|t| t.kind) else { return };
        self.l.body.chew = 0.0;
        self.w.remove(id);
        let n = &mut self.s.needs;
        n.food = (n.food + k.joy).min(1.0);
        n.fun = (n.fun + 0.05).min(1.0);
        *self.s.fond.entry(k.id.into()).or_insert(0.0) += 0.05;
        self.snd.push(Snd::Lick);
        self.reward(Stat::Eat, 1);
        self.l.todo.clear();
        match k.does {
            Does::Sticky => {
                // ...still at it
                for i in 0..5 {
                    self.l.todo.push_back(Do::Be(Pose { jaw: 0.6, tongue: 0.9, head_p: -0.25, head_r: if i % 2 == 0 { 0.25 } else { -0.25 }, ..rig::SIT }, 0.45));
                    self.l.todo.push_back(Do::Be(Pose { jaw: 0.05, lid: 0.4, ..rig::SIT }, 0.35));
                }
            }
            Does::Party => {
                let at = self.l.head();
                self.w.confetti(at);
                self.l.todo.extend([Do::Leap(self.l.body.pos, 0.4, 0.5), Do::Spin(0.7), Do::Zoom(5.0)]);
            }
            _ => self.l.todo.extend([Do::Be(Pose { tongue: 0.8, jaw: 0.25, wag: 0.9, ..rig::STAND }, 0.8)]),
        }
    }

    fn chase(&mut self, secs: f32, dt: f32) -> bool {
        let me = self.l.body.pos;
        let toy = self.w.things.iter().find(|t| t.hold == Hold::Cursor).map(|t| t.kind.does);
        let c = self.w.clamp(self.w.to_floor(self.w.cursor) + Vec2::Y * if toy.is_some() { 0.5 } else { 0.1 }, 0.35, TALL);
        self.l.look = Some((c, 0.1));
        self.s.needs.fun = (self.s.needs.fun + dt * 0.02).min(1.0);
        let t = self.l.t;
        // bubbles are for popping
        if toy == Some(Does::Bubbles) || !self.w.puffs.is_empty() {
            let nose = self.l.body.mouth().0;
            let mut popped = None;
            let mut nearest: Option<(f32, Vec3)> = None;
            for p in self.w.puffs.iter_mut().filter(|p| p.bubbles) {
                for q in p.bits.iter_mut() {
                    let d = (q.p - nose).length();
                    if d < 0.24 && q.age > 0.6 {
                        q.age = q.life;
                        popped = Some(q.p);
                    }
                    if nearest.is_none_or(|n| d < n.0) {
                        nearest = Some((d, q.p));
                    }
                }
            }
            if let Some(p) = popped {
                self.w.burst(p, 5, Q::Dot, [0.8, 0.92, 1.0, 0.9], 0.012, 0.8);
            }
            if let Some((_, p)) = nearest {
                let to = Vec2::new(p.x, p.z);
                self.l.look = Some((to, p.y));
                if self.go(to, RUN * 0.6, 0.28, dt) {
                    self.l.set(Pose { hip: -0.05, chest: 0.12, head_p: -0.5, jaw: 0.6, ..rig::STAND });
                }
                return false;
            }
        }
        let keep = toy.is_some_and(|d| matches!(d, Does::Laser | Does::Wand | Does::Bubbles));
        if !keep && (t > secs || self.cursor_idle > 4.0) {
            return true;
        }
        let dist = c.distance(me);
        if dist < 1.0 && dist > 0.4 && self.cursor_idle > 0.25 && self.l.body.vel.length() < 2.6 {
            // it's stopped. Now's his chance
            self.l.todo.push_front(Do::Pounce(c, 0.0));
            self.l.t = 0.0;
            return false;
        }
        if dist <= 0.4 {
            self.l.body.vel *= (-dt * 10.0).exp();
            let y = yaw_to(me, c);
            self.l.body.turn(y, 5.0, dt);
            self.l.set(if (self.w.time * 0.5).fract() < 0.5 { rig::BOW } else { Pose { wag: 0.9, ..rig::SNIFF } });
            if self.s.settings.thief && !keep && t > 1.0 && self.w.rng.chance(dt * 0.35) {
                let to = me.lerp(self.w.random_spot(me), 0.5);
                self.l.todo.push_back(Do::Steal(to, 2.5));
                return true;
            }
            return !keep && t > 3.0 && self.cursor_idle > 1.5;
        }
        self.go(c, if dist > 2.0 { RUN } else { TROT * 1.3 }, 0.38, dt);
        false
    }

    fn fetch(&mut self, id: u32, dt: f32) -> bool {
        let Some(t) = self.w.get(id) else { return true };
        if t.hold == Hold::Cursor {
            // you've got it back: ready for the next one
            self.l.todo.push_back(Do::Be(rig::BOW, 2.0));
            return true;
        }
        let v = t.body.map_or(Vec3::ZERO, |h| self.w.phys.vel(h));
        let (pos, thrown, joy, k, bounces) = (t.pos, t.thrown > 0.0, t.kind.joy, t.kind, t.bounces);
        let me = self.l.body.pos;
        let flat = Vec2::new(pos.x, pos.z);
        self.l.look = Some((flat, pos.y));
        let aim = flat + Vec2::new(v.x, v.z) * 0.22;
        let d = flat.distance(me);
        // leaps for it
        if thrown && pos.y > 0.35 && pos.distance(self.l.body.mouth().0)<0.15 + Self::bite_height(k)*0.5 {
            if self.w.rng.chance(0.55 + self.s.bond * 0.3) {
                self.take(id);
                self.reward(Stat::Catch, 2);
                let at = self.l.head();
                self.w.burst(at, 7, Q::Sparkle, [1.0, 0.93, 0.5, 1.0], 0.035, 1.1);
                self.l.todo.push_back(Do::Be(Pose { jaw:0.34, neck:0.1, ..rig::STAND },0.26));
                self.finish_fetch(id, k.id, joy);
                return true;
            } else if let Some(t) = self.w.get_mut(id) {
                t.thrown = 0.4;
            }
        }
        if self.l.t > 14.0 {
            return true;
        }
        if d < 0.65 && pos.y < 0.36 && v.length()<2.0 {
            self.l.todo.push_back(Do::Take(id));
            self.finish_fetch(id, k.id, joy);
            return true;
        }
        self.go(aim, RUN, 0.48, dt);
        if d < 1.3 {
            self.l.body.target.jaw = 0.78;
            self.l.body.target.neck = body::ease((0.6-pos.y)/0.5)*0.62;
        }
        false
    }

    fn finish_fetch(&mut self, id: u32, kind: &str, joy: f32) {
        // a proper throw is worth more than dropping it on his nose
        let far = self.w.get(id).map_or(0.0, |t| self.w.flown(t));
        let pay = 1 + (far > 0.22) as u32 + (far > 0.5) as u32;
        self.s.needs.fun = (self.s.needs.fun + 0.06 + joy * 0.05).min(1.0);
        *self.s.fond.entry(kind.into()).or_insert(0.0) += 0.03;
        let m = self.s.settings.mischief;
        if self.w.rng.chance(0.05 + m * 0.16) {
            // keep-away!
            self.l.todo.extend([Do::Zoom(3.5), Do::Be(rig::BOW, 0.8)]);
        } else if kind.starts_with("plush") && self.w.rng.chance(0.5) {
            self.l.todo.push_back(Do::Kill(1.4));
        }
        self.l.todo.extend([Do::BringIt(0.0), Do::Did(Stat::Fetch, pay)]);
    }

    fn tug(&mut self, id: u32, dt: f32) -> bool {
        let Some(t) = self.w.get(id) else { return true };
        let (yours, bite) = (t.hold == Hold::Cursor, t.bite);
        let his = if t.hold_end == 0 { ROPE_N - 1 } else { 0 };
        let end = self.w.bead(t, his);
        let hand = self.w.bead(t, t.hold_end);
        let me = self.l.body.pos;
        let c = Vec2::new(hand.x, hand.z);
        let mine = self.l.mouth == Some(id);
        if !mine {
            if !yours {
                return true;
            }
            self.l.look = Some((Vec2::new(end.x, end.z), end.y));
            let p = Vec2::new(end.x, end.z);
            let d = p.distance(me);
            if d < 0.8 {
                let bd = &mut self.l.body;
                bd.turn(yaw_to(me,p),6.0,dt);
                bd.vel = (p-me).normalize_or_zero()*((d-0.46)*5.0).clamp(-0.7,1.1);
                bd.stiff = 14.0;
                let mut reach = Self::reach(end.y);
                reach.jaw = 0.68;
                bd.target = reach.mix(&Pose { jaw:0.68, neck:0.68,head_p:0.48,..rig::STAND },body::ease((end.y-0.26)/0.30));
            } else { self.go(p,TROT*1.5,0.48,dt); }
            if end.distance(self.l.body.mouth().0) < 0.19 {
                if let Some(t) = self.w.get_mut(id) {
                    t.bite = his;
                }
                self.start_grip(id);
                self.l.tug = 0.0;
                self.l.t = 0.0;
                self.snd.push(Snd::Growl);
            }
            return self.l.t > 15.0;
        }
        if !yours {
            // you let go. He won
            self.reward(Stat::Tug, 2);
            if let Some(t) = self.w.get_mut(id) {
                t.hold = Hold::Levi;
                t.bite = bite;
            }
            self.l.todo.extend([Do::Zoom(3.0), Do::Kill(1.2), Do::BringIt(0.0)]);
            return true;
        }
        let d = me - c;
        let dist = d.length();
        let dir = d.normalize_or(Vec2::X);
        // the rope is only so long
        let len = 0.95;
        let taut = (dist - len).max(-0.3);
        let strain = (self.w.time * 7.0).sin() * 0.5 + 0.5;
        let pull = 0.55 + strain * 0.5;
        let v = dir * (pull - (taut+0.085).max(0.0)*8.0).max(-3.3);
        self.l.body.vel = v;
        self.l.body.turn(yaw_to(me, c), 6.0, dt);
        self.l.set(Pose { neck: 0.45 + strain * 0.2, fwd: -0.07 - strain * 0.05, ..rig::PULL });
        self.l.look = None;
        let next = me+self.l.body.vel*dt;
        self.l.body.vel = (self.w.clamp(next,0.35,TALL)-me).clamp_length_max(4.0*dt)/dt.max(0.001);
        if self.w.rng.chance(dt * 0.9) {
            self.snd.push(Snd::Growl);
        }
        // hard steady pulling wears him down; he gets tougher as you go
        self.l.tug += (taut.max(0.0) * 2.4 - 0.10) * dt;
        self.l.tug = self.l.tug.max(-0.5);
        self.s.needs.fun = (self.s.needs.fun + dt * 0.03).min(1.0);
        if self.l.tug > 1.0 {
            self.l.mouth = None;
            self.reward(Stat::Tug, 3);
            self.l.todo.extend([Do::Be(Pose { hip: -0.05, ..rig::STAND }, 0.4), Do::Be(rig::BOW, 1.4), Do::Bark(1)]);
            return true;
        }
        if self.l.t > 11.0 + self.s.settings.energy * 5.0 {
            if let Some(t) = self.w.get_mut(id) {
                t.hold = Hold::Levi;
            }
            self.reward(Stat::Tug, 2);
            self.l.todo.extend([Do::Zoom(3.0), Do::Kill(1.2), Do::BringIt(0.0)]);
            return true;
        }
        false
    }

    fn haul(&mut self, side: f32, to_x: f32, dt: f32) -> bool {
        // waiting for the picture to load
        let Some(i) = self.w.photos.iter().position(|p| p.hauled) else {
            if self.no_photos || self.l.t > 6.0 {
                self.no_photos = false;
                self.l.hidden = false;
                let p = self.w.random_spot(self.w.clamp(self.l.body.pos, 0.5, TALL));
                self.l.todo.push_back(Do::Go(p, TROT, 0.3));
                return true;
            }
            self.l.t = self.l.t.max(0.0);
            return false;
        };
        self.l.hidden = false;
        let ppu = self.w.ppu;
        let half = self.w.photos[i].half();
        let bd = &mut self.l.body;
        bd.turn(side*PI/2.0,5.0,dt);
        let tugging = (self.w.time * 5.2).sin();
        let speed = 0.62 + 0.5 * tugging.max(-0.4);
        bd.vel = Vec2::new(-side * speed, 0.0);
        bd.stiff = 12.0;
        bd.target = Pose { head_p: 0.05 + 0.1 * tugging, ..rig::PULL };
        // he has it by the near top corner; the rest drags behind
        let m = self.w.to_screen(self.l.body.mouth().0);
        let floor = self.w.screen_at(m).1.bottom as f32;
        let p = &mut self.w.photos[i];
        let rot = side * (0.10 + 0.05 * tugging);
        p.spin = (rot - p.rot) * 4.0;
        p.rot += (rot - p.rot) * (1.0 - (-dt * 6.0).exp());
        let corner = Vec2::from_angle(p.rot).rotate(Vec2::new(-side * half.x, -half.y * 0.35));
        p.c = m - corner + Vec2::new(side * 4.0, 0.0);
        // none of it hangs off the bottom
        p.c.y = p.c.y.min(floor - half.y);
        p.dirty = true;
        if (self.l.body.pos.x - to_x) * side < 0.0 || self.l.t > 30.0 {
            p.hauled = false;
            p.spin = -side * 1.4;
            self.snd.push(Snd::Thud);
            let me = self.l.body.pos;
            let c = self.w.to_floor(self.w.cursor);
            let aside = self.w.clamp(me + Vec2::new(-side * 0.5, 0.35), 0.4, TALL);
            let _ = ppu;
            self.l.todo.extend([Do::Go(aside, WALK, 0.1), Do::Face(c), Do::Be(Pose { wag: 1.0, wag_hz: 3.0, tongue: 0.6, jaw: 0.3, ..rig::SIT }, 6.0)]);
            return true;
        }
        false
    }

    /// The nearest place all of him shows.
    fn seen(&self, h: Hiding) -> Vec2 {
        let p = self.l.body.pos;
        if h.side == 0.0 {
            // from under the screen he's on, not whatever's below it
            let up = Vec2::new(p.x, h.edge / cam().0 - 0.3);
            return self.w.clamp(up, 0.4, TALL);
        }
        self.w.clamp(Vec2::new(h.edge + h.side * 0.5, p.y), 0.4, TALL)
    }
    /// Another edge of a screen to pop out from: left, right or the bottom, anywhere along it.
    fn nook(&mut self, not: f32) -> Hiding {
        let ppu = self.w.ppu;
        let mut h = Hiding { side: 1.0, edge: 0.0, found: false, step: Seek::Out, t: 0.0, last: 2.6, at: Vec2::ZERO };
        for _ in 0..12 {
            let k = self.w.rng.below(self.w.screens.len().max(1));
            let me = self.l.body.pos;
            let (m, w) = self.w.screens.get(k).copied().unwrap_or_else(|| self.w.screen_at(self.w.to_screen(Vec3::new(me.x, 0.0, me.y))));
            let y = self.w.rng.range(w.top as f32 / ppu + TALL + 0.2, w.bottom as f32 / ppu - 0.1) / cam().0;
            (h.side, h.edge, h.at) = match self.w.rng.below(3) {
                0 => (1.0, m.left as f32 / ppu, Vec2::new(m.left as f32 / ppu, y)),
                1 => (-1.0, m.right as f32 / ppu, Vec2::new(m.right as f32 / ppu, y)),
                _ => {
                    let e = w.bottom as f32 / ppu;
                    (0.0, e, Vec2::new(self.w.rng.range(w.left as f32 / ppu + 0.7, w.right as f32 / ppu - 0.7), e / cam().0))
                }
            };
            if h.edge != not {
                break;
            }
        }
        h
    }
    /// Where he stands when he's this far out of his nook: 0 not at all, 1 plenty to click on.
    fn poke_out(h: &Hiding, out: f32) -> Vec2 {
        let (s, c) = cam();
        if h.side == 0.0 { h.at + Vec2::Y * (TALL + 0.1) * c / s * (1.0 - 0.8 * out) } else { h.at - Vec2::X * h.side * (0.85 - 0.95 * out) }
    }

    /// Hide and seek: off the screen he runs, then out he pops somewhere else. Too slow and he's gone again.
    fn hide(&mut self, secs: f32, dt: f32) -> bool {
        let me = self.l.body.pos;
        let Some(mut h) = self.l.hiding else {
            let m = self.w.screen_at(self.w.to_screen(Vec3::new(me.x, 0.0, me.y))).0;
            let (l, r) = (m.left as f32 / self.w.ppu, m.right as f32 / self.w.ppu);
            let (side, edge) = if me.x - l < r - me.x { (1.0, l) } else { (-1.0, r) };
            self.l.hiding = Some(Hiding { side, edge, found: false, step: Seek::Running, t: 0.0, last: 8.0, at: Vec2::new(edge, me.y) });
            return false;
        };
        h.t += dt;
        match h.step {
            Seek::Running => {
                if self.go(Vec2::new(h.edge - h.side * 1.0, h.at.y), RUN, 0.2, dt) || h.t > h.last {
                    (h.step, h.t, h.last) = (Seek::Away, 0.0, self.w.rng.range(1.0, 2.2));
                }
            }
            Seek::Away => {
                self.l.hidden = true;
                self.l.body.vel = Vec2::ZERO;
                if h.t > h.last {
                    h = self.nook(h.edge);
                    // time to sit down before he shows
                    h.t = -0.5;
                    self.l.hidden = false;
                    let bd = &mut self.l.body;
                    bd.pos = Self::poke_out(&h, 0.0);
                    bd.yaw = h.side * PI / 2.0;
                    // from below he comes up sitting, face first
                    if h.side == 0.0 {
                        (bd.pose, bd.rate) = (rig::SIT, Default::default());
                    }
                    bd.replant();
                    if self.l.t > secs {
                        // you've given up. In he comes
                        self.l.hiding = Some(h);
                        let to = self.seen(h);
                        self.plan([Do::Leap(to, 0.4, 0.5), Do::Bark(2)]);
                        self.l.approach = None;
                        return false;
                    }
                }
            }
            Seek::Out => {
                let ease = |x: f32| body::smooth(x.clamp(0.0, 1.0));
                let out = ease(h.t / 0.4) * ease((h.last - h.t) / 0.35);
                self.l.body.vel = ((Self::poke_out(&h, out) - me) * 10.0).clamp_length_max(3.2);
                self.l.body.turn(h.side * PI / 2.0, 5.0, dt);
                self.l.set(Pose { ear: 0.25 * out, head_r: 0.25 * (h.t * 2.4).sin(), wag: 0.9, tongue: 0.4 * out, jaw: 0.2 * out, ..if h.side == 0.0 { rig::SIT } else { rig::STAND } });
                if h.t > h.last + 0.25 {
                    (h.step, h.t, h.last) = (Seek::Away, 0.0, self.w.rng.range(0.7, 2.0));
                }
            }
        }
        self.l.hiding = Some(h);
        false
    }

    // ---- what now? ----------------------------------------------------------------------------------------

    fn think(&mut self) {
        if self.l.prey.is_some() {
            // still has it, and nothing left to do with it
            return self.plan([Do::Drop, Do::Be(rig::STAND, 0.5)]);
        }
        let st = self.s.settings.clone();
        let n = self.s.needs;
        let me = self.l.body.pos;
        let quiet = self.quiet_now();
        self.l.body.paddle = 0.0;
        // appointments
        if !st.calm && !quiet && self.user_away < 120.0 {
            if st.photos && self.has_photos && self.photo_in <= 0.0 {
                self.photo_in = st.photo_minutes * 60.0 * self.w.rng.range(0.8, 1.25);
                return self.idea("photo");
            }
            if st.presents && self.present_in <= 0.0 {
                self.present_in = 60.0 * self.w.rng.range(18.0, 40.0);
                return self.idea("present");
            }
        }
        let cursor = self.w.to_floor(self.w.cursor);
        let near = cursor.distance(me) < 5.0;
        let toys = self.w.things.iter().any(|t| t.kind.cat == Cat::Toy && t.hold == Hold::Free);
        let active = (0.35 + n.energy) * (0.4 + st.energy);
        let play = (1.3 - n.fun) * active;
        let night = self.night() as u8 as f32;
        let have = |d: Does| self.w.having(d).is_some();
        let on = |c: bool| c as u8 as f32;
        let loud = on(!st.calm && !quiet);
        let mut ideas: Vec<(&'static str, f32)> = vec![
            ("wander", 1.0),
            ("sit", 1.1 + on(st.calm)),
            ("lie", 0.7 + (1.0 - n.energy) + on(st.calm)),
            ("nap", (0.55 - n.energy).max(0.0) * 7.0 + night * 1.6 + on(quiet) * 9.0 + on(self.user_away > 240.0) * 1.5),
            ("chase", loud * on(near && self.cursor_idle < 3.0) * play * 2.2),
            ("sniff", loud * on(near && self.cursor_idle > 5.0) * 0.5 * st.cling),
            ("toy", on(toys) * play * 1.4),
            ("bring", loud * on(toys && self.cursor_idle < 20.0) * play * 0.9),
            ("zoom", loud * play * 0.35 * if self.clock.0 > 17.0 * 60.0 { 1.6 } else { 0.8 } * on(n.energy > 0.5)),
            ("dig", loud * 0.28 * (0.5 + st.mischief)),
            ("scratch", 0.35 + (1.0 - n.clean) * 0.7),
            ("stretch", 0.4),
            ("tail", loud * 0.18 * st.mischief),
            ("love", on(self.cursor_idle < 60.0) * loud * (1.0 - n.love) * st.cling * 1.6),
            ("hungry", on(n.food < 0.3 && self.user_away < 60.0) * 1.4),
            ("hide", loud * 0.10 * st.mischief * on(self.cursor_idle < 30.0)),
            ("bark", loud * 0.12 * on(st.barks)),
            ("roll", 0.16),
            ("hydrant", on(have(Does::Hydrant)) * 0.45),
            ("pool", loud * on(have(Does::Pool)) * play * 0.7),
            ("leaves", loud * on(have(Does::Leaves)) * play * 0.9),
            ("box", on(have(Does::Boxy)) * 0.5),
            ("den", on(have(Does::Den)) * (0.35 + (1.0 - st.brave) * 0.3)),
            ("obstacle", loud * on(have(Does::Jump) || have(Does::Tunnel)) * play * 0.6),
            ("sprinkler", loud * on(self.w.things.iter().any(|t| t.kind.does == Does::Sprinkler && t.on > 0.0)) * 5.0),
            ("butterfly", loud * on(have(Does::Flutter)) * play * 0.9),
            ("launcher", loud * on(have(Does::Launch) && self.w.find("tennis_ball").is_some()) * play * 0.8 * (0.2 + self.s.bond)),
            ("critter", loud * on(self.w.things.iter().any(|t| matches!(t.kind.does, Does::WindUp | Does::Drive) && t.on > 0.0)) * 6.0),
        ];
        for i in &mut ideas {
            if i.0 == self.l.last_idea {
                i.1 *= 0.12;
            }
        }
        let total: f32 = ideas.iter().map(|i| i.1.max(0.0)).sum();
        let mut pick = self.w.rng.f() * total;
        for (id, w) in ideas {
            pick -= w.max(0.0);
            if pick <= 0.0 {
                return self.idea(id);
            }
        }
    }

    /// Turn an idea into a plan.
    pub fn idea(&mut self, id: &'static str) {
        self.l.last_idea = id;
        let me = self.l.body.pos;
        let calm = self.s.settings.calm;
        let spot = |g: &mut Game| {
            if calm {
                Vec2::new(g.w.random_spot(me).x, g.w.bottom(me))
            } else {
                g.w.random_spot(me)
            }
        };
        let c = self.w.to_floor(self.w.cursor);
        let r = |g: &mut Game, a: f32, z: f32| g.w.rng.range(a, z);
        let plan: Vec<Do> = match id {
            "wander" => {
                let to = spot(self);
                let sp = if self.w.rng.chance(0.3) { TROT } else { WALK };
                // rarely the whole way in one go: he stops to smell things
                let mid = me.lerp(to, 0.5);
                let look = r(self, -0.7, 0.7);
                vec![Do::Go(mid, sp, 0.2), Do::Be(if self.w.rng.chance(0.5) { rig::SNIFF } else { Pose { head_y: look, ..rig::STAND } }, 1.2), Do::Go(to, sp, 0.2), Do::Be(rig::STAND, 0.8)]
            }
            "sit" => {
                let s = r(self, 6.0, 20.0);
                let me = self.aside(me);
                vec![Do::Go(me, WALK, 0.15), Do::Face(me + Vec2::new(r(self, -0.8, 0.8), 1.0)), Do::Be(rig::SIT, s)]
            }
            "lie" => {
                let s = r(self, 12.0, 40.0);
                let me = self.aside(me);
                vec![Do::Go(me, WALK, 0.15), Do::Face(me + Vec2::new(r(self, -1.5, 1.5), 1.0)), Do::Be(rig::SIT, 0.6), Do::Be(rig::LIE, s), Do::Be(rig::HEAD_DOWN, s * 0.5), Do::Be(rig::SIT, 0.8)]
            }
            "nap" => {
                let s = r(self, 90.0, 300.0) * if self.night() || self.quiet_now() { 4.0 } else { 1.0 };
                let mut v = vec![];
                let bed = self.w.having(Does::Bed).or_else(|| self.w.having(Does::Den));
                if let Some(b) = bed {
                    let p = self.at(b);
                    v.extend([Do::GoThing(b, WALK, 0.6), Do::Go(p, WALK, 0.1)]);
                } else if calm || self.w.rng.chance(0.6) {
                    let to = Vec2::new(self.w.random_spot(me).x, self.w.bottom(me));
                    v.push(Do::Go(to, WALK, 0.15));
                }
                // round and round before lying down, obviously
                v.extend([Do::Spin(1.8), Do::Face(self.l.body.pos + Vec2::new(0.9, 0.8)), Do::Nap(s)]);
                v
            }
            "chase" => vec![Do::Chase(r(self, 6.0, 12.0)), Do::Be(Pose { wag: 0.7, ..rig::STAND }, 0.8)],
            "sniff" => {
                let to = self.beside_cursor(0.42);
                vec![Do::Go(to, WALK, 0.15), Do::Face(c), Do::Be(rig::SNIFF, 2.0), Do::Be(Pose { head_r: 0.35, ..rig::STAND }, 1.2)]
            }
            "toy" | "bring" => {
                let Some(t) = self.pick_toy() else { return };
                let mut v = vec![Do::GoThing(t, TROT, 0.38), Do::Take(t)];
                if id == "bring" {
                    v.push(Do::BringIt(0.0));
                } else {
                    let to = spot(self);
                    let to = me.lerp(to, 0.4);
                    if self.w.rng.chance(0.5) {
                        v.push(Do::Kill(1.3));
                    }
                    v.extend([Do::Go(to, TROT, 0.2), Do::Be(Pose { jaw: 0.4, neck: 0.3, ..rig::LIE }, r(self, 4.0, 10.0)), Do::Drop]);
                }
                v
            }
            "zoom" => vec![Do::Be(rig::BOW, 0.7), Do::Zoom(r(self, 4.0, 8.0)), Do::Be(rig::LIE, 4.0)],
            "dig" if self.w.rips.iter().filter(|r| r.is == crate::rip::Is::Torn).count() < 2 => {
                let seed = self.w.rng.below(1 << 24) as u64;
                let reach = crate::rip::Rip::new(0, Vec2::ZERO, 1.0, seed).reach();
                match self.w.rip_spot(me, reach) {
                    Some((at, him)) => {
                        self.next_rip = Some(seed);
                        let see = him.lerp(at, 0.5) + Vec2::Y * 0.16;
                        vec![Do::Go(him, WALK, 0.06), Do::Face(see), Do::Be(rig::SNIFF, 1.0), Do::Tear(at), Do::Be(Pose { head_r: 0.3, wag: 1.0, wag_hz: 3.2, jaw: 0.4, tongue: 0.5, ..rig::STAND }, 2.2)]
                    }
                    None => vec![Do::Dig(2.8)],
                }
            }
            "dig" => {
                let to = me.lerp(spot(self), 0.4);
                vec![Do::Go(to, WALK, 0.2), Do::Be(rig::SNIFF, 1.4), Do::Dig(2.8), Do::Be(Pose { head_r: 0.3, ..rig::STAND }, 0.9)]
            }
            "scratch" => vec![Do::Be(rig::SIT, 0.5), Do::Scratch(r(self, 1.6, 3.0)), Do::Shake(0.6)],
            "stretch" => vec![Do::Be(rig::STRETCH, 1.7), Do::Be(Pose { hip: 0.0, fwd: 0.06, head_p: -0.4, ..rig::STAND }, 0.8)],
            "tail" => vec![Do::Spin(0.8), Do::Spin(0.65), Do::Spin(0.55), Do::Be(Pose { head_r: 0.5, ..rig::SIT }, 1.6)],
            "love" => {
                let to = self.beside_cursor(0.5);
                vec![Do::Go(to, TROT, 0.25), Do::Face(c), Do::Be(Pose { wag: 0.8, head_p: -0.25, ..rig::SIT }, 3.5), Do::Be(rig::PAW, 1.6), Do::Be(Pose { wag: 0.5, ..rig::SIT }, 3.0)]
            }
            "hungry" => {
                let to = self.beside_cursor(0.6);
                vec![Do::Go(to, WALK, 0.3), Do::Face(c), Do::Be(Pose { head_p: -0.2, head_r: 0.3, lid: 0.25, ..rig::SIT }, 5.0), Do::Be(rig::BEG, 1.8), Do::Be(rig::SIT, 2.0)]
            }
            "hide" => {
                vec![Do::Hide(22.0)]
            }
            "bark" => vec![Do::Be(Pose { ear: 0.35, head_y: 0.5, ..rig::STAND }, 0.9), Do::Bark(2), Do::Be(Pose { head_r: 0.3, ..rig::STAND }, 1.0)],
            "roll" => vec![Do::Be(rig::LIE, 0.7), Do::Roll(1.4), Do::Be(rig::BACK, 3.0), Do::Be(rig::LIE, 0.6), Do::Shake(0.7)],
            "photo" => {
                let side = if self.w.rng.chance(0.5) { 1.0 } else { -1.0 };
                let px = self.w.to_screen(Vec3::new(me.x, 0.0, me.y));
                let m = self.w.screen_at(px).1;
                let edge = if side > 0.0 { m.right } else { m.left } as f32 / self.w.ppu;
                let to = edge - side * r(self, 3.4, 5.5);
                self.letgo();
                let down = self.w.rng.range(m.top as f32 + 0.45 * (m.bottom - m.top) as f32, m.bottom as f32);
                let z = self.w.clamp(Vec2::new(me.x, down / (self.w.ppu * cam().0)), 0.5, TALL).y;
                vec![Do::Go(Vec2::new(me.x + side * 0.6, z), TROT, 0.4), Do::Leave(side, true), Do::Haul(side, to)]
            }
            "present" => {
                let side = if self.w.rng.chance(0.5) { 1.0 } else { -1.0 };
                self.letgo();
                // something of his, or now and then something... found
                let missing: Vec<&'static str> = catalog::of(Cat::Find).map(|i| i.id).filter(|i| !self.s.finds.contains(*i)).collect();
                let boxed: Vec<&'static str> = catalog::of(Cat::Toy).filter(|i| self.s.has(i.id) > 0 && self.w.find(i.id).is_none() && !matches!(i.shape, catalog::Shape::Fixed(_))).map(|i| i.id).collect();
                let what = if !missing.is_empty() && (boxed.is_empty() || self.w.rng.chance(0.45)) { missing[self.w.rng.below(missing.len())] } else if !boxed.is_empty() { boxed[self.w.rng.below(boxed.len())] } else { return };
                vec![Do::Leave(side, false), Do::Bring(what, side)]
            }
            "hydrant" => {
                let Some(t) = self.w.having(Does::Hydrant) else { return };
                let p = self.at(t);
                let by = self.w.clamp(p + Vec2::new(-0.36, 0.05), 0.3, TALL);
                vec![Do::GoThing(t, WALK, 0.5), Do::Be(rig::SNIFF, 1.6), Do::Go(by, WALK, 0.08), Do::Face(by - Vec2::Y), Do::Be(rig::LEG_UP, 1.8), Do::Be(Pose { wag: 0.5, ..rig::STAND }, 0.5)]
            }
            "pool" => {
                let Some(t) = self.w.having(Does::Pool) else { return };
                let p = self.at(t);
                let out = self.w.clamp(p + Vec2::new(0.9, 0.7), 0.4, TALL);
                vec![Do::GoThing(t, TROT, 0.9), Do::Leap(p, 0.4, 0.5), Do::Splash, Do::Be(rig::BOW, 0.8), Do::Splash, Do::Be(Pose { wag: 0.9, tongue: 0.7, jaw: 0.3, ..rig::SIT }, 4.0), Do::Leap(out, 0.35, 0.5), Do::Shake(1.4)]
            }
            "leaves" => {
                let Some(t) = self.w.having(Does::Leaves) else { return };
                let p = self.at(t);
                vec![Do::GoThing(t, TROT, 1.0), Do::Be(rig::BOW, 0.6), Do::Leap(p, 0.55, 0.6), Do::Leaves(t), Do::Roll(1.2), Do::Leaves(t), Do::Be(rig::BACK, 1.5), Do::Be(rig::LIE, 2.0), Do::Shake(0.8)]
            }
            "box" | "den" => {
                let Some(t) = self.w.having(if id == "box" { Does::Boxy } else { Does::Den }) else { return };
                let p = self.at(t);
                let front = self.w.clamp(p + Vec2::Y * 0.8, 0.3, TALL);
                let mut v = vec![Do::Go(front, WALK, 0.15)];
                v.push(if id == "box" { Do::Leap(p, 0.45, 0.5) } else { Do::Go(p, WALK, 0.08) });
                v.extend([Do::Face(p + Vec2::Y), Do::Be(if id == "box" { rig::SIT } else { rig::LIE }, r(self, 10.0, 25.0))]);
                v.push(if id == "box" { Do::Leap(front, 0.45, 0.5) } else { Do::Go(front, WALK, 0.1) });
                v
            }
            "obstacle" => {
                let Some((t, d, p)) = self.w.things.iter().find(|t| matches!(t.kind.does, Does::Jump | Does::Tunnel)).map(|t| (t.id, t.kind.does, Vec2::new(t.pos.x, t.pos.z))) else { return };
                let mut v = self.obstacle(t, d, p, TROT * 1.4);
                v.push(Do::Be(rig::BOW, 0.8));
                v
            }
            "sprinkler" => {
                let Some(t) = self.w.having(Does::Sprinkler) else { return };
                let p = self.at(t);
                let a = r(self, 0.0, TAU);
                let mut v = vec![];
                for i in 0..5 {
                    v.push(Do::Go(self.w.clamp(p + Vec2::from_angle(a + i as f32 * 2.2) * 0.7, 0.3, TALL), RUN * 0.8, 0.25));
                }
                v.extend([Do::Splash, Do::Be(Pose { jaw: 0.7, head_p: -0.3, ..rig::BOW }, 0.8), Do::Shake(1.2)]);
                v
            }
            "butterfly" | "critter" => {
                let want = |d: Does| if id == "butterfly" { d == Does::Flutter } else { matches!(d, Does::WindUp | Does::Drive) };
                let Some(t) = self.w.things.iter().find(|t| want(t.kind.does) && (t.on > 0.0 || id == "butterfly")).map(|t| t.id) else { return };
                let p = self.w.clamp(self.at(t),0.35,TALL);
                let near = me.lerp(p, 0.8);
                vec![Do::GoThing(t, RUN * 0.7, 0.8), Do::Pounce(p, 0.0), Do::GoThing(t, RUN * 0.7, 0.7), Do::Leap(near, 0.5, 0.5), Do::Be(Pose { head_r: 0.35, ..rig::SIT }, 1.0)]
            }
            "launcher" => {
                let (Some(l), Some(b)) = (self.w.having(Does::Launch), self.w.find("tennis_ball")) else { return };
                let by = self.w.clamp(self.at(l) + Vec2::new(0.42, 0.1), 0.3, TALL);
                vec![Do::GoThing(b, TROT, 0.38), Do::Take(b), Do::Go(by, TROT, 0.12), Do::Drop, Do::Be(rig::BOW, 0.5), Do::Launch(l)]
            }
            _ => vec![Do::Be(rig::STAND, 1.0)],
        };
        self.l.t = 0.0;
        self.l.todo.extend(plan);
    }

    fn pick_toy(&mut self) -> Option<u32> {
        let mut best = None;
        let c: Vec<(u32, f32)> = self.w.things.iter().filter(|t| t.kind.cat == Cat::Toy && t.hold == Hold::Free && !matches!(t.kind.shape, catalog::Shape::Fixed(_))).map(|t| (t.id, t.kind.joy + self.s.fond.get(t.kind.id).copied().unwrap_or(0.0).min(1.0))).collect();
        for (id, s) in c {
            let s = s * self.w.rng.range(0.5, 1.2);
            if best.is_none_or(|(_, b)| s > b) {
                best = Some((id, s));
            }
        }
        best.map(|b| b.0)
    }

    /// First sight of you today, or after a while.
    pub fn hello(&mut self, day: &str, seed: u64, away_hours: f32) {
        let fresh = self.s.new_day(day, seed, self.has_photos);
        if fresh {
            self.s.coins += save::HELLO;
            self.s.bond = (self.s.bond + 0.01).min(1.0);
            self.dirty = true;
        }
        let leap = day.get(..4).and_then(|y| y.parse::<u32>().ok()).is_some_and(|y| y % 4 == 0);
        let birthday = self.s.settings.birthday.is_some_and(|b| b == (self.clock.1, self.clock.2) || b == (2, 29) && !leap && (self.clock.1, self.clock.2) == (2, 28));
        if self.l.parked && !birthday {
            return;
        }
        if fresh || away_hours > 4.0 {
            let to = self.beside_cursor(0.6);
            let mut v = vec![Do::Go(to, RUN, 0.3), Do::Spin(0.6), Do::Leap(to, 0.3, 0.45), Do::Hearts(5), Do::Bark(1), Do::Be(rig::BOW, 1.2)];
            if self.s.hints.is_empty() && self.s.stats.is_empty() {
                *self.s.hints.entry("hello".into()).or_insert(0) += 1;
                v.extend([Do::Face(to + Vec2::Y), Do::Say("Hi, I'm Levi! Rub my head."), Do::Be(Pose { wag: 1.0, tongue: 0.4, jaw: 0.25, ..rig::SIT }, 5.0)]);
            }
            if away_hours > 72.0 {
                v.extend([Do::Zoom(6.0), Do::Hearts(6)]);
            }
            self.up();
            self.plan(v);
            if fresh {
                let at = self.l.head();
                self.w.coins(at, save::HELLO);
            }
        }
        if birthday && fresh {
            self.s.wearing.insert("party_hat".into(), 8);
            self.s.owned.entry("party_hat".into()).or_insert(1);
            *self.s.owned.entry("birthday_cake".into()).or_insert(0) += 1;
            self.tell("Happy birthday Levi!");
        }
    }

    pub fn cancel_photo(&mut self) {
        self.no_photos = true;
    }
    pub fn add_photo(&mut self, path: crate::photos::Src, tex: usize, size: Vec2) {
        let long = 2.0 * self.w.ppu;
        let k = long / size.x.max(size.y);
        self.w.photos.push(Photo { path, tex, size: size * k, c: Vec2::splat(-9999.0), v: Vec2::ZERO, rot: 0.0, spin: 0.0, held: false, grab: Vec2::ZERO, resizing: false, hauled: true, pinned: false, age: 0.0, hover: false, seen: false, gone: false, sprite: None, dirty: true });
        // never more than four about the place
        while self.w.photos.iter().filter(|p| !p.pinned && !p.gone).count() > 4 {
            if let Some(p) = self.w.photos.iter_mut().find(|p| !p.pinned && !p.gone) {
                p.gone = true;
            }
        }
    }

    /// Pictures per second this moment deserves.
    pub fn fps(&self) -> u32 {
        let l = &self.l;
        let fast = if self.s.settings.smooth { 60 } else { 30 };
        if l.held || self.w.lively() || l.pet > 0.0 {
            return fast;
        }
        if l.body.motion >= 1.0 {
            return if l.body.vel.length() > 1.1 || l.body.y > 0.0 || l.body.shake > 0.0 { fast } else { 30 };
        }
        if l.body.motion > 0.0 {
            return 30;
        }
        if l.asleep { 8 } else { 12 }
    }

    #[allow(dead_code)]
    pub fn goals(&self) -> &[Goal] {
        &self.s.goals
    }
}

trait Xz {
    fn xz_(self) -> Vec2;
}
impl Xz for Vec3 {
    fn xz_(self) -> Vec2 {
        Vec2::new(self.x, self.z)
    }
}
#[allow(unused)]
fn _keep(_: Quat) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::win::RECT;
    #[test]
    fn he_catches_every_sort_of_animal_and_puts_it_down() {
        for (i, k) in wild::KINDS.iter().enumerate() {
            let mut g = game();
            g.w.rng.0 = 99 + i as u64 * 7;
            g.s.needs.energy = 1.0;
            g.stray(k.id);
            let (mut shot, mut down) = (None, None);
            for f in 0..60 * 45 {
                g.update(1.0 / 60.0);
                if let Some(id) = g.trophy.take() {
                    assert_eq!(g.l.prey, Some(id));
                    shot = Some(f / 60);
                }
                for c in &g.w.wild {
                    assert!(c.at().is_finite() && c.stretched() < 0.25, "{} fell apart: {}", k.id, c.stretched());
                }
                if shot.is_some() && g.l.prey.is_none() {
                    down = g.w.wild.iter().find(|c| c.is == wild::Is::Down).map(|c| c.id);
                    break;
                }
            }
            println!("{} caught after {shot:?} s", k.id);
            let id = down.unwrap_or_else(|| panic!("{}: caught {shot:?}, never put down", k.id));
            // it comes to rest, on the floor, in one piece
            for _ in 0..60 * 7 {
                g.update(1.0 / 60.0);
            }
            let c = g.w.beast(id).unwrap();
            assert!(!c.moving() && c.stretched() < 0.04 && c.at().y < 0.2, "{}: {} {}", k.id, c.stretched(), c.at());
            assert!(g.w.shows(c.pos));
            assert_eq!(g.s.stats.get(&Stat::Hunt), Some(&1));
            // a click clears it away, and the floor with it
            g.w.clean(id);
            for _ in 0..120 {
                g.update(1.0 / 60.0);
            }
            assert!(g.w.wild.is_empty() && g.w.stains.is_empty(), "{} left a mess", k.id);
        }
    }
    #[test]
    fn he_only_watches_when_hes_been_told_to_sit() {
        let mut g = game();
        g.click();
        g.stray("fox");
        for _ in 0..60 * 30 {
            g.update(1.0 / 60.0);
        }
        assert!(g.l.parked && g.l.prey.is_none() && g.w.wild.is_empty());
    }
    fn game() -> Game {
        let mut g = Game::new(Save::default(), 11, vec![(RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, RECT { left: 0, top: 0, right: 1920, bottom: 1032 })], 150.0);
        g.s.settings.photos = false;
        g.s.settings.presents = false;
        g.w.cursor = Vec2::new(900.0, 500.0);
        g
    }
    fn run(g: &mut Game, secs: f32) {
        for _ in 0..(secs * 30.0) as usize {
            g.update(1.0 / 30.0);
            let p = g.l.body.pos;
            assert!(p.is_finite() && g.l.body.solved.pos.iter().all(|p| p.is_finite()), "lost him doing {:?}", g.l.todo.front());
        }
    }
    #[test]
    fn every_idea_finishes_and_leaves_him_on_screen() {
        for id in ["wander", "sit", "lie", "chase", "sniff", "toy", "bring", "zoom", "dig", "scratch", "stretch", "tail", "love", "hungry", "hide", "bark", "roll", "present", "hydrant", "pool", "leaves", "box", "den", "obstacle", "sprinkler", "butterfly", "critter", "launcher"] {
            let mut g = game();
            for i in catalog::ITEMS {
                g.s.owned.insert(i.id.into(), 1);
            }
            for i in ["tennis_ball", "fire_hydrant", "kiddie_pool", "leaf_pile", "cardboard_box", "crate_den", "agility_jump", "sprinkler", "butterfly", "windup_mouse", "ball_launcher"] {
                assert!(g.take_out(i, false).is_some(), "{i}");
            }
            run(&mut g, 2.0);
            for t in &mut g.w.things {
                if matches!(t.kind.does, Does::Sprinkler | Does::WindUp) {
                    t.on = 5.0;
                }
            }
            g.clear();
            g.letgo();
            g.idea(id);
            assert!(!g.l.todo.is_empty(), "{id} came to nothing");
            let mut t = 0.0;
            while !g.l.todo.is_empty() && t < 80.0 && g.l.last_idea == id {
                run(&mut g, 0.5);
                t += 0.5;
            }
            assert!(t < 80.0, "{id} never ends: {:?}", g.l.todo.front());
            let p = g.w.to_screen(Vec3::new(g.l.body.pos.x, 0.0, g.l.body.pos.y));
            assert!(p.x > -20.0 && p.x < 1940.0 && p.y > 0.0 && p.y < 1100.0, "{id} left him at {p}");
        }
    }
    #[test]
    fn sit_means_sit() {
        let mut g = game();
        g.take_out("tennis_ball", false);
        g.click();
        run(&mut g, 2.0);
        let at = g.l.body.pos;
        let b = g.w.find("tennis_ball").unwrap();
        g.w.kick(b, Vec3::new(-5.0, 3.0, -3.0), Vec3::ZERO);
        g.photo_in = 0.0;
        g.present_in = 0.0;
        for i in 0..40 {
            g.w.cursor = Vec2::new(300.0 + i as f32 * 20.0, 300.0);
            g.cursor_idle = 0.0;
            run(&mut g, 1.0);
        }
        assert!(g.l.parked && g.l.body.pos.distance(at) < 0.01, "he got up");
        g.click();
        assert!(!g.l.parked);
    }
    #[test]
    fn a_thrown_ball_comes_back_and_pays() {
        let mut g = game();
        let b = g.take_out("tennis_ball", false).unwrap();
        run(&mut g, 1.5);
        g.clear();
        g.w.kick(b, Vec3::new(4.0, 3.0, -4.0), Vec3::ZERO);
        let mut t = 0;
        while g.s.stats.get(&Stat::Fetch).is_none() && t < 60 {
            run(&mut g, 0.5);
            t += 1;
        }
        assert!(t < 60, "never brought it back: {:?}", g.l.todo);
        assert!(g.s.coins > Save::default().coins);
    }
    #[test]
    fn he_peeks_over_the_bottom_edge_and_comes_back_out() {
        let mut g = game();
        let head = |g: &Game| g.w.to_screen(g.l.body.joint(b::HEAD));
        let paws = |g: &Game| g.w.to_screen(g.l.body.joint(b::LEG[0] + 2)).y;
        g.pick_up();
        g.w.cursor = Vec2::new(1500.0, 1020.0);
        run(&mut g, 1.2);
        assert!(g.l.peek, "he shows you before you let go");
        g.put_down(None);
        run(&mut g, 90.0);
        assert!(g.l.peek && head(&g).y < 1032.0 - 15.0 && head(&g).y > 1032.0 - 75.0 && paws(&g) > 1040.0, "{} {}", head(&g), paws(&g));
        assert!((head(&g).x - 1500.0).abs() < 40.0 && g.on_him(head(&g)) && !g.on_him(Vec2::new(1500.0, 1040.0)), "{} {} {}", head(&g), g.on_him(head(&g)), g.edge());
        // along the edge, past the end, and he's still peeking
        g.w.cursor = head(&g);
        g.pick_up();
        for x in [900.0, 300.0, -50.0, 640.0] {
            g.w.cursor = Vec2::new(x, 1000.0);
            run(&mut g, 1.0);
            assert!(g.l.peek && (head(&g).x - x.max(39.0)).abs() < 40.0, "{x} {}", head(&g));
        }
        g.put_down(None);
        // a boop ducks him out of sight and he comes back
        g.boop();
        run(&mut g, 0.55);
        assert!(head(&g).y > 1032.0, "ducks {}", head(&g));
        run(&mut g, 2.0);
        assert!(head(&g).y < 1020.0);
        // saved and opened again, he's in the same place
        g.note();
        let again = Game::new(g.s.clone(), 3, g.w.screens.clone(), 150.0);
        assert!(again.l.peek && again.l.body.pos.distance(g.l.body.pos) < 0.05);
        // and out he comes
        g.w.cursor = head(&g);
        g.pick_up();
        g.w.cursor = Vec2::new(700.0, 500.0);
        run(&mut g, 1.0);
        assert!(!g.l.peek && !g.l.parked);
        g.put_down(None);
        run(&mut g, 2.0);
        assert!(!g.l.peek && paws(&g) < 1032.0 && g.l.dip == 0.0);
        // asked to by the menu, and called away again
        g.command(Cmd::Peek);
        run(&mut g, 4.0);
        assert!(g.l.peek && paws(&g) > 1040.0 && head(&g).y < 1020.0);
        g.command(Cmd::Come);
        run(&mut g, 2.0);
        assert!(!g.l.peek && paws(&g) < 1040.0, "{}", paws(&g));
    }
    #[test]
    fn dropping_him_at_the_bottom_parks_him() {
        let mut g = game();
        g.pick_up();
        g.w.cursor = Vec2::new(1500.0, 950.0);
        run(&mut g, 1.0);
        g.put_down(None);
        run(&mut g, 2.0);
        let p = g.w.to_screen(Vec3::new(g.l.body.pos.x, 0.0, g.l.body.pos.y));
        assert!(g.l.parked && p.y > 990.0 && p.y < 1032.0, "{p}");
    }
    #[test]
    fn all_of_him_stays_below_the_top_edge() {
        let mut g = game();
        g.take_out("tennis_ball", false);
        for i in 0..240 {
            // tease him along the very top
            g.w.cursor = Vec2::new(960.0 + 900.0 * (i as f32 * 0.21).sin(), 4.0);
            g.cursor_idle = 0.0;
            if i % 40 == 0 {
                g.clear();
                g.idea(["chase", "zoom", "love", "wander", "roll", "tail"][i / 40]);
            }
            if i % 23 == 0 {
                let b = g.w.find("tennis_ball").unwrap();
                g.w.kick(b, Vec3::new(1.0, 5.0, -9.0), Vec3::ZERO);
            }
            for _ in 0..15 {
                g.update(1.0 / 60.0);
                let b = &g.l.body;
                let top = (0..crate::rig::N).map(|j| g.w.to_screen(b.joint(j)).y).fold(f32::MAX, f32::min);
                assert!(top > 0.0, "part of him is at {top} doing {:?}", g.l.todo.front());
            }
        }
    }
    #[test]
    fn his_eyes_and_body_follow_a_toy_in_your_hand() {
        for parked in [false, true] {
            let mut g = game();
            let id = g.take_out("tennis_ball", true).unwrap();
            if parked {
                g.click();
            }
            for i in 0..60 * 12 {
                let a = i as f32 / 60.0 * 0.7;
                g.w.cursor = Vec2::new(960.0 + 420.0 * a.sin(), 600.0 + 220.0 * a.cos());
                g.update(1.0 / 60.0);
                if i > 180 {
                    let t = g.w.get(id).unwrap();
                    let to = yaw_to(g.l.body.pos, Vec2::new(t.pos.x, t.pos.z));
                    let look = g.l.body.yaw + g.l.body.pose.head_y;
                    assert!(parked || wrap(to - look).abs() < 0.75, "looking {} away at {i}, {:?}", wrap(to - look), g.l.todo.front());
                    assert!(parked || g.l.body.pos.distance(Vec2::new(t.pos.x, t.pos.z)) < 1.8);
                }
            }
            assert_eq!(g.l.parked, parked);
            g.w.throw(id);
            for _ in 0..30 {
                g.update(1.0 / 60.0);
            }
            assert!(parked || !matches!(g.l.todo.front(), Some(Do::Tempt(_))));
        }
    }
    #[test]
    fn food_gets_eaten_and_fills_him() {
        let mut g = game();
        g.s.needs.food = 0.2;
        g.take_out("kibble", false).unwrap();
        run(&mut g, 14.0);
        assert!(g.s.needs.food > 0.7, "food {}, doing {:?}", g.s.needs.food, g.l.todo.front());
        assert_eq!(g.s.has("kibble"), 2);
    }
    #[test]
    fn a_long_day_stays_sane() {
        let mut g = game();
        for i in ["old_soccer_ball", "tennis_ball"] {
            g.take_out(i, false);
        }
        for _ in 0..40 {
            run(&mut g, 60.0);
            g.cursor_idle = 100.0;
        }
        assert!(g.w.things.len() <= 12 && g.w.puffs.len() < 20);
    }
}

#[cfg(test)]
mod edges {
    use super::*;
    use crate::win::RECT;
    /// A toy anywhere on the screen, right up against any edge: he gets it, or he leaves it. He never stands there wanting it.
    #[test]
    fn never_stuck_on_a_toy_at_the_edge() {
        let mut worst = (0.0f32, String::new());
        let mut missed = vec![];
        for kind in ["tennis_ball", "old_soccer_ball", "stick", "rope", "frisbee", "biscuit"] {
            for (nx, ny) in [(0.0, 0.0), (0.5, 0.0), (1.0, 0.0), (0.0, 0.3), (1.0, 0.3), (0.0, 0.6), (1.0, 0.6), (0.0, 1.0), (0.5, 1.0), (1.0, 1.0)] {
                let mut s = Save::default();
                s.owned.insert(kind.into(), 3);
                s.settings.wild = false;
                s.settings.presents = false;
                s.needs.food = 0.5;
                let screen = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
                let mut g = Game::new(s, 7, vec![(screen, RECT { bottom: 1032, ..screen })], 150.0);
                g.w.cursor = Vec2::new(960.0, 900.0);
                g.take_out(kind, false);
                let Some(id) = g.w.find(kind) else { continue };
                g.l.todo.clear();
                g.l.body.pos = g.w.to_floor(Vec2::new(960.0, 800.0));
                g.l.body.replant();
                let to = g.w.to_floor(Vec2::new(1920.0 * nx, 1032.0 * ny));
                g.w.shove(id, Vec3::new(to.x, 0.3, to.y));
                g.update(1.0 / 60.0);
                g.plan([if kind == "biscuit" { Do::Eat(id, 0.0) } else { Do::Fetch(id, 0.0) }]);
                let (mut still, mut had) = (0.0f32, false);
                for f in 0..60 * 24 {
                    g.update(1.0 / 60.0);
                    had |= g.l.mouth == Some(id) || g.w.get(id).is_none_or(|t| t.wear > 0.0);
                    let after = matches!(g.l.todo.front(), Some(Do::Fetch(..) | Do::GoThing(..) | Do::Take(_) | Do::Eat(..))) && !had;
                    still = if after && g.l.body.vel.length() < 0.15 { still + 1.0 / 60.0 } else { 0.0 };
                    if still > worst.0 {
                        worst = (still, format!("{kind} at {nx},{ny} after {:.0}s {:?}", f as f32 / 60.0, g.l.todo.front()));
                    }
                }
                if !had {
                    missed.push(format!("{kind}@{nx},{ny} rests {:?}", g.w.get(id).map(|t| g.w.to_screen(t.pos).round())));
                }
            }
        }
        eprintln!("worst wait {:.1}s: {}\nnever got ({}): {missed:#?}", worst.0, worst.1, missed.len());
        assert!(worst.0 < 2.0 && missed.is_empty());
    }
}

#[cfg(test)]
mod seeking {
    use super::*;
    use crate::win::RECT;
    fn game(two: bool) -> Game {
        let s = |l: i32| (RECT { left: l, top: 0, right: l + 1920, bottom: 1080 }, RECT { left: l, top: 0, right: l + 1920, bottom: 1032 });
        let mut save = Save::default();
        save.settings.wild = false;
        let mut g = Game::new(save, 7, if two { vec![s(0), s(1920)] } else { vec![s(0)] }, 150.0);
        g.w.cursor = Vec2::new(900.0, 400.0);
        g
    }
    /// Off he runs, and out he pops: somewhere new each time, and always with enough of him showing to click.
    #[test]
    fn pops_out_all_over_and_can_be_caught() {
        for two in [false, true] {
            let mut g = game(two);
            g.command(Cmd::Seek);
            let (mut spots, mut was, mut hit) = (vec![], Seek::Running, 0);
            for f in 0..60 * 50 {
                g.update(1.0 / 60.0);
                let Some(h) = g.l.hiding else { panic!("gave up at {f}") };
                if h.step == Seek::Running {
                    g.pat();
                    assert!(g.l.hiding.is_some_and(|h| !h.found), "caught before he'd hidden");
                }
                if h.step == Seek::Out && was == Seek::Away {
                    spots.push((h.side as i32, h.edge as i32, h.at.x as i32, h.at.y as i32));
                    hit = 0;
                }
                if h.step == Seek::Out {
                    // anywhere on the screens that counts as him
                    let near = g.w.to_screen(g.l.body.joint(b::CHEST));
                    let on = (-12..=12).flat_map(|x| (-12..=12).map(move |y| Vec2::new(x as f32, y as f32) * 12.0)).filter(|d| {
                        let p = near + *d;
                        g.w.screens.iter().any(|(m, _)| p.x >= m.left as f32 && p.x < m.right as f32 && p.y >= 0.0 && p.y < 1080.0) && g.on_him(p)
                    }).count();
                    hit = hit.max(on);
                }
                if h.step == Seek::Away && was == Seek::Out {
                    assert!(hit > 25, "only {hit} spots to click at {:?}", spots.last());
                }
                was = h.step;
            }
            assert!(spots.len() >= 8, "{spots:?}");
            assert!([-1, 0, 1].iter().all(|k| spots.iter().any(|s| s.0 == *k)), "{spots:?}");
            assert!(spots.windows(2).all(|w| w[0].1 != w[1].1), "{spots:?}");
            println!("{spots:?}");
            while g.l.hiding.is_some_and(|h| h.step != Seek::Out || h.t < 1.0) {
                g.update(1.0 / 60.0);
            }
            g.pat();
            assert_eq!(g.s.stats.get(&Stat::Seek), Some(&1));
            for _ in 0..240 {
                g.update(1.0 / 60.0);
            }
            assert!(g.l.hiding.is_none() && !g.l.hidden && g.w.clamp(g.l.body.pos, 0.3, TALL).distance(g.l.body.pos) < 0.15, "left out there: {:?}", g.l.body.pos);
        }
    }
    /// Nobody looks for him: he comes back by himself.
    #[test]
    fn comes_back() {
        let mut g = game(false);
        g.command(Cmd::Seek);
        for _ in 0..60 * 75 {
            g.update(1.0 / 60.0);
        }
        assert!(g.l.hiding.is_none() && !g.l.hidden && g.w.clamp(g.l.body.pos, 0.3, TALL).distance(g.l.body.pos) < 0.3, "{:?}", g.l.body.pos);
    }
}
