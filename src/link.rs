//! The line to levi.samschneider.dev, so one button there can surprise everybody's Levi at once.
//! It only listens. Nothing about you or this computer is sent, and the few things it can be told
//! to do are the ones in `heard`. Turned off, it hangs up.
use crate::save::Cmd;
use crate::win;
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};
use tungstenite::Message;

const HOME: &str = "wss://levi.samschneider.dev/ws";
static ON: AtomicBool = AtomicBool::new(false);

/// Follow the setting. The first time it's on, the line goes up.
pub fn want(on: bool) {
    ON.store(on, Relaxed);
    static UP: AtomicBool = AtomicBool::new(false);
    if on && !UP.swap(true, Relaxed) {
        let _ = std::thread::Builder::new().name("link".into()).stack_size(512 << 10).spawn(keep);
    }
}

/// What a message asks for, if it's something he does.
pub fn heard(s: &str) -> Option<Cmd> {
    let v: serde_json::Value = serde_json::from_str(s).ok()?;
    let what = v["what"].as_str().unwrap_or("");
    Some(match v["do"].as_str()? {
        "animal" if what.is_empty() || crate::wild::get(what).is_some() => Cmd::Surprise("animal".into(), what.into()),
        // the picture's name on the site, never an address
        "image" if what.len() == 32 && what.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) => Cmd::Surprise("image".into(), what.into()),
        d @ ("photo" | "zoom" | "bark" | "come" | "nap" | "roll") => Cmd::Surprise(d.into(), String::new()),
        _ => return None,
    })
}

fn keep() {
    let home = if crate::photos::DEV { std::env::var("LEVI_LINK").unwrap_or(HOME.into()) } else { HOME.into() };
    let mut tries = 0u32;
    // not everybody at the same moment when the server comes back
    let mut dice = std::process::id() ^ std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.subsec_nanos());
    loop {
        while !ON.load(Relaxed) {
            std::thread::sleep(Duration::from_secs(3));
        }
        let t = Instant::now();
        let _ = listen(&home);
        tries = if t.elapsed() > Duration::from_secs(90) { 0 } else { (tries + 1).min(6) };
        dice = dice.wrapping_mul(1664525).wrapping_add(1013904223);
        std::thread::sleep(Duration::from_millis((4000u64 << tries) * (500 + (dice >> 16) as u64 % 1000) / 1000));
    }
}

fn listen(home: &str) -> Option<()> {
    let limits = tungstenite::protocol::WebSocketConfig::default().max_message_size(Some(4096)).max_frame_size(Some(4096)).read_buffer_size(4096).write_buffer_size(0);
    let (scheme, rest) = home.split_once("://")?;
    let host = rest.split('/').next()?;
    let door = if host.contains(':') { host.to_string() } else { format!("{host}:{}", if scheme == "wss" { 443 } else { 80 }) };
    let t = door.to_socket_addrs().ok()?.find_map(|a| TcpStream::connect_timeout(&a, Duration::from_secs(10)).ok())?;
    // the server says hello every 45 seconds: silence for much longer means the line's dead
    t.set_read_timeout(Some(Duration::from_secs(120))).ok()?;
    t.set_write_timeout(Some(Duration::from_secs(20))).ok()?;
    let (mut s, _) = tungstenite::client_tls_with_config(home, t, Some(limits), None).ok()?;
    let mut last = Instant::now() - Duration::from_secs(60);
    loop {
        let m = s.read().ok()?;
        if !ON.load(Relaxed) {
            let _ = s.close(None);
            return None;
        }
        // answering a ping happens on the next write
        s.flush().ok()?;
        if let Message::Text(t) = m {
            if t.as_str() == r#"{"do":"update"}"# {
                crate::update::look();
            }
            if let Some(c) = heard(&t).filter(|_| last.elapsed() > Duration::from_secs(2)) {
                last = Instant::now();
                win::send(&c);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_only_does_what_its_allowed_to() {
        assert!(matches!(heard(r#"{"do":"animal","what":"deer"}"#), Some(Cmd::Surprise(a, b)) if a == "animal" && b == "deer"));
        assert!(heard(r#"{"do":"animal","what":""}"#).is_some());
        assert!(matches!(heard(r#"{"do":"image","what":"0123456789abcdef0123456789abcdef"}"#), Some(Cmd::Surprise(a, _)) if a == "image"));
        for bad in [r#"{"do":"image","what":"https://example.com/cat.png"}"#, r#"{"do":"image","what":"../../../../../../../../../../../x"}"#, r#"{"do":"image"}"#, r#"{"do":"animal","what":"../x"}"#, r#"{"do":"quit"}"#, r#""Quit""#, r#"{"Dev":"coins 5"}"#, "", "{}", r#"{"do":5}"#] {
            assert!(heard(bad).is_none(), "{bad}");
        }
    }
}
