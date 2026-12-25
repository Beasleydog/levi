# Levi

A small black dog who lives on your Windows or Mac desktop. One file, no installer, no account. Download him at https://levi.samschneider.dev

## Using him

- Windows: run `Levi.exe`. Mac: open `Levi.dmg` and drag him into Applications. He walks on, and a paw appears by the clock.
- Click the paw for Levi's House: tricks, toy box, closet, salon, shop, album and settings. Right-click him, or the paw, for the quick menu. On a Mac the paw always opens the menu, with the House in it.
- Click to pet him, drag to carry him. Set him down near the bottom of the screen to park him, or on top of a window to perch him there.
- Drag him right down past the bottom edge and he peeks over it, just his head and shoulders. Slide him along, click to make him duck, and pull him up to have him back out.
- Pull toys and treats straight out of the Toy box onto your desktop, and drop them back in when you're done. A click does it too.
- Pick up a toy and flick it. Long throws pay more. Coins are pretend and can't be bought.
- His hair grows. Cut it in the salon with scissors, a razor or a comb. There's no undo: a bald patch takes about two weeks to grow out.
- Now and then a wild animal crosses the screen and he hunts it. Click the body to clear it away. Each catch is kept on the Kills page, with the piece of your desktop it happened on; those pictures stay on your computer. Settings can turn this off.
- Ctrl+Alt+L (Control+Option+L on a Mac) sends him to a corner to sit; again lets him go.
- He hides by himself while something is full screen.

His save lives in `%APPDATA%\LeviScreen`, or `~/Library/Application Support/LeviScreen` on a Mac.

The Mac app isn't signed, so the first time macOS refuses to open it. Go to System Settings > Privacy & Security, scroll down, and choose Open Anyway.

## What he uses the internet for

On Windows he puts himself in the Start menu (press the Windows key and type Levi) and in the system's list of apps. Uninstall him there, or in Settings under the extra settings. He'll ask first. His save goes to the Recycle Bin or Trash; pictures you took of him stay in Pictures.

He keeps one line open to levi.samschneider.dev and only listens on it. It can ask him for a short list of things (an animal, a photo from his own album, a picture kept on that site, zoomies and so on) and tell him there's an update. The line is always on; Settings has a switch for updates. The site can't see your screen or files. Like any website it can see the address you connect from.

## Sending out a new version

    git push origin main:release

GitHub tests it, builds it for Windows and Mac, and gives it to the site. Running copies replace themselves the next time he's calm. Copies built by hand never update themselves, so use the one from the site. Anyone who can push to that branch, or get into the server, can put a program on everybody's computer, so keep both locked down.

- `sh server/deploy.sh` updates the page and the server (it needs the server's key).
- https://levi.samschneider.dev/sam is the control page. On the server, `node server.js --setup NAME` with the service's DATA prints a one-time link for choosing the password. It can also show everyone a picture: paste a link or upload one. The server fetches links itself and refuses private addresses, the page redraws the picture without its hidden data, and it's kept under a random name in DATA/pics.

## Building

Needs Rust on Windows 10 or 11.

    cargo build --release        target\release\Levi.exe, the one to share
    cargo test --profile fast    movement, physics, coins, sounds, album

On a Mac, `sh mac/build.sh` makes `dist/Levi.dmg` for both kinds of Mac. There's no Mac here, so GitHub's
do it: push to the `mac-test` branch for a quick build plus live checks, or `release` for the one to share (above),
then look on the `mac-results` branch.

    git push origin main:mac-test
    git fetch origin mac-results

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
| `src\app.rs`, `render.rs` | the loop, the mouse, what gets drawn |
| `src\win\`, `src\mac\` | everything that differs: overlay windows, menus, graphics, sound, photos. The two shaders are the same maths, so change both |
| `src\brain.rs`, `world.rs` | what he decides to do; toys and physics |
| `src\house.rs`, `save.rs`, `catalog.rs` | the House, coins and goals, everything in the shop |
| `art\levi.py`, `toys.py` | the models, built with Blender: `sh art/run.sh art/levi.py` |
| `art\wardrobe.py` | his clothes: `sh art/wardrobe.sh`, then `sh art/wear.sh` for pictures of them |
| `art\live.py`, `box.py`, `budget.py` | checks on a running copy: `python art/live.py`, `python art/budget.py target\release\Levi.exe` |
| `src\wild.rs`, `rag.rs` | the animals, and how they flop about in his mouth |
| `src\hair.rs`, `salon.rs` | how his hair grows and is cut |
| `src\link.rs`, `update.rs` | the line to the site, and updating himself |
| `server\` | the site's server and `/sam`; `python server/test.py` checks it, `python art/sam.py` tries `/sam` itself with a real Levi |
| `art\hunt.py`, `link.py`, `update.py` | more checks on a running copy |
| `site\` | the download page. `python art/site.py`, `icons.py` and `face.py` make its pictures and the icon |
