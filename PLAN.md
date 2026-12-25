# Levi on your screen: the plan

A little 3D Levi lives on your desktop. He wanders, naps, chases your cursor, fetches what
you throw, drags in photos of himself, and goes and sits in the corner when you need to work.

Two rules decide every argument:

1. **He feels like a dog, not a widget.** He has moods, habits and favourites, and he can say no.
2. **He costs nothing and is never in the way.** One click and he sits. Nothing is drawn unless something moved.

Status: plan only. Nothing is built yet.

---

## 1. What I found

**Holiday Lights has two versions.** The old one is Electron. The current one, in
`christmaslights/native`, is Rust drawing straight to the GPU. The black dog lives in the Rust
one, so that is the one to learn from.

| Holiday Lights does this | Levi will |
|---|---|
| Transparent, always-on-top windows that clicks fall through | Do the same |
| Clicks land only on something clickable | Do the same, using Levi's actual outline |
| Sleeps until the next frame is due, and stops drawing when nothing changes | Do the same, with more speed steps |
| Hides when a game or video is fullscreen | Do the same |
| Settings run as a separate process, so closing them frees all their memory | Do the same for the shop window |
| Recovers when the GPU resets or monitors change | Do the same |
| Moves feet by distance travelled, so paws never slide | Same idea, in 3D |
| Uses one full-screen drawing surface per monitor | **Change this:** small surfaces around Levi and each toy |
| Draws flat 2D shapes | **Change this:** a real 3D renderer |

I'll copy the useful parts into this project. Your Holiday Lights code stays untouched.

**The real Levi.** `newsamschneider.com/public/levi.png` shows a black, curly, poodle-type coat
with a big fluffy topknot, floppy curly ears, a greying chin, a hint of white low on the
chest, a tan collar and a purple tag. The model will be based on that photo.

**This PC.** Rust and Blender 4.2 are already installed. The screen is 1920x1080 at 60 Hz on
Intel Iris Xe graphics, so the budgets below are set for integrated graphics.

---

## 2. How his world works

**Your screen is his floor,** seen from slightly above, like Desktop Goose. He can walk
anywhere, which is what lets him chase the cursor and haul photos in. Things have real height:
a thrown ball arcs, bounces, casts a shadow and rolls to a stop. Screen edges are walls.

**The bottom edge is his spot.** Parked there, he sits on top of the taskbar.

**Window tops are perches.** Drop him on a window's top edge and he sits there, and rides along
if you move the window.

He's about 150 px tall by default, adjustable from 80 to 300.

---

## 3. Controls

| Do this | He does this |
|---|---|
| **Click him** | Sits and stays. Click again to release him |
| **Drag him** | Dangles from your cursor, legs paddling. Let go and he lands and shakes off |
| **Drop him at the bottom edge** | Parks there until you release him |
| **Rub the cursor over him** | Petting: he leans in, wags, and rolls over for belly rubs |
| **Right-click him** | Small menu: Come, Go to your spot, Treat, Toys, Nap, Hide for an hour, Open Levi's House |
| **Ctrl+Alt+L** | "Place!" He trots to his corner and sits, from anywhere. Press again to release |
| **Grab and flick a toy** | Throws it, with your hand's real speed |
| **Tray icon** | Everything above, plus Settings and Quit |

**Staying out of the way**
- **Sit means sit.** While parked he never gets up by himself. He may look around, yawn or doze.
- Clicks pass through everything except Levi, his toys and his photos.
- He never takes keyboard focus.
- **Calm mode** keeps him along the bottom strip, with no cursor chasing and no deliveries.
- He hides during fullscreen apps and can have quiet hours.
- He never moves your actual cursor, unless you turn on "Cursor thief" (off by default).

---

## 4. The 3D model

This makes or breaks the app, so it gets its own approval step.

- **Built in Blender from scripts** in this repo, so any change ("bigger ears") is a re-run.
- **Style:** true to Levi's proportions and markings, slightly rounder, with slightly bigger eyes. Realistic
  enough to be *him*, simple enough to read at 150 px.
- **Curls:** sculpted curly clumps give the lumpy outline. Layered fur on top gives soft edges.
- **Staying visible:** black fur on a dark window disappears, so he always gets a soft rim light
  and a faint shadow, which together read on both dark and light windows.
- **Skeleton:** about 40 bones, including jaw, eyelids, brows, a three-part tail and two per ear.
- **Ears, tail and tag swing by physics**, so every movement has follow-through.
- **Size target:** about 12k triangles, with a lighter version for small sizes.

**Animation** mixes authored clips with live adjustment: feet plant properly, his head and eyes
follow the cursor or ball, and moods layer on top of whatever he's doing.

- *Moving:* walk, trot, run, zoomies, skid, turn, jump, sneak, walk backwards while pulling
- *Resting:* sit, lie down, sphinx pose, curl up, sleep on his back, twitchy dreams
- *Playing:* play bow, pounce, catch, carry, tug, shake a toy, dig, roll
- *Little things:* head tilt, sniff, scratch, yawn, stretch, sneeze, shake off, lick nose, pant
- *Tricks:* paw, spin, roll over, play dead, speak, beg

---

## 5. Personality

**Needs** drift slowly: energy, hunger, fun, affection.
**Traits** are sliders you set to match the real Levi: energy, mischief, clinginess, food drive, bravery.
**Memory** builds up: favourite toy, favourite nap spot, tricks he knows, how bonded you are.

Every few seconds he weighs his options using those plus the time of day and what's happening,
with some randomness. He doesn't repeat himself, and he can be interrupted.

**What he gets up to**
- Stalks the cursor, wiggles, pounces. Fast cursor movement excites him; a still cursor is something to sniff
- Brings you a toy and stares until you throw it
- Gets the zoomies, usually in the evening or after a bath
- Hides behind a window and peeks around its edge
- Digs at a spot and sometimes finds something
- Barks at his reflection, chases his tail, steals a sock
- Curls up nearby if you've been working a while, and greets you when you come back
- Sleeps more at night

**No guilt.** He never dies, gets sick or shames you. If he's hungry he sits by his bowl
looking hopeful. A week away earns you an extra-big hello.

---

## 6. Coins and the shop

Coins are earned only by playing. No real money, no online account.

| Earn by | Coins |
|---|---|
| Completed fetch | 2, up to 5 on a streak |
| Mid-air catch | +3 |
| Good petting session (every 10 min) | 3 |
| Trick performed / new trick learned | 1 / 25 |
| Looking at a photo he brings | 5 |
| Digging something up | 5 to 20 |
| First hello of the day | 20 |
| Milestones ("100 fetches") | 25 to 200 |

Ten minutes of play should earn about 60 to 80 coins. Snacks cost 5 to 20, most toys 40 to 200, and
showpieces 400 to 800. You start with 50 coins, a tennis ball and a bowl of kibble. Repeat
rewards taper off, so flicking a ball all day isn't the best strategy. These numbers will be
tuned by simulation and by playing.

**Levi's House** is a normal window with these tabs:
- **Home:** how he's feeling, bond level, today's three small goals
- **Shop:** toys, food, outfits, furniture
- **Toy box:** drag anything out onto the desktop
- **Closet:** try outfits on a live 3D Levi
- **Tricks:** training progress
- **Album:** photos delivered and odd things he's found
- **Settings:** size, traits, calm mode, sound, photo frequency, start with Windows

---

## 7. Catalog

Each toy has to *behave* differently, not just look different.

**Fetch:** tennis ball · squeaky ball · super-bouncy ball · glow ball · football (wobbly
bounces) · stick · giant stick (gets stuck on things) · frisbee (glides) · boomerang · snowball
(bursts) · ball launcher (he can learn to load it)

**Chew and tug:** rope (real rope physics, tug against your cursor) · rubber bone · antler ·
tyre · stuffed treat toy (rolls treats out) · slipper

**Plush:** duck · squirrel · hedgehog · dinosaur · mini Goose (honks) · tiny mailman. They
squeak, get shaken, and sometimes lose stuffing; you can stitch them up.

**Chase:** laser pointer · feather wand · bubbles (he pops them) · wind-up mouse · remote-control
car you steer · butterfly · leaf pile

**Big things:** bed · fancy bed · crate den · kiddie pool · tunnel · agility jump · fire hydrant
· sprinkler · cardboard box

**Food:** kibble · biscuit · bacon · cheese · chicken · carrot · apple slice · peanut butter
(sticky mouth animation) · ice cube (chases it more than eats it) · pup cup · steak · birthday cake ·
broccoli (he may refuse)

**Outfits:** collars and tags · bandanas · sweaters · raincoat · bow tie · sunglasses · party hat ·
Santa hat · antlers · cape · backpack

That is 30 toys, 9 big items, 13 foods and 102 outfits: hats, glasses, neckwear, clothes, wings and packs, shoes, and things for his tail. Outfits come in several colours.

---

## 8. Photos and presents

**Photos.** The app makes a folder called `Levi Photos` in your Pictures folder, with a button
to open it. Drop in JPG, PNG, WebP or GIF (first frame). HEIC works if Windows has the codec.

Every 45 minutes or so (adjustable) he trots off screen and returns walking backwards, tugging
a photo by its corner. It scrapes in, swings and settles.
- Drag it anywhere, resize it, pin it, or open the original
- Flick it off screen to dismiss it, or he drags it away after a few minutes
- Your files are only ever read, never changed, moved or uploaded

**Presents.** Sometimes he brings a toy from the box and wants to play. Rarely, he brings
something *found*: an odd sock, a TV remote, a pinecone, someone else's ball. There are about 25 to
collect in the album.

---

## 9. Things to do together

- **Fetch** with streaks and mid-air catches
- **Tug of war** against your cursor
- **Treat toss:** land it in his mouth
- **Trick training:** show, reward, repeat. He gets reliable over several sessions
- **Hide and seek** behind your open windows
- **Bath time:** scrub him with the cursor, then the shake-off and zoomies
- **Agility:** place jumps and tunnels, lead him with a treat, beat your time
- **Photo mode:** pose him and save a transparent PNG
- **Seasons:** Santa hat in December, leaf piles in autumn, a party on his birthday

---

## 10. How it's built

**One Rust program, two modes.** The overlay runs all the time. Levi's House is the same exe
started separately, only while open. The overlay owns the save file; the House sends it requests.

| Part | Choice | Why |
|---|---|---|
| Rendering | Direct3D 11 with DirectComposition | Same base as Holiday Lights, small and fast |
| Physics | Rapier 3D | Real tumbling and rope joints, and resting objects sleep |
| House window | egui, as in Holiday Lights | Already proven there |
| Model | Blender scripts, exported to glTF, packed into the exe | No loose files |
| Sound | Generated squeaks, paws and pants, plus your own clips | Tiny, and he can have his real bark |

**The main efficiency idea.** A full-screen 3D layer would waste most of its work on empty pixels.
Instead, Levi and each moving item get their own small surface, and Windows slides those
around. The picture and position update together, so he doesn't jitter.

```
src/
  main.rs        start-up and modes
  shell/         windows, monitors, tray, hotkey, input, fullscreen check
  render/        3D renderer, fur, shadows, surfaces
  levi/          skeleton, animation, foot placement, brain, needs, tricks
  world/         physics, toys, food, furniture, photos, window perches
  game/          coins, shop, goals, collection, save file
  house/         the Levi's House window
  sound/
art/             Blender scripts and reference
```

---

## 11. Performance budget

These are targets, not measurements. I'll measure them at every stage, and a stage isn't
finished until it meets them.

| State | Frame rate | CPU (whole machine) | GPU |
|---|---|---|---|
| Hidden or fullscreen app | 0 | about 0% | 0% |
| Parked or asleep | 0 to 12 | under 0.2% | under 1% |
| Wandering | 30 | under 0.7% | under 3% |
| Playing, being dragged | 60 | under 1.5% | under 6% |

**Memory:** under 80 MB for the overlay, aiming for 50. The House adds more only while open.

**How**
- Frame rate follows what's happening. Breathing doesn't need 60 fps
- Nothing changed means nothing drawn
- Physics stops when every toy is at rest
- Decisions happen a few times a second, not every frame
- Photos are shrunk on load and released when they leave
- Window positions are checked only when he needs them
- At most 12 loose items; extras go back to the toy box
- On battery saver he drops to 30 fps and simpler fur

---

## 12. Build order

Each stage ends with something you can run.

| # | Stage | Done when |
|---|---|---|
| 0 | **Foundation:** overlay, 3D surface, click-through, placeholder dog | It meets the idle budget with a smooth moving shape |
| 1 | **Levi's model** | **You look at turnaround renders and say "that's him"** |
| 2 | **Movement:** animations, feet, ears and tail | He walks, runs, sits and sleeps without sliding |
| 3 | **Handling:** sit, drag, park, pet, menu, hotkey | He's never in the way |
| 4 | **Brain:** needs, traits, cursor chasing | **You try him for a day and tell me what feels off** |
| 5 | **Toys:** physics, throwing, fetch, first 6 toys | Fetch is fun by itself |
| 6 | **Levi's House:** coins, shop, food, saving | The earn, buy, use loop works |
| 7 | **Photos and presents** | He hauls in a photo from your folder |
| 8 | **Full catalog and outfits** | Everything in section 7 works |
| 9 | **Activities:** tricks, tug, bath, agility, photo mode | Section 9 works |
| 10 | **Finish:** sound, installer, multi-monitor and long-run tests | It runs 8 hours with no memory growth |

Stages 0 to 5 are the first version worth keeping open all day.

**Testing.** Automated tests cover coins, saves, the brain and physics. Scripted scenes take
screenshots on light and dark backgrounds. CPU, GPU and memory are logged at each stage.

---

## 13. Risks

| Risk | What I'll do |
|---|---|
| **The model doesn't look like Levi.** One front-facing photo isn't enough for his body or tail | More photos, and approval at stage 1 before building on it |
| **Curly black fur turns to mush when small** | Judge it at real size on light and dark windows from day one |
| **Scripted animation looks stiff** | Fewer, better animations first, with physics adding looseness |
| **Small moving surfaces misbehave** on Intel graphics or slow down video | Test in stage 0, with Holiday Lights' proven approach as fallback |
| **Levi and Holiday Lights fight to be on top,** since both keep raising themselves | Levi leaves Holiday Lights' windows alone and re-raises only when another app covers him |
| **It gets annoying** | Calm mode, sit, hotkey, and rare deliveries by default |

**Not included:** real money, online features, Mac or Linux, anything that reads your
keystrokes or screen contents. (Matching the rim light to what's behind him needs a small brightness
sample, so that is off unless you want it; the standard rim light works everywhere.)

---

## 14. What I'd like from you

1. **5 to 10 more photos of Levi:** side, back, standing, tail, lying down, face close-up. This is the most
   valuable thing you can give me.
2. **What he's like:** favourite toy, weird habits, what he's scared of, tricks he knows, his birthday.
3. **A recording of his bark,** if you have one.

Nothing here blocks stage 0. The photos matter for stage 1.

**Choices I made that you may want to change**
- He roams the whole screen like Desktop Goose, rather than only walking along the bottom
- One click means sit; petting is rubbing
- He looks slightly stylised, not photo-real
- He never takes over your cursor unless you allow it
- He never suffers if you ignore him
- Everything stays on this PC. Nothing is published
