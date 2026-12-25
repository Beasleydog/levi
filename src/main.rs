#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod body;
mod brain;
mod hair;
mod house;
mod link;
mod photos;
mod sound;
mod card;
mod catalog;
mod save;
#[cfg(windows)]
mod win;
#[cfg(target_os = "macos")]
#[path = "mac/mod.rs"]
mod win;
mod pretend;
mod rag;
mod update;
mod wild;
mod world;
mod dev;
mod render;
mod rig;
mod rip;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let has = |f: &str| args.iter().position(|a| a == f);
    if let Some(i) = has("--shot") {
        return dev::shot(&args[i + 1], args.get(i + 2).map_or("", |s| s.as_str()));
    }
    if let Some(i) = has("--film") {
        let n = |k: usize, d: f32| args.get(i + k).and_then(|s| s.parse().ok()).unwrap_or(d);
        return dev::film(&args[i + 1], &args[i + 2], n(3, 0.4), n(4, 170.0));
    }
    // ask the running copy for something, e.g. --send "\"Come\""
    if let Some(i) = has("--send") {
        let ok = args.get(i + 1).and_then(|s| serde_json::from_str(s).ok()).is_some_and(|c| win::send(&c));
        std::process::exit(!ok as i32);
    }
    if has("--build").is_some() {
        println!("{}", update::build());
        return;
    }
    if has("--quit").is_some() {
        win::send(&save::Cmd::Quit);
        return;
    }
    if photos::DEV && has("--bake").is_some() {
        let r = photos::bake(&photos::folder(), &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/album.pack"));
        match r {
            Ok(n) => println!("{n} photos baked into the album. Build the app again to ship them."),
            Err(e) => {
                eprintln!("The album wasn't changed. {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    if has("--uninstall").is_some() {
        return house::bye::run();
    }
    if has("--house").is_some() {
        return house::run();
    }
    app::run();
}
