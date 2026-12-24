# Levi

A small black dog who lives on your Windows desktop. One file, no installer, no account, nothing sent anywhere.

## Using him

- Run `Levi.exe`. He walks on, and a paw appears by the clock.
- Click the paw for Levi's House: shop, toy box, closet, tricks, album and settings. Right-click him, or the paw, for the quick menu.
- Click to pet him, drag to carry him. Set him down at the bottom of the screen to park him, or on top of a window to perch him there.
- Pick up a toy and flick it. Long throws pay more. Coins are pretend and can't be bought.
- Ctrl+Alt+L sends him to a corner to sit; again lets him go.
- He hides by himself while something is full screen.

His save lives in `%APPDATA%\LeviScreen`.

## Building

Needs Rust on Windows 10 or 11.

    cargo build --release        target\release\Levi.exe, the one to share
    cargo test --profile fast    movement, physics, coins, sounds, album

## His album

Players get random photos from an album built into the app. To make it:

1. Put photos in `album\`.
2. `cargo run --profile fast --features dev` runs the dev build, which reads that folder directly and shows an album card in the House.
3. `target\fast\Levi.exe --bake` (dev build) shrinks them into `assets\album.pack`, without names, locations or other hidden data.
4. Build the release again.

Anyone who has the app can see the photos in it.

## Where things are

| | |
|---|---|
| `src\app.rs`, `win.rs`, `render.rs` | the see-through overlay, mouse, drawing |
| `src\brain.rs`, `world.rs` | what he decides to do; toys and physics |
| `src\house.rs`, `save.rs`, `catalog.rs` | the House, coins and goals, everything in the shop |
| `art\levi.py`, `toys.py` | the models, built with Blender: `sh art/run.sh art/levi.py` |
| `art\live.py`, `budget.py` | checks on a running copy: `python art/live.py`, `python art/budget.py target\release\Levi.exe` |
| `site\` | the download page |
