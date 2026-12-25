//! He keeps himself up to date. New builds come from levi.samschneider.dev, which gets them from GitHub:
//! see .github/workflows/release.yml. A copy built here has no number and leaves itself alone.
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::Duration;

const HOME: &str = "https://levi.samschneider.dev";
/// What this system's update is called.
const FILE: &str = if cfg!(windows) { "Levi.exe" } else { "Levi.tar.gz" };
const MOST: u64 = 200 << 20;

static ON: AtomicBool = AtomicBool::new(false);
static LOOK: AtomicBool = AtomicBool::new(false);
/// a new one's downloaded and checked, ready to swap in
static WAITING: AtomicU32 = AtomicU32::new(0);
static PARCEL: Mutex<Option<PathBuf>> = Mutex::new(None);

pub fn build() -> u32 {
    let n = option_env!("LEVI_BUILD").and_then(|b| b.parse().ok()).unwrap_or(0);
    // checks pretend to be an older one
    if crate::photos::DEV { std::env::var("LEVI_BUILD").ok().and_then(|b| b.parse().ok()).unwrap_or(n) } else { n }
}
fn home() -> String {
    if crate::photos::DEV { std::env::var("LEVI_HOME").unwrap_or(HOME.into()) } else { HOME.into() }
}
/// Just swapped: this is the new one starting.
pub fn fresh() -> bool {
    std::env::args().any(|a| a == "--updated")
}
pub fn waiting() -> bool {
    WAITING.load(Relaxed) > 0 && ON.load(Relaxed)
}
/// The site says there's a new one.
pub fn look() {
    LOOK.store(true, Relaxed);
}

/// Follow the setting, and start looking the first time it's on.
pub fn want(on: bool) {
    ON.store(on, Relaxed);
    static UP: AtomicBool = AtomicBool::new(false);
    if on && build() > 0 && !UP.swap(true, Relaxed) {
        let _ = std::thread::Builder::new().name("update".into()).stack_size(512 << 10).spawn(|| {
            tidy();
            let quick = crate::photos::DEV && std::env::var_os("LEVI_HOME").is_some();
            // straight after an update there's nothing to look for, and no way to go round in circles
            let mut left = if quick && !fresh() { 1 } else if fresh() { 6 * 3600 } else { 90 };
            loop {
                std::thread::sleep(Duration::from_secs(1));
                left -= 1;
                if LOOK.swap(false, Relaxed) {
                    // everybody hears at once, so they don't all ask at once
                    left = left.min(if quick { 1 } else { 5 + (std::process::id() / 4 % 240) as i32 });
                }
                if left <= 0 {
                    left = 6 * 3600;
                    if ON.load(Relaxed) && WAITING.load(Relaxed) == 0 {
                        fetch();
                    }
                }
            }
        });
    }
}

fn fetch() -> Option<()> {
    let (bundle, room) = place()?;
    let mut news = vec![];
    get(&format!("{}/update.json", home()), 1 << 16, &mut news)?;
    let v: serde_json::Value = serde_json::from_slice(&news).ok()?;
    let n = v["build"].as_u64()? as u32;
    if n <= build() {
        return None;
    }
    let (size, sha) = (v["files"][FILE]["size"].as_u64()?, v["files"][FILE]["sha256"].as_str()?.to_ascii_lowercase());
    std::fs::create_dir_all(&room).ok()?;
    let to = parcel(&bundle, &room);
    let mut w = Hashed { f: std::fs::File::create(&to).ok()?, h: Sha256::new(), n: 0 };
    let got = get(&format!("{}/get/{n}/{FILE}", home()), size.min(MOST), &mut w);
    let whole = got.is_some() && w.n == size && w.h.finalize().iter().map(|b| format!("{b:02x}")).collect::<String>() == sha && w.f.sync_all().is_ok();
    drop(w.f);
    if !whole || !unpack(&to) {
        let _ = std::fs::remove_file(&to);
        return None;
    }
    *PARCEL.lock().ok()? = Some(to);
    WAITING.store(n, Relaxed);
    Some(())
}

struct Hashed {
    f: std::fs::File,
    h: Sha256,
    n: u64,
}
impl Write for Hashed {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.f.write_all(b)?;
        self.h.update(b);
        self.n += b.len() as u64;
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.f.flush()
    }
}

/// Something small from the site, by its path.
pub fn small(path: &str, most: u64) -> Option<Vec<u8>> {
    let mut v = vec![];
    get(&format!("{}{path}", home()), most, &mut v).map(|_| v)
}
/// A plain GET: no redirects, and never more than it said.
fn get(url: &str, most: u64, out: &mut dyn Write) -> Option<()> {
    trait Pipe: Read + Write {}
    impl<T: Read + Write> Pipe for T {}
    let (scheme, rest) = url.split_once("://")?;
    let (host, path) = rest.split_at(rest.find('/')?);
    let tls = scheme == "https";
    let door = if host.contains(':') { host.to_string() } else { format!("{host}:{}", if tls { 443 } else { 80 }) };
    let t = door.to_socket_addrs().ok()?.find_map(|a| TcpStream::connect_timeout(&a, Duration::from_secs(10)).ok())?;
    t.set_read_timeout(Some(Duration::from_secs(30))).ok()?;
    t.set_write_timeout(Some(Duration::from_secs(30))).ok()?;
    let mut s: Box<dyn Pipe> = if tls { Box::new(native_tls::TlsConnector::new().ok()?.connect(host, t).ok()?) } else { Box::new(t) };
    write!(s, "GET {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: Levi\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n").ok()?;
    let (mut buf, mut have) = (vec![0u8; 32 << 10], 0);
    let end = loop {
        let n = s.read(&mut buf[have..]).ok().filter(|n| *n > 0)?;
        have += n;
        if let Some(i) = buf[..have].windows(4).position(|w| w == b"\r\n\r\n") {
            break i + 4;
        }
        if have == buf.len() {
            return None;
        }
    };
    let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
    if !head.starts_with("http/1.1 200") {
        return None;
    }
    let size: u64 = head.lines().find_map(|l| l.strip_prefix("content-length:"))?.trim().parse().ok()?;
    if size > most {
        return None;
    }
    let mut left = size;
    let mut chunk = (have - end).min(left as usize);
    out.write_all(&buf[end..end + chunk]).ok()?;
    left -= chunk as u64;
    while left > 0 {
        chunk = s.read(&mut buf).ok().filter(|n| *n > 0)?.min(left as usize);
        out.write_all(&buf[..chunk]).ok()?;
        left -= chunk as u64;
    }
    Some(())
}

/// What to remove to be rid of him: the program, or on a Mac the whole app.
pub fn home_of() -> Option<PathBuf> {
    place().map(|p| p.0).or_else(|| std::env::current_exe().ok())
}

// ---- Windows: one file. A running program can't be written over, but it can be renamed
#[cfg(windows)]
fn place() -> Option<(PathBuf, PathBuf)> {
    let e = std::env::current_exe().ok()?;
    let d = e.parent()?.to_path_buf();
    Some((e, d))
}
#[cfg(windows)]
fn parcel(exe: &Path, _: &Path) -> PathBuf {
    exe.with_extension("new")
}
#[cfg(windows)]
fn unpack(p: &Path) -> bool {
    let mut b = [0u8; 2];
    std::fs::File::open(p).and_then(|mut f| f.read_exact(&mut b)).is_ok() && &b == b"MZ"
}
#[cfg(windows)]
fn tidy() {
    if let Some((e, _)) = place() {
        let _ = std::fs::remove_file(e.with_extension("old"));
        let _ = std::fs::remove_file(e.with_extension("new"));
    }
}
#[cfg(windows)]
fn swap(new: &Path) -> Option<PathBuf> {
    let (exe, _) = place()?;
    let old = exe.with_extension("old");
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&exe, &old).ok()?;
    if std::fs::rename(new, &exe).is_err() {
        let _ = std::fs::rename(&old, &exe);
        return None;
    }
    Some(exe)
}

// ---- Mac: the whole Levi.app, unpacked next to the old one and traded places with it
#[cfg(not(windows))]
fn place() -> Option<(PathBuf, PathBuf)> {
    let e = std::env::current_exe().ok()?.canonicalize().ok()?;
    let app = e.ancestors().nth(3)?.to_path_buf();
    let at = app.to_string_lossy().to_string();
    // opened straight from the download, it's somewhere it can't be changed
    if app.extension()? != "app" || at.contains("/AppTranslocation/") || at.starts_with("/Volumes/") {
        return None;
    }
    let room = app.parent()?.join(".Levi-update");
    Some((app, room))
}
#[cfg(not(windows))]
fn parcel(_: &Path, room: &Path) -> PathBuf {
    room.join("Levi.tar.gz")
}
#[cfg(not(windows))]
fn unpack(p: &Path) -> bool {
    let Some(room) = p.parent() else { return false };
    let ok = |c: &mut std::process::Command| c.status().is_ok_and(|s| s.success());
    let app = room.join("Levi.app");
    let _ = std::fs::remove_dir_all(&app);
    ok(std::process::Command::new("/usr/bin/tar").arg("-xzf").arg(p).arg("-C").arg(room)) && ok(std::process::Command::new("/usr/bin/codesign").args(["--verify", "--strict"]).arg(&app)) && app.join("Contents/MacOS/Levi").is_file()
}
#[cfg(not(windows))]
fn tidy() {
    if let Some((_, room)) = place() {
        let _ = std::fs::remove_dir_all(room);
    }
}
#[cfg(not(windows))]
fn swap(p: &Path) -> Option<PathBuf> {
    let (app, room) = place()?;
    let old = room.join("old.app");
    let _ = std::fs::remove_dir_all(&old);
    std::fs::rename(&app, &old).ok()?;
    if std::fs::rename(p.parent()?.join("Levi.app"), &app).is_err() {
        let _ = std::fs::rename(&old, &app);
        return None;
    }
    Some(app.join("Contents/MacOS/Levi"))
}

/// Trade places with the new one and start it. True if this copy should now leave.
pub fn go() -> bool {
    WAITING.store(0, Relaxed);
    let Some(new) = PARCEL.lock().ok().and_then(|mut p| p.take()) else { return false };
    let Some(exe) = swap(&new) else { return false };
    std::process::Command::new(exe).arg("--updated").spawn().is_ok()
}
