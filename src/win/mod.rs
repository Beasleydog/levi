//! The Windows side: the see-through overlay, the little window that catches clicks on him,
//! the tray icon, menus, and looking at where other windows are.

pub mod gpu;
pub mod pics;
pub mod speaker;

use crate::app::Ev;
use crate::pretend;
use crate::save::Cmd;
use std::cell::RefCell;
use windows::core::{w, HSTRING, PCWSTR};
pub use windows::Win32::Foundation::RECT;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::*;
use std::sync::atomic::{AtomicU32, Ordering};
use windows::Win32::System::StationsAndDesktops::*;
use windows::Win32::System::SystemInformation::{GetLocalTime, GetTickCount};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const CONTROLLER: PCWSTR = w!("LeviScreen.Controller");
const OVERLAY: PCWSTR = w!("LeviScreen.Overlay");
const HAND: PCWSTR = w!("LeviScreen.Hand");
const WM_TRAY: u32 = WM_APP + 1;
const WM_PEEK: u32 = WM_APP + 9;
const WM_PICKED: u32 = WM_APP + 2;
const COPY_CMD: usize = 0x1E71;

thread_local! {
    static QUEUE: RefCell<Vec<Ev>> = const { RefCell::new(Vec::new()) };
    static TASKBAR: u32 = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
}
pub fn push(e: Ev) {
    QUEUE.with(|q| q.borrow_mut().push(e));
}
pub fn events() -> Vec<Ev> {
    unsafe {
        let mut m = MSG::default();
        while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
            if m.message == WM_QUIT {
                push(Ev::Quit);
            }
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
    QUEUE.with(|q| std::mem::take(&mut *q.borrow_mut()))
}

unsafe extern "system" fn control_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_TRAY => match lp.0 as u32 & 0xFFFF {
            WM_LBUTTONUP => push(Ev::House),
            WM_RBUTTONUP | WM_CONTEXTMENU => push(Ev::Menu),
            _ => {}
        },
        WM_PICKED => push(Ev::Picked(wp.0)),
        WM_HOTKEY => push(Ev::Hotkey),
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_DPICHANGED => push(Ev::Displays),
        WM_COPYDATA => {
            let c = &*(lp.0 as *const COPYDATASTRUCT);
            if c.dwData == COPY_CMD && c.cbData < 65536 && !c.lpData.is_null() {
                if let Ok(cmd) = serde_json::from_slice(std::slice::from_raw_parts(c.lpData as *const u8, c.cbData as usize)) {
                    push(Ev::Cmd(cmd));
                    return LRESULT(1);
                }
            }
            return LRESULT(0);
        }
        WM_PEEK => return LRESULT(crate::app::LINK.load(std::sync::atomic::Ordering::Relaxed) as isize),
        WM_CLOSE => push(Ev::Quit),
        WM_QUERYENDSESSION => return LRESULT(1),
        WM_ENDSESSION if wp.0 != 0 => push(Ev::Quit),
        _ if m == TASKBAR.with(|t| *t) => push(Ev::Taskbar),
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    LRESULT(0)
}

/// What the pointer looks like while it's on something of his.
#[derive(Clone, Copy, PartialEq)]
pub enum Hand {
    Point = 0,
    Open = 1,
    Arrow = 2,
}
static LOOK: AtomicU32 = AtomicU32::new(0);
static KEY: AtomicU32 = AtomicU32::new(0);
/// Did we get Ctrl+Alt+L, or has something else got it?
pub fn hotkey() -> bool {
    KEY.load(Ordering::Relaxed) == 1
}
pub fn hand(h: Hand) {
    LOOK.store(h as u32, Ordering::Relaxed);
}
/// An open hand, which Windows hasn't got one of.
fn open_hand() -> HCURSOR {
    unsafe {
        let n = GetSystemMetrics(SM_CXCURSOR).clamp(32, 128);
        let k = n as f32 / 32.0;
        // fingers, thumb and palm, as thick lines
        let bones: [((f32, f32), (f32, f32), f32); 7] = [((10.6, 8.0), (11.8, 16.0), 1.9), ((14.8, 5.6), (15.0, 16.0), 1.9), ((19.0, 6.6), (18.2, 16.0), 1.9), ((22.8, 9.8), (21.0, 17.0), 1.8), ((6.6, 15.8), (11.6, 21.0), 1.9), ((14.0, 19.6), (18.6, 19.0), 5.0), ((15.0, 22.6), (18.4, 22.4), 4.6)];
        let mut px = vec![0u8; (n * n * 4) as usize];
        for y in 0..n {
            for x in 0..n {
                let p = ((x as f32 + 0.5) / k, (y as f32 + 0.5) / k);
                let d = bones.iter().map(|(a, b, r)| {
                    let (e, q) = ((b.0 - a.0, b.1 - a.1), (p.0 - a.0, p.1 - a.1));
                    let t = ((q.0 * e.0 + q.1 * e.1) / (e.0 * e.0 + e.1 * e.1)).clamp(0.0, 1.0);
                    ((q.0 - e.0 * t).powi(2) + (q.1 - e.1 * t).powi(2)).sqrt() - r
                }).fold(f32::MAX, f32::min) * k;
                let (skin, edge) = ((0.5 - d).clamp(0.0, 1.0), (0.5 - (d - 1.3 * k)).clamp(0.0, 1.0));
                let i = ((y * n + x) * 4) as usize;
                let c = if edge > 0.0 { (255.0 * skin / edge) as u8 } else { 0 };
                px[i..i + 4].copy_from_slice(&[c, c, c, (edge * 255.0) as u8]);
            }
        }
        let bmi = BITMAPV5HEADER { bV5Size: std::mem::size_of::<BITMAPV5HEADER>() as u32, bV5Width: n, bV5Height: -n, bV5Planes: 1, bV5BitCount: 32, bV5Compression: BI_BITFIELDS, bV5RedMask: 0xFF0000, bV5GreenMask: 0xFF00, bV5BlueMask: 0xFF, bV5AlphaMask: 0xFF000000, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        let point = LoadCursorW(None, IDC_HAND).unwrap_or_default();
        let Ok(col) = CreateDIBSection(None, &bmi as *const _ as *const BITMAPINFO, DIB_RGB_COLORS, &mut bits, None, 0) else { return point };
        std::ptr::copy_nonoverlapping(px.as_ptr(), bits as *mut u8, px.len());
        let mask = CreateBitmap(n, n, 1, 1, None);
        let c = CreateIconIndirect(&ICONINFO { fIcon: false.into(), xHotspot: (16.0 * k) as u32, yHotspot: (14.0 * k) as u32, hbmMask: mask, hbmColor: col });
        let _ = DeleteObject(col);
        let _ = DeleteObject(mask);
        c.map(|c| HCURSOR(c.0)).unwrap_or(point)
    }
}
thread_local! {
    static HANDS: [HCURSOR; 3] = unsafe { [LoadCursorW(None, IDC_HAND).unwrap_or_default(), open_hand(), LoadCursorW(None, IDC_ARROW).unwrap_or_default()] };
}

unsafe extern "system" fn hand_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            SetCapture(h);
            push(if m == WM_LBUTTONDOWN { Ev::Press } else { Ev::Double });
        }
        WM_LBUTTONUP => {
            let _ = ReleaseCapture();
            push(Ev::Release);
        }
        // something took the mouse away: treat it as letting go
        WM_CAPTURECHANGED if lp.0 != h.0 as isize => push(Ev::Release),
        WM_RBUTTONUP => push(Ev::Right),
        WM_SETCURSOR => {
            SetCursor(HANDS.with(|h| h[LOOK.load(Ordering::Relaxed) as usize % 3]));
            return LRESULT(1);
        }
        WM_MOUSEWHEEL => push(Ev::Wheel((wp.0 >> 16) as i16 as i32)),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    LRESULT(0)
}
unsafe extern "system" fn plain_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if m == WM_CLOSE {
        push(Ev::Quit);
        return LRESULT(0);
    }
    DefWindowProcW(h, m, wp, lp)
}

pub struct Windows {
    pub control: HWND,
    pub overlay: HWND,
    pub hand: HWND,
    hand_up: bool,
    pub origin: (i32, i32),
    icon: HICON,
}

/// Half the size of the click-catching window.
const HALF: i32 = 22;

impl Windows {
    pub fn new() -> windows::core::Result<Windows> {
        unsafe {
            let inst: HINSTANCE = GetModuleHandleW(None)?.into();
            let hand_cursor = LoadCursorW(None, IDC_HAND)?;
            for (name, p, style, cur, brush) in [
                (CONTROLLER, control_proc as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT, WNDCLASS_STYLES(0), HCURSOR::default(), HBRUSH::default()),
                (OVERLAY, plain_proc, WNDCLASS_STYLES(0), HCURSOR::default(), HBRUSH::default()),
                (HAND, hand_proc, CS_DBLCLKS, hand_cursor, HBRUSH(GetStockObject(BLACK_BRUSH).0)),
            ] {
                RegisterClassExW(&WNDCLASSEXW { cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32, style, lpfnWndProc: Some(p), hInstance: inst, hCursor: cur, hbrBackground: brush, lpszClassName: name, ..Default::default() });
            }
            let control = CreateWindowExW(WS_EX_TOOLWINDOW, CONTROLLER, name(), WS_POPUP, 0, 0, 0, 0, None, None, inst, None)?;
            let base = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            let overlay = CreateWindowExW(base | WS_EX_TRANSPARENT | WS_EX_NOREDIRECTIONBITMAP, OVERLAY, w!("Levi on the desktop"), WS_POPUP, 0, 0, 1, 1, None, None, inst, None)?;
            SetLayeredWindowAttributes(overlay, COLORREF(0), 255, LWA_ALPHA)?;
            // as good as invisible, but Windows still gives it the clicks
            let hand = CreateWindowExW(base, HAND, w!("Levi hand"), WS_POPUP, 0, 0, HALF * 2, HALF * 2, None, None, inst, None)?;
            SetLayeredWindowAttributes(hand, COLORREF(0), 1, LWA_ALPHA)?;
            let icon = LoadImageW(inst, PCWSTR(1 as _), IMAGE_ICON, GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), LR_DEFAULTCOLOR).map(|h| HICON(h.0)).unwrap_or_default();
            let mut s = Windows { control, overlay, hand, hand_up: false, origin: (0, 0), icon };
            s.fit();
            let _ = ShowWindow(overlay, SW_SHOWNOACTIVATE);
            KEY.store(RegisterHotKey(control, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'L' as u32).is_ok() as u32, Ordering::Relaxed);
            Ok(s)
        }
    }

    /// Cover every monitor.
    pub fn fit(&mut self) {
        unsafe {
            let (x, y, w, h) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN), GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN));
            self.origin = (x, y);
            let _ = SetWindowPos(self.overlay, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE);
        }
    }

    /// Put the click-catcher under the cursor, or take it away.
    pub fn catch(&mut self, at: Option<(i32, i32)>) {
        unsafe {
            match at {
                Some((x, y)) => {
                    let _ = SetWindowPos(self.hand, HWND_TOPMOST, x - HALF, y - HALF, HALF * 2, HALF * 2, SWP_NOACTIVATE | SWP_SHOWWINDOW);
                    self.hand_up = true;
                }
                None if self.hand_up => {
                    let _ = ShowWindow(self.hand, SW_HIDE);
                    self.hand_up = false;
                }
                _ => {}
            }
        }
    }

    pub fn raise(&self) {
        unsafe {
            let _ = SetWindowPos(self.overlay, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE);
        }
    }

    /// The window covering this rectangle from above, unless it belongs there.
    pub fn covered_by(&self, r: &RECT) -> Option<isize> {
        unsafe {
            let mut h = self.overlay;
            for _ in 0..60 {
                h = GetWindow(h, GW_HWNDPREV).ok().filter(|h| !h.is_invalid())?;
                if h == self.hand || !IsWindowVisible(h).as_bool() || cloaked(h) {
                    continue;
                }
                let c = class(h);
                // the lights, menus, tips, the taskbar and the on-screen keyboard all belong on top
                if c.starts_with("HolidayLights") || c.starts_with("Shell_") || c == "#32768" || c.contains("tooltip") || c.starts_with("Windows.UI") || c.starts_with("Xaml") {
                    continue;
                }
                let mut q = RECT::default();
                let _ = GetWindowRect(h, &mut q);
                if q.left < r.right && q.right > r.left && q.top < r.bottom && q.bottom > r.top {
                    return Some(h.0 as isize);
                }
            }
            None
        }
    }

    // ---- tray ------------------------------------------------------------------------------------
    pub fn tray(&mut self, add: bool, tip: &str) {
        let mut n = NOTIFYICONDATAW { cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32, hWnd: self.control, uID: 1, uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP, uCallbackMessage: WM_TRAY, hIcon: self.icon, ..Default::default() };
        for (i, c) in tip.encode_utf16().take(127).enumerate() {
            n.szTip[i] = c;
        }
        unsafe {
            let _ = Shell_NotifyIconW(if add { NIM_ADD } else { NIM_MODIFY }, &n);
        }
    }
    pub fn untray(&self) {
        unsafe {
            let n = NOTIFYICONDATAW { cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32, hWnd: self.control, uID: 1, ..Default::default() };
            let _ = Shell_NotifyIconW(NIM_DELETE, &n);
        }
    }

    /// Show a menu on a thread of its own, so he keeps moving while it's open.
    /// `items`: (id, label); id 0 is a line, a label starting with '>' opens a submenu, '<' closes it.
    pub fn menu(&mut self, items: Vec<(usize, String)>) {
        let back = self.control.0 as isize;
        std::thread::spawn(move || unsafe {
            let inst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
            let Ok(owner) = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST, w!("STATIC"), w!(""), WS_POPUP, 0, 0, 0, 0, None, None, inst, None) else { return };
            let Ok(root) = CreatePopupMenu() else { return };
            let mut stack = vec![root];
            for (id, label) in &items {
                let top = *stack.last().unwrap();
                if let Some(l) = label.strip_prefix('>') {
                    if let Ok(sub) = CreatePopupMenu() {
                        let _ = AppendMenuW(top, MF_POPUP, sub.0 as usize, &HSTRING::from(l));
                        stack.push(sub);
                    }
                } else if label == "<" {
                    stack.pop();
                } else if *id == 0 {
                    let _ = AppendMenuW(top, MF_SEPARATOR, 0, PCWSTR::null());
                } else {
                    let _ = AppendMenuW(top, MF_STRING, *id, &HSTRING::from(label.as_str()));
                }
            }
            let mut p = POINT::default();
            let _ = GetCursorPos(&mut p);
            let _ = SetForegroundWindow(owner);
            let id = TrackPopupMenu(root, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY, p.x, p.y, 0, owner, None).0 as usize;
            let _ = DestroyMenu(root);
            let _ = DestroyWindow(owner);
            let _ = PostMessageW(HWND(back as _), WM_PICKED, WPARAM(id), LPARAM(0));
        });
    }
}

/// Menus here look after themselves, so there's never one waiting for the loop.
pub struct Menu;
impl Menu {
    pub fn open(self, _: &mut dyn FnMut()) {}
}
impl Windows {
    pub fn asked(&mut self) -> Option<Menu> {
        None
    }
}

impl Drop for Windows {
    fn drop(&mut self) {
        self.untray();
        unsafe {
            let _ = UnregisterHotKey(self.control, 1);
            for h in [self.hand, self.overlay, self.control] {
                let _ = DestroyWindow(h);
            }
        }
    }
}

// ---- looking around ----------------------------------------------------------------------------

fn class(h: HWND) -> String {
    let mut c = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut c) } as usize;
    String::from_utf16_lossy(&c[..n])
}
fn cloaked(h: HWND) -> bool {
    let mut c = 0u32;
    unsafe {
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut c as *mut u32 as *mut _, 4);
    }
    c != 0
}
/// A window's visible frame, or nothing if it's minimised, hidden or gone.
pub fn frame(h: isize) -> Option<RECT> {
    let h = HWND(h as _);
    unsafe {
        if !IsWindow(h).as_bool() || !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() || cloaked(h) {
            return None;
        }
        let mut r = RECT::default();
        if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut RECT as *mut _, std::mem::size_of::<RECT>() as u32).is_err() {
            GetWindowRect(h, &mut r).ok()?;
        }
        Some(r)
    }
}

/// Ordinary windows, front to back.
pub fn windows() -> Vec<(isize, RECT)> {
    unsafe extern "system" fn cb(h: HWND, lp: LPARAM) -> BOOL {
        let v = &mut *(lp.0 as *mut Vec<HWND>);
        v.push(h);
        (v.len() < 400).into()
    }
    let mut all: Vec<HWND> = vec![];
    unsafe {
        let _ = EnumWindows(Some(cb), LPARAM(&mut all as *mut _ as isize));
    }
    let me = std::process::id();
    all.into_iter()
        .filter_map(|h| unsafe {
            let r = frame(h.0 as isize)?;
            let ex = GetWindowLongW(h, GWL_EXSTYLE) as u32;
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            let c = class(h);
            let skip = pid == me || ex & (WS_EX_TRANSPARENT.0 | WS_EX_TOOLWINDOW.0) != 0 || r.right - r.left < 160 || r.bottom - r.top < 80 || c == "Progman" || c == "WorkerW" || c.starts_with("Shell_");
            (!skip).then_some((h.0 as isize, r))
        })
        .take(40)
        .collect()
}

/// Only Macs need telling that the House is an ordinary app.
pub fn at_home() {}
/// What's on this bit of the screen right now, as rgba.
pub fn grab(r: RECT) -> Option<Vec<u8>> {
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    unsafe {
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(screen);
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(dc, bmp);
        let ok = BitBlt(dc, 0, 0, w, h, screen, r.left, r.top, SRCCOPY).is_ok();
        SelectObject(dc, old);
        let mut i = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut px = vec![0u8; (w * h * 4) as usize];
        let got = GetDIBits(dc, bmp, 0, h as u32, Some(px.as_mut_ptr() as _), &mut i, DIB_RGB_COLORS);
        let _ = DeleteObject(bmp);
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        if !ok || got == 0 {
            return None;
        }
        for p in px.chunks_exact_mut(4) {
            p.swap(0, 2);
            p[3] = 255;
        }
        Some(px)
    }
}
/// Something he has to tell you before he can even start.
pub fn alert(title: &str, text: &str) {
    unsafe { MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(title), MB_ICONINFORMATION) };
}
/// Other systems need tidying up after every turn of the loop.
pub fn pool<T>(f: impl FnOnce() -> T) -> T {
    f()
}

/// (monitor, work area) for each screen.
pub fn screens() -> Vec<(RECT, RECT)> {
    unsafe extern "system" fn cb(m: HMONITOR, _: HDC, _: *mut RECT, lp: LPARAM) -> BOOL {
        let v = &mut *(lp.0 as *mut Vec<(RECT, RECT)>);
        let mut i = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetMonitorInfoW(m, &mut i).as_bool() {
            v.push((i.rcMonitor, i.rcWork));
        }
        true.into()
    }
    let mut v: Vec<(RECT, RECT)> = vec![];
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(cb), LPARAM(&mut v as *mut _ as isize));
    }
    // the main one first
    v.sort_by_key(|(m, _)| (m.left != 0 || m.top != 0, m.left));
    v
}
pub fn scale_at(x: i32, y: i32) -> f32 {
    unsafe {
        let m = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        let (mut a, mut b) = (96, 96);
        let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut a, &mut b);
        a as f32 / 96.0
    }
}

/// The monitor something is running full screen on (a game, a film, a presentation).
pub fn fullscreen() -> Option<RECT> {
    unsafe {
        let h = GetForegroundWindow();
        if h.is_invalid() || GetWindowLongW(h, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0 {
            return None;
        }
        let c = class(h);
        if c == "Progman" || c == "WorkerW" || c.starts_with("Shell_") || c.starts_with("LeviScreen") || c.starts_with("HolidayLights") || c.starts_with("Windows.UI.Core") || c.starts_with("XamlExplorer") {
            return None;
        }
        let mut r = RECT::default();
        GetWindowRect(h, &mut r).ok()?;
        let mut i = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut i).ok().ok()?;
        let m = i.rcMonitor;
        (r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom).then_some(m)
    }
}

/// Locked, or showing a password prompt: nobody can see him anyway.
pub fn locked() -> bool {
    unsafe {
        match OpenInputDesktop(DESKTOP_CONTROL_FLAGS(0), false, DESKTOP_READOBJECTS) {
            Ok(d) => {
                let _ = CloseDesktop(d);
                false
            }
            Err(_) => true,
        }
    }
}

pub fn cursor() -> (i32, i32) {
    if let Some(p) = pretend::at() {
        return p;
    }
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x, p.y)
}
/// Is the main mouse button held (whichever hand it's set up for)?
pub fn button_down() -> bool {
    if let Some(d) = pretend::down() {
        return d;
    }
    unsafe {
        let k = if GetSystemMetrics(SM_SWAPBUTTON) != 0 { VK_RBUTTON } else { VK_LBUTTON };
        GetAsyncKeyState(k.0 as i32) < 0
    }
}
pub fn set_cursor(x: i32, y: i32) {
    if pretend::warp(x, y) {
        return;
    }
    unsafe {
        let _ = SetCursorPos(x, y);
    }
}
/// Seconds since the mouse or keyboard was last touched.
pub fn away() -> f32 {
    unsafe {
        let mut l = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        let _ = GetLastInputInfo(&mut l);
        GetTickCount().wrapping_sub(l.dwTime) as f32 / 1000.0
    }
}
/// (minutes past midnight, month, day, "2026-12-24")
pub fn clock() -> (f32, u32, u32, String) {
    let t = unsafe { GetLocalTime() };
    (t.wHour as f32 * 60.0 + t.wMinute as f32, t.wMonth as u32, t.wDay as u32, format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay))
}

// ---- talking to the running copy ------------------------------------------------------------------

pub struct Only(#[allow(dead_code)] HANDLE);
/// A copy started for checks, with a save of its own. It and your Levi never answer to each other.
fn checking() -> bool {
    std::env::var_os("LEVI_DATA").is_some()
}
fn name() -> PCWSTR {
    if checking() { w!("Levi check") } else { w!("Levi") }
}
pub fn only_one() -> Option<Only> {
    // each save folder has a Levi of its own, so checks can run side by side
    let name = match std::env::var("LEVI_DATA") {
        Ok(d) => format!("Local\\LeviScreen.Check.{:x}", d.to_lowercase().replace('\\', "/").bytes().fold(5381u64, |h, b| h.wrapping_mul(33) ^ b as u64)),
        Err(_) => "Local\\LeviScreen.Overlay".into(),
    };
    let name = HSTRING::from(name);
    unsafe {
        SetLastError(WIN32_ERROR(0));
        let m = CreateMutexW(None, false, &name).ok()?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            // hanging on to it would keep it taken after the other one leaves
            let _ = CloseHandle(m);
            return None;
        }
        Some(Only(m))
    }
}
pub fn running() -> bool {
    unsafe { FindWindowW(CONTROLLER, name()).is_ok_and(|h| !h.is_invalid()) }
}
pub fn send(c: &Cmd) -> bool {
    let b = serde_json::to_vec(c).unwrap_or_default();
    unsafe {
        let Ok(h) = FindWindowW(CONTROLLER, name()) else { return false };
        let d = COPYDATASTRUCT { dwData: COPY_CMD, cbData: b.len() as u32, lpData: b.as_ptr() as *mut _ };
        let mut r = 0usize;
        SendMessageTimeoutW(h, WM_COPYDATA, WPARAM(0), LPARAM(&d as *const _ as isize), SMTO_ABORTIFHUNG, 800, Some(&mut r)).0 != 0 && r == 1
    }
}

/// What Levi's up to with your hand, for the House: see app::LINK.
pub fn peek() -> u32 {
    unsafe {
        let Ok(h) = FindWindowW(CONTROLLER, name()) else { return 0 };
        let mut r = 0usize;
        SendMessageTimeoutW(h, WM_PEEK, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, 60, Some(&mut r));
        r as u32
    }
}
/// Whose ordinary window is in front at this spot?
pub fn front_at(x: i32, y: i32) -> Option<u32> {
    let (h, _) = windows().into_iter().find(|(_, r)| x >= r.left && x < r.right && y >= r.top && y < r.bottom)?;
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(HWND(h as *mut _), Some(&mut pid)) };
    Some(pid)
}
/// Desktop pixels to one of the House's points.
pub fn house_scale(ppp: f32) -> f32 {
    ppp
}

pub const HOUSE: PCWSTR = w!("Levi's House");
pub fn open_house() {
    open_house_at("")
}
/// The House, at this page.
pub fn open_house_at(page: &str) {
    if !page.is_empty() {
        // one that's open already looks for this
        let _ = std::fs::write(crate::save::dir().join("page"), page);
    }
    unsafe {
        if let Ok(h) = FindWindowW(None, HOUSE) {
            if !h.is_invalid() {
                if IsIconic(h).as_bool() {
                    let _ = ShowWindow(h, SW_RESTORE);
                }
                let _ = SetForegroundWindow(h);
                return;
            }
        }
    }
    if let Ok(e) = std::env::current_exe() {
        let _ = std::process::Command::new(e).arg("--house").spawn();
    }
}
pub fn open(path: &std::path::Path) {
    unsafe {
        ShellExecuteW(None, w!("open"), &HSTRING::from(path.as_os_str()), None, None, SW_SHOWNORMAL);
    }
}

/// To the Recycle Bin, without asking.
pub fn bin(p: &std::path::Path) -> bool {
    use std::os::windows::ffi::OsStrExt;
    // the list ends with an extra nothing
    let from: Vec<u16> = p.as_os_str().encode_wide().chain([0, 0]).collect();
    let mut op = SHFILEOPSTRUCTW { wFunc: FO_DELETE, pFrom: PCWSTR(from.as_ptr()), fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI).0 as u16, ..Default::default() };
    unsafe { SHFileOperationW(&mut op) == 0 && !op.fAnyOperationsAborted.as_bool() }
}
pub fn shut_house() {
    unsafe {
        if let Ok(h) = FindWindowW(None, HOUSE) {
            let _ = PostMessageW(h, WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
}
/// His line in Windows' own list of apps, where uninstalling asks him first.
pub fn listed(on: bool) {
    let at = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\LeviScreen");
    unsafe {
        if !on {
            let _ = RegDeleteKeyW(HKEY_CURRENT_USER, at);
            return;
        }
        let Ok(exe) = std::env::current_exe() else { return };
        let mut k = HKEY::default();
        if RegCreateKeyW(HKEY_CURRENT_USER, at, &mut k).is_err() {
            return;
        }
        let exe = exe.display().to_string();
        for (n, v) in [(w!("DisplayName"), "Levi".to_string()), (w!("DisplayVersion"), crate::update::build().to_string()), (w!("DisplayIcon"), exe.clone()), (w!("Publisher"), "levi.samschneider.dev".into()), (w!("UninstallString"), format!("\"{exe}\" --uninstall"))] {
            let v: Vec<u16> = v.encode_utf16().chain([0]).collect();
            let _ = RegSetValueExW(k, n, 0, REG_SZ, Some(std::slice::from_raw_parts(v.as_ptr() as *const u8, v.len() * 2)));
        }
        let kb = std::fs::metadata(&exe).map_or(0, |m| (m.len() >> 10) as u32);
        for (n, v) in [(w!("NoModify"), 1u32), (w!("NoRepair"), 1), (w!("EstimatedSize"), kb)] {
            let _ = RegSetValueExW(k, n, 0, REG_DWORD, Some(&v.to_le_bytes()));
        }
        let _ = RegCloseKey(k);
    }
}

/// In the Start menu, so pressing the Windows key and typing his name finds him.
pub fn start_menu(on: bool) {
    use windows::core::Interface;
    use windows::Win32::System::Com::*;
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        // checks make theirs somewhere out of the way
        let dir = match std::env::var_os("LEVI_DATA") {
            Some(d) => std::path::PathBuf::from(d),
            None => {
                let Ok(p) = SHGetKnownFolderPath(&FOLDERID_Programs, KF_FLAG_DEFAULT, None) else { return };
                let s = p.to_string().unwrap_or_default();
                CoTaskMemFree(Some(p.0 as _));
                if s.is_empty() {
                    return;
                }
                s.into()
            }
        };
        let at = dir.join("Levi.lnk");
        if !on {
            let _ = std::fs::remove_file(at);
            return;
        }
        let Ok(exe) = std::env::current_exe() else { return };
        let make = || -> windows::core::Result<()> {
            let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            l.SetPath(&HSTRING::from(exe.as_os_str()))?;
            l.SetDescription(w!("A small black dog for your desktop"))?;
            if let Some(d) = exe.parent() {
                l.SetWorkingDirectory(&HSTRING::from(d.as_os_str()))?;
            }
            l.cast::<IPersistFile>()?.Save(&HSTRING::from(at.as_os_str()), true)
        };
        let _ = make();
    }
}

pub fn autostart(on: bool) {
    unsafe {
        let mut k = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"), 0, KEY_SET_VALUE, &mut k).is_err() {
            return;
        }
        if on {
            let exe = std::env::current_exe().unwrap_or_default();
            let v: Vec<u16> = format!("\"{}\"", exe.display()).encode_utf16().chain([0]).collect();
            let _ = RegSetValueExW(k, w!("LeviScreen"), 0, REG_SZ, Some(std::slice::from_raw_parts(v.as_ptr() as *const u8, v.len() * 2)));
        } else {
            let _ = RegDeleteValueW(k, w!("LeviScreen"));
        }
        let _ = RegCloseKey(k);
    }
}

/// Sleeps until it's time, or until something happens.
pub struct Timer(HANDLE);
impl Timer {
    pub fn new() -> Timer {
        Timer(unsafe { CreateWaitableTimerExW(None, PCWSTR::null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0).unwrap_or_default() })
    }
    pub fn wait(&self, d: std::time::Duration) {
        if d.is_zero() {
            return;
        }
        unsafe {
            let due = -((d.as_nanos() / 100) as i64).max(1);
            if !self.0.is_invalid() && SetWaitableTimer(self.0, &due, 0, None, None, false).is_ok() {
                MsgWaitForMultipleObjectsEx(Some(&[self.0]), 3000, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            } else {
                MsgWaitForMultipleObjectsEx(None, d.as_millis().max(1) as u32, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            }
        }
    }
}
