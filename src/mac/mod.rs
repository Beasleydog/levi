//! The Mac side: see-through overlays, the little window that catches clicks on him, the paw in
//! the menu bar, menus, and looking at where other windows are.
//!
//! Everything outside this folder counts in pixels from the top left of the main screen. Macs
//! count in points, half of them from the bottom, so it's all turned round on the way through.

pub mod gpu;
pub mod pics;
pub mod speaker;

use crate::app::Ev;
use crate::pretend;
use crate::save::{self, Cmd};
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{define_class, msg_send, sel, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::*;
use objc2_quartz_core::CALayer;
use std::cell::Cell;
use std::ffi::c_void;
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::Duration;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

static QUEUE: Mutex<Vec<Ev>> = Mutex::new(Vec::new());
pub fn push(e: Ev) {
    QUEUE.lock().unwrap().push(e);
}
fn main_thread() -> MainThreadMarker {
    MainThreadMarker::new().expect("the main thread")
}
fn app() -> Retained<NSApplication> {
    NSApplication::sharedApplication(main_thread())
}
pub fn events() -> Vec<Ev> {
    let app = app();
    while let Some(e) = app.nextEventMatchingMask_untilDate_inMode_dequeue(NSEventMask::Any, Some(&NSDate::distantPast()), unsafe { NSDefaultRunLoopMode }, true) {
        app.sendEvent(&e);
    }
    std::mem::take(&mut *QUEUE.lock().unwrap())
}
/// Macs keep temporary things until a pool is emptied, so empty one after every turn.
pub fn pool<T>(f: impl FnOnce() -> T) -> T {
    objc2::rc::autoreleasepool(|_| f())
}

/// Pixels to a point: that of the sharpest screen, used everywhere.
static UNIT: AtomicU32 = AtomicU32::new(0);
pub fn unit() -> f32 {
    f32::from_bits(UNIT.load(Ordering::Relaxed)).max(1.0)
}
fn all_screens() -> Vec<Retained<NSScreen>> {
    let v = NSScreen::screens(main_thread()).to_vec();
    let mut k = v.iter().map(|s| s.backingScaleFactor() as f32).fold(1.0, f32::max);
    // checks can pretend the screen is sharper than it is
    if std::env::var_os("LEVI_DATA").is_some() {
        k = std::env::var("LEVI_UNIT").ok().and_then(|s| s.parse().ok()).unwrap_or(k);
    }
    UNIT.store(k.to_bits(), Ordering::Relaxed);
    v
}
/// How tall the main screen is, in points: what everything is measured up from.
fn tall() -> f64 {
    all_screens().first().map_or(0.0, |s| s.frame().size.height)
}
fn turn(r: CGRect, tall: f64) -> RECT {
    top_left(CGRect { origin: CGPoint { x: r.origin.x, y: tall - r.origin.y - r.size.height }, size: r.size })
}
fn top_left(r: CGRect) -> RECT {
    let k = unit() as f64;
    RECT { left: (r.origin.x * k).round() as i32, top: (r.origin.y * k).round() as i32, right: ((r.origin.x + r.size.width) * k).round() as i32, bottom: ((r.origin.y + r.size.height) * k).round() as i32 }
}

// ---- the pieces macOS talks to ------------------------------------------------------------------

/// What the pointer looks like while it's on something of his.
#[derive(Clone, Copy, PartialEq)]
pub enum Hand {
    Point = 0,
    Open = 1,
    Arrow = 2,
}
static LOOK: AtomicU32 = AtomicU32::new(0);
static KEY: AtomicU32 = AtomicU32::new(0);
/// Did we get Control+Option+L, or has something else got it?
pub fn hotkey() -> bool {
    KEY.load(Ordering::Relaxed) == 1
}
pub fn hand(h: Hand) {
    LOOK.store(h as u32, Ordering::Relaxed);
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "LeviHand"]
    struct HandView;
    impl HandView {
        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, e: &NSEvent) {
            if e.modifierFlags().contains(NSEventModifierFlags::Control) {
                return push(Ev::Right);
            }
            push(if e.clickCount() == 2 { Ev::Double } else { Ev::Press });
        }
        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, _e: &NSEvent) {
            push(Ev::Release);
        }
        #[unsafe(method(rightMouseDown:))]
        fn right_down(&self, _e: &NSEvent) {}
        #[unsafe(method(rightMouseUp:))]
        fn right_up(&self, _e: &NSEvent) {
            push(Ev::Right);
        }
        #[unsafe(method(acceptsFirstMouse:))]
        fn first(&self, _e: Option<&NSEvent>) -> bool {
            true
        }
        #[unsafe(method(resetCursorRects))]
        fn cursor(&self) {
            let c = match LOOK.load(Ordering::Relaxed) {
                1 => NSCursor::openHandCursor(),
                2 => NSCursor::arrowCursor(),
                _ => NSCursor::pointingHandCursor(),
            };
            self.addCursorRect_cursor(self.bounds(), &c);
        }
    }
);

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "LeviHelper"]
    #[ivars = Cell<bool>]
    struct Helper;
    unsafe impl NSObjectProtocol for Helper {}
    unsafe impl NSApplicationDelegate for Helper {
        /// Opened again while he's already here.
        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn reopen(&self, _a: &NSApplication, _v: bool) -> bool {
            push(Ev::House);
            false
        }
        #[unsafe(method(applicationDidChangeScreenParameters:))]
        fn screens(&self, _n: &NSNotification) {
            push(Ev::Displays);
        }
    }
    impl Helper {
        #[unsafe(method(paw:))]
        fn paw(&self, _s: Option<&AnyObject>) {
            push(Ev::Menu);
        }
        #[unsafe(method(picked:))]
        fn picked(&self, i: &NSMenuItem) {
            self.ivars().set(true);
            push(Ev::Picked(i.tag() as usize));
        }
    }
);

/// What the desktop pictures hang from on one screen; x and y are its corner in points.
pub struct Root {
    pub layer: Retained<CALayer>,
    pub x: f64,
    pub y: f64,
    pub h: f64,
}

pub struct Windows {
    overlays: Vec<(Retained<NSPanel>, Retained<CALayer>)>,
    hand: Retained<NSPanel>,
    hand_up: bool,
    look: u32,
    pub origin: (i32, i32),
    helper: Retained<Helper>,
    paw: Option<Retained<NSStatusItem>>,
    asked: Option<Vec<(usize, String)>>,
    _awake: Retained<ProtocolObject<dyn NSObjectProtocol>>,
}

/// Half the size of the click-catching window, in points.
const HALF: f64 = 16.0;

fn panel(r: CGRect) -> Retained<NSPanel> {
    let mt = main_thread();
    let p = NSPanel::initWithContentRect_styleMask_backing_defer(NSPanel::alloc(mt), r, NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel, NSBackingStoreType::Buffered, false);
    unsafe { p.setReleasedWhenClosed(false) };
    p.setOpaque(false);
    p.setBackgroundColor(Some(&NSColor::clearColor()));
    p.setHasShadow(false);
    p.setHidesOnDeactivate(false);
    // over ordinary windows, under the Dock and the menu bar, and on every desktop
    p.setLevel(NSFloatingWindowLevel);
    p.setCollectionBehavior(NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::Stationary | NSWindowCollectionBehavior::IgnoresCycle);
    p
}

impl Windows {
    pub fn new() -> gpu::Result<Windows> {
        let mt = main_thread();
        let app = app();
        app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
        let helper: Retained<Helper> = unsafe { msg_send![super(Helper::alloc(mt).set_ivars(Cell::new(false))), init] };
        app.setDelegate(Some(ProtocolObject::from_ref(&*helper)));
        app.finishLaunching();
        // he keeps his own time; don't let macOS doze off on him
        let awake = NSProcessInfo::processInfo().beginActivityWithOptions_reason(NSActivityOptions::UserInitiatedAllowingIdleSystemSleep, &NSString::from_str("Levi is walking about"));
        let hand = panel(CGRect { origin: CGPoint { x: 0.0, y: 0.0 }, size: CGSize { width: HALF * 2.0, height: HALF * 2.0 } });
        let view: Retained<HandView> = unsafe { msg_send![HandView::alloc(mt), init] };
        hand.setContentView(Some(&view));
        // said out loud, this makes even a clear window take clicks
        hand.setIgnoresMouseEvents(false);
        hand.setBackgroundColor(Some(&NSColor::colorWithWhite_alpha(0.0, 0.004)));
        let mut s = Windows { overlays: vec![], hand, hand_up: false, look: 0, origin: (0, 0), helper, paw: None, asked: None, _awake: awake };
        s.fit();
        grab_key();
        listen();
        Ok(s)
    }

    /// Cover every screen.
    pub fn fit(&mut self) {
        for (p, _) in self.overlays.drain(..) {
            p.orderOut(None);
        }
        for s in all_screens() {
            let p = panel(s.frame());
            p.setFrame_display(s.frame(), false);
            p.setIgnoresMouseEvents(true);
            let view = NSView::new(main_thread());
            let layer = CALayer::new();
            view.setLayer(Some(&layer));
            view.setWantsLayer(true);
            p.setContentView(Some(&view));
            p.orderFrontRegardless();
            self.overlays.push((p, layer));
        }
    }
    pub fn roots(&self) -> Vec<Root> {
        let tall = tall();
        self.overlays.iter().map(|(p, l)| {
            let f = p.frame();
            Root { layer: l.clone(), x: f.origin.x, y: tall - f.origin.y - f.size.height, h: f.size.height }
        }).collect()
    }

    /// Put the click-catcher under the cursor, or take it away.
    pub fn catch(&mut self, at: Option<(i32, i32)>) {
        match at {
            Some((x, y)) => {
                let k = unit() as f64;
                let look = LOOK.load(Ordering::Relaxed);
                if look != self.look {
                    self.look = look;
                    if let Some(v) = self.hand.contentView() {
                        self.hand.invalidateCursorRectsForView(&v);
                    }
                }
                self.hand.setFrameOrigin(CGPoint { x: x as f64 / k - HALF, y: tall() - y as f64 / k - HALF });
                if !self.hand_up {
                    self.hand.orderFrontRegardless();
                }
                self.hand_up = true;
            }
            None if self.hand_up => {
                self.hand.orderOut(None);
                self.hand_up = false;
            }
            _ => {}
        }
    }

    pub fn raise(&self) {
        for (p, _) in &self.overlays {
            p.orderFrontRegardless();
        }
    }

    /// Macs keep windows in floors, and nothing ordinary gets above his.
    pub fn covered_by(&self, _: &RECT) -> Option<isize> {
        None
    }

    // ---- the menu bar ----------------------------------------------------------------------------
    pub fn tray(&mut self, _add: bool, tip: &str) {
        if self.paw.is_some() {
            return;
        }
        let mt = main_thread();
        let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSSquareStatusItemLength);
        if let Some(b) = item.button(mt) {
            let paw = NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str("pawprint.fill"), Some(&NSString::from_str(tip)));
            match &paw {
                Some(i) => b.setImage(Some(i)),
                None => b.setTitle(&NSString::from_str("Levi")),
            }
            b.setToolTip(Some(&NSString::from_str(tip)));
            unsafe {
                b.setTarget(Some(&self.helper));
                b.setAction(Some(sel!(paw:)));
                b.sendActionOn(NSEventMask::LeftMouseUp | NSEventMask::RightMouseUp);
            }
        }
        self.paw = Some(item);
    }

    /// Ask for a menu; the loop opens it when nobody's in the middle of anything.
    /// `items`: (id, label); id 0 is a line, a label starting with '>' opens a submenu, '<' closes it.
    pub fn menu(&mut self, items: Vec<(usize, String)>) {
        self.asked = Some(items);
    }
    pub fn asked(&mut self) -> Option<Menu> {
        self.asked.take().map(|items| Menu { items, helper: self.helper.clone() })
    }
}

pub struct Menu {
    items: Vec<(usize, String)>,
    helper: Retained<Helper>,
}
impl Menu {
    /// Show it, calling `beat` all the while so he keeps moving.
    pub fn open(self, beat: &mut dyn FnMut()) {
        let mt = main_thread();
        let new = || {
            let m = NSMenu::new(mt);
            m.setAutoenablesItems(false);
            m
        };
        let root = new();
        let mut stack = vec![root.clone()];
        for (id, label) in &self.items {
            let top = stack.last().unwrap().clone();
            let item = |title: &str| {
                let i = NSMenuItem::new(mt);
                i.setTitle(&NSString::from_str(title));
                top.addItem(&i);
                i
            };
            if let Some(l) = label.strip_prefix('>') {
                let sub = new();
                item(l).setSubmenu(Some(&sub));
                stack.push(sub);
            } else if label == "<" {
                stack.pop();
            } else if *id == 0 {
                top.addItem(&NSMenuItem::separatorItem(mt));
            } else {
                let (name, keys) = label.split_once('\t').unwrap_or((label, ""));
                let i = item(name);
                if !keys.is_empty() {
                    i.setKeyEquivalent(&NSString::from_str("l"));
                    i.setKeyEquivalentModifierMask(NSEventModifierFlags::Control | NSEventModifierFlags::Option);
                }
                i.setTag(*id as isize);
                unsafe {
                    i.setTarget(Some(&self.helper));
                    i.setAction(Some(sel!(picked:)));
                }
            }
        }
        self.helper.ivars().set(false);
        // the menu keeps the thread to itself until it closes, all but for timers like this one
        let beat: *mut (dyn FnMut() + '_) = beat;
        let beat: *mut (dyn FnMut() + 'static) = unsafe { std::mem::transmute(beat) };
        let tick = RcBlock::new(move |_: NonNull<NSTimer>| pool(|| unsafe { (*beat)() }));
        let timer = unsafe { NSTimer::timerWithTimeInterval_repeats_block(1.0 / 60.0, true, &tick) };
        unsafe { NSRunLoop::currentRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes) };
        root.popUpMenuPositioningItem_atLocation_inView(None, NSEvent::mouseLocation(), None);
        timer.invalidate();
        if !self.helper.ivars().get() {
            push(Ev::Picked(0));
        }
    }
}

impl Drop for Windows {
    fn drop(&mut self) {
        if let Some(p) = self.paw.take() {
            NSStatusBar::systemStatusBar().removeStatusItem(&p);
        }
        let _ = std::fs::remove_file(door());
    }
}

// ---- straight from the system -------------------------------------------------------------------

type Ref = *const c_void;
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> Ref;
    fn CGSessionCopyCurrentDictionary() -> Ref;
    fn CGEventCreate(source: Ref) -> Ref;
    fn CGEventGetLocation(e: Ref) -> CGPoint;
    fn CGEventSourceButtonState(state: i32, button: u32) -> bool;
    fn CGEventSourceSecondsSinceLastEventType(state: i32, kind: u32) -> f64;
    fn CGWarpMouseCursorPosition(p: CGPoint) -> i32;
    fn CGAssociateMouseAndMouseCursorPosition(on: u32) -> i32;
    static kCGColorSpaceSRGB: Ref;
    fn CGColorSpaceCreateWithName(name: Ref) -> Ref;
    fn CGColorSpaceCopyPropertyList(space: Ref) -> Ref;
}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRelease(r: Ref);
}
#[link(name = "IOSurface", kind = "framework")]
extern "C" {
    fn IOSurfaceSetValue(s: Ref, key: Ref, value: Ref);
}
#[repr(C)]
struct HotKeyId {
    sign: u32,
    id: u32,
}
#[repr(C)]
struct EventKind {
    class: u32,
    kind: u32,
}
#[link(name = "Carbon", kind = "framework")]
extern "C" {
    fn GetApplicationEventTarget() -> Ref;
    fn InstallEventHandler(target: Ref, f: extern "C" fn(Ref, Ref, Ref) -> i32, n: usize, kinds: *const EventKind, data: Ref, out: *mut Ref) -> i32;
    fn RegisterEventHotKey(key: u32, mods: u32, id: HotKeyId, target: Ref, options: u32, out: *mut Ref) -> i32;
}

/// Say what the colours in this picture mean, or wide-colour screens make them garish.
pub fn srgb(s: &AnyObject) {
    unsafe {
        let c = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
        let p = CGColorSpaceCopyPropertyList(c);
        if !p.is_null() {
            let key = NSString::from_str("IOSurfaceColorSpace");
            IOSurfaceSetValue(s as *const _ as Ref, Retained::as_ptr(&key) as Ref, p);
            CFRelease(p);
        }
        CFRelease(c);
    }
}

/// Control Option L sends him to his spot from anywhere.
fn grab_key() {
    extern "C" fn pressed(_: Ref, _: Ref, _: Ref) -> i32 {
        push(Ev::Hotkey);
        0
    }
    let key = u32::from_be_bytes(*b"keyb");
    unsafe {
        let mut out = std::ptr::null();
        let t = GetApplicationEventTarget();
        InstallEventHandler(t, pressed, 1, &EventKind { class: key, kind: 5 }, std::ptr::null(), &mut out);
        let bad = RegisterEventHotKey(37, 0x1000 | 0x0800, HotKeyId { sign: u32::from_be_bytes(*b"Levi"), id: 1 }, t, 0, &mut out);
        KEY.store((bad == 0) as u32, Ordering::Relaxed);
    }
}

// ---- looking around ------------------------------------------------------------------------------

struct Seen {
    id: isize,
    r: RECT,
    layer: i64,
    pid: i64,
    onscreen: bool,
}
/// The windows macOS will tell us about, front to back. Only where they are, never what's in them.
fn look(option: u32, id: u32) -> Vec<Seen> {
    pool(|| unsafe {
        let raw = CGWindowListCopyWindowInfo(option, id) as *mut NSArray<NSDictionary<NSString, AnyObject>>;
        let Some(all) = Retained::from_raw(raw) else { return vec![] };
        all.iter().filter_map(|d| {
            let num = |k: &str| d.objectForKey(&NSString::from_str(k)).and_then(|v| v.downcast::<NSNumber>().ok()).map(|n| n.as_f64());
            if num("kCGWindowAlpha") == Some(0.0) {
                return None;
            }
            let b = d.objectForKey(&NSString::from_str("kCGWindowBounds"))?;
            let b: Retained<NSDictionary<NSString, AnyObject>> = Retained::cast_unchecked(b);
            let side = |k: &str| b.objectForKey(&NSString::from_str(k)).and_then(|v| v.downcast::<NSNumber>().ok()).map_or(0.0, |n| n.as_f64());
            let r = CGRect { origin: CGPoint { x: side("X"), y: side("Y") }, size: CGSize { width: side("Width"), height: side("Height") } };
            Some(Seen { id: num("kCGWindowNumber")? as isize, r: top_left(r), layer: num("kCGWindowLayer").unwrap_or(0.0) as i64, pid: num("kCGWindowOwnerPID").unwrap_or(0.0) as i64, onscreen: num("kCGWindowIsOnscreen").is_some_and(|v| v != 0.0) })
        }).collect()
    })
}
const ON_SCREEN: u32 = 1 | 16; // and leave out the desktop itself
const JUST_THIS: u32 = 8;

/// A window's frame, or nothing if it's minimised, hidden or gone.
pub fn frame(h: isize) -> Option<RECT> {
    look(JUST_THIS, h as u32).into_iter().find(|s| s.id == h && s.onscreen).map(|s| s.r)
}

/// Ordinary windows, front to back.
pub fn windows() -> Vec<(isize, RECT)> {
    let me = std::process::id() as i64;
    let k = unit();
    look(ON_SCREEN, 0)
        .into_iter()
        .filter(|s| s.layer == 0 && s.pid != me && (s.r.right - s.r.left) as f32 > 160.0 * k && (s.r.bottom - s.r.top) as f32 > 80.0 * k)
        .map(|s| (s.id, s.r))
        .take(40)
        .collect()
}

/// (screen, the part the menu bar and Dock leave free) for each screen, the main one first.
pub fn screens() -> Vec<(RECT, RECT)> {
    let tall = tall();
    all_screens().iter().map(|s| {
        let (mut all, free) = (turn(s.frame(), tall), turn(s.visibleFrame(), tall));
        // the menu bar is in front of him, so as far as he's concerned the screen starts below it
        all.top = free.top;
        (all, free)
    }).collect()
}
pub fn scale_at(_: i32, _: i32) -> f32 {
    unit()
}

/// The screen something is running full screen on (a game, a film, a presentation).
pub fn fullscreen() -> Option<RECT> {
    let tall = tall();
    let all = look(ON_SCREEN, 0);
    let me = std::process::id() as i64;
    // room at the top for the camera on newer MacBooks; a big ordinary window has the menu bar above it
    let spare = (40.0 * unit()) as i32;
    all_screens().iter().map(|s| turn(s.frame(), tall)).find(|m| {
        let bar = all.iter().any(|s| s.layer == 24 && s.r.left == m.left && s.r.top == m.top && s.r.right == m.right);
        // a full-screen app is several windows, its toolbar in front; games float theirs over everything
        all.iter().filter(|s| (s.layer == 0 || s.layer >= 1000) && s.pid != me).map(|s| s.r).any(|w| {
            w.left <= m.left && w.right >= m.right && w.bottom >= m.bottom && (w.top <= m.top || (w.top <= m.top + spare && !bar))
        })
    })
}

/// Locked: nobody can see him anyway.
pub fn locked() -> bool {
    pool(|| unsafe {
        let d = CGSessionCopyCurrentDictionary() as *mut NSDictionary<NSString, AnyObject>;
        Retained::from_raw(d).is_some_and(|d| d.objectForKey(&NSString::from_str("CGSSessionScreenIsLocked")).and_then(|v| v.downcast::<NSNumber>().ok()).is_some_and(|n| n.as_bool()))
    })
}

pub fn cursor() -> (i32, i32) {
    if let Some(p) = pretend::at() {
        return p;
    }
    let k = unit() as f64;
    unsafe {
        let e = CGEventCreate(std::ptr::null());
        if e.is_null() {
            return (0, 0);
        }
        let p = CGEventGetLocation(e);
        CFRelease(e);
        ((p.x * k) as i32, (p.y * k) as i32)
    }
}
/// Is the main mouse button held?
pub fn button_down() -> bool {
    pretend::down().unwrap_or_else(|| unsafe { CGEventSourceButtonState(0, 0) })
}
pub fn set_cursor(x: i32, y: i32) {
    if pretend::warp(x, y) {
        return;
    }
    let k = unit() as f64;
    unsafe {
        CGWarpMouseCursorPosition(CGPoint { x: x as f64 / k, y: y as f64 / k });
        // or the mouse goes dead for a quarter of a second
        CGAssociateMouseAndMouseCursorPosition(1);
    }
}
/// Seconds since the mouse or keyboard was last touched.
pub fn away() -> f32 {
    unsafe { CGEventSourceSecondsSinceLastEventType(0, u32::MAX) as f32 }
}
/// (minutes past midnight, month, day, "2026-12-24")
pub fn clock() -> (f32, u32, u32, String) {
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut l: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut l);
        (l.tm_hour as f32 * 60.0 + l.tm_min as f32, l.tm_mon as u32 + 1, l.tm_mday as u32, format!("{:04}-{:02}-{:02}", l.tm_year + 1900, l.tm_mon + 1, l.tm_mday))
    }
}
/// Something he has to tell you before he can even start.
pub fn alert(title: &str, text: &str) {
    eprintln!("{title}: {text}");
    let a = NSAlert::new(main_thread());
    a.setMessageText(&NSString::from_str(title));
    a.setInformativeText(&NSString::from_str(text));
    a.runModal();
}

// ---- talking to the running copy ------------------------------------------------------------------

/// A private door for commands. Kept short: these paths can't be long.
fn door() -> std::path::PathBuf {
    let h = save::dir().to_string_lossy().bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    std::env::temp_dir().join(format!("levi-{h:016x}"))
}
pub struct Only(#[allow(dead_code)] std::fs::File);
pub fn only_one() -> Option<Only> {
    use std::os::fd::AsRawFd;
    let f = std::fs::File::create(door().with_extension("lock")).ok()?;
    (unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0).then_some(Only(f))
}
fn listen() {
    let _ = std::fs::remove_file(door());
    let Ok(l) = UnixListener::bind(door()) else { return };
    let _ = std::thread::Builder::new().name("door".into()).stack_size(256 * 1024).spawn(move || {
        for s in l.incoming().flatten() {
            let _ = s.set_read_timeout(Some(Duration::from_millis(500)));
            let mut b = vec![];
            if (&s).take(65536).read_to_end(&mut b).is_ok() {
                if b == b"?" {
                    let _ = (&s).write_all(&crate::app::LINK.load(Ordering::Relaxed).to_le_bytes());
                } else if let Ok(c) = serde_json::from_slice(&b) {
                    push(Ev::Cmd(c));
                    let _ = (&s).write_all(b"1");
                }
            }
        }
    });
}
pub fn running() -> bool {
    UnixStream::connect(door()).is_ok()
}
pub fn send(c: &Cmd) -> bool {
    let go = || -> std::io::Result<bool> {
        let mut s = UnixStream::connect(door())?;
        s.set_read_timeout(Some(Duration::from_millis(800)))?;
        s.write_all(&serde_json::to_vec(c).unwrap_or_default())?;
        s.shutdown(std::net::Shutdown::Write)?;
        let mut b = [0u8; 1];
        Ok(s.read(&mut b)? == 1)
    };
    go().unwrap_or(false)
}

/// What Levi's up to with your hand, for the House: see app::LINK.
pub fn peek() -> u32 {
    let go = || -> std::io::Result<u32> {
        let mut s = UnixStream::connect(door())?;
        s.set_read_timeout(Some(Duration::from_millis(60)))?;
        s.write_all(b"?")?;
        s.shutdown(std::net::Shutdown::Write)?;
        let mut b = [0u8; 4];
        s.read_exact(&mut b)?;
        Ok(u32::from_le_bytes(b))
    };
    go().unwrap_or(0)
}
/// Whose ordinary window is in front at this spot?
pub fn front_at(x: i32, y: i32) -> Option<u32> {
    let me = std::process::id() as i64;
    look(ON_SCREEN, 0).into_iter().find(|s| s.layer == 0 && s.pid != me && x >= s.r.left && x < s.r.right && y >= s.r.top && y < s.r.bottom).map(|s| s.pid as u32)
}
/// Desktop pixels to one of the House's points.
pub fn house_scale(_: f32) -> f32 {
    all_screens();
    unit()
}

pub fn open_house() {
    open_house_at("")
}
/// The House, at this page.
pub fn open_house_at(page: &str) {
    if !page.is_empty() {
        // one that's open already looks for this
        let _ = std::fs::write(crate::save::dir().join("page"), page);
    }
    static HOUSE: Mutex<Option<std::process::Child>> = Mutex::new(None);
    let mut h = HOUSE.lock().unwrap();
    if let Some(c) = h.as_mut() {
        if matches!(c.try_wait(), Ok(None)) {
            if let Some(a) = NSRunningApplication::runningApplicationWithProcessIdentifier(c.id() as i32) {
                a.activateWithOptions(NSApplicationActivationOptions::ActivateAllWindows);
            }
            return;
        }
    }
    *h = std::env::current_exe().ok().and_then(|e| std::process::Command::new(e).arg("--house").spawn().ok());
}
pub fn open(path: &std::path::Path) {
    let _ = std::process::Command::new("/usr/bin/open").arg(path).spawn();
}

/// The House is an ordinary app while it's open: in the Dock, with a menu, in front.
pub fn at_home() {
    let app = app();
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    #[allow(deprecated)]
    app.activateIgnoringOtherApps(true);
}

/// To the Trash.
pub fn bin(p: &std::path::Path) -> bool {
    let u = NSURL::fileURLWithPath(&NSString::from_str(&p.to_string_lossy()));
    NSFileManager::defaultManager().trashItemAtURL_resultingItemURL_error(&u, None).is_ok()
}
/// It closes itself when it asks, and Macs let go of a running app's files anyway.
pub fn shut_house() {}
/// Only Windows keeps a list.
pub fn listed(_: bool) {}
/// Spotlight finds him by itself.
pub fn start_menu(_: bool) {}

/// Start with the Mac: a small note in the user's own LaunchAgents folder.
pub fn autostart(on: bool) {
    let Some(home) = std::env::var_os("HOME") else { return };
    let dir = std::path::Path::new(&home).join("Library/LaunchAgents");
    let f = dir.join("com.leviscreen.levi.plist");
    if !on {
        let _ = std::fs::remove_file(f);
        return;
    }
    let Ok(exe) = std::env::current_exe() else { return };
    // run straight from the download, macOS keeps him somewhere that's gone tomorrow
    if exe.to_string_lossy().contains("/AppTranslocation/") || exe.starts_with("/Volumes") {
        return;
    }
    let exe = exe.to_string_lossy().replace('&', "&amp;").replace('<', "&lt;");
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(f, format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict>\n<key>Label</key><string>com.leviscreen.levi</string>\n<key>ProgramArguments</key><array><string>{exe}</string></array>\n<key>RunAtLoad</key><true/>\n<key>ProcessType</key><string>Interactive</string>\n</dict></plist>\n"));
}

/// Sleeps until it's time, or until something happens.
pub struct Timer;
impl Timer {
    pub fn new() -> Timer {
        Timer
    }
    pub fn wait(&self, d: Duration) {
        if d.is_zero() {
            return;
        }
        let until = NSDate::dateWithTimeIntervalSinceNow(d.as_secs_f64());
        app().nextEventMatchingMask_untilDate_inMode_dequeue(NSEventMask::Any, Some(&until), unsafe { NSDefaultRunLoopMode }, false);
    }
}

/// Looking at the screen would have to be allowed in System Settings, which isn't worth asking for:
/// his pictures get a plain background here.
pub fn grab(_: RECT) -> Option<Vec<u8>> {
    None
}
