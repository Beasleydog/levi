//! A pretend mouse for checks, so they never touch the real one.

use crate::app::Ev;
use std::sync::Mutex;
use std::time::Instant;

struct Mouse {
    path: ((f32, f32), (f32, f32)),
    since: Instant,
    secs: f32,
    down: bool,
}
static MOUSE: Mutex<Option<Mouse>> = Mutex::new(None);

/// Slide it somewhere, holding the button on the way if `down`.
pub fn slide(to: (f32, f32), secs: f32, down: bool) {
    let from = at().map_or(to, |c| (c.0 as f32, c.1 as f32));
    let was = MOUSE.lock().unwrap().replace(Mouse { path: (from, to), since: Instant::now(), secs, down }).is_some_and(|m| m.down);
    if was != down {
        crate::win::push(if down { Ev::Press } else { Ev::Release });
    }
}
pub fn at() -> Option<(i32, i32)> {
    MOUSE.lock().unwrap().as_ref().map(|f| {
        let k = (f.since.elapsed().as_secs_f32() / f.secs.max(0.001)).min(1.0);
        let (a, b) = f.path;
        ((a.0 + (b.0 - a.0) * k) as i32, (a.1 + (b.1 - a.1) * k) as i32)
    })
}
pub fn down() -> Option<bool> {
    MOUSE.lock().unwrap().as_ref().map(|m| m.down)
}
pub fn warp(x: i32, y: i32) -> bool {
    let p = (x as f32, y as f32);
    MOUSE.lock().unwrap().as_mut().map(|m| m.path = (p, p)).is_some()
}
