// The downloads live in one place. Change them here and every button follows.
// (The same addresses are written into index.html so the buttons work without JavaScript.)
const FILES = "/";
const SYSTEMS = {
  win: { name: "Windows", file: "Levi.exe", needs: "Windows<br>10 and 11", note: "Windows will say the publisher is unknown, because the app isn't signed. Choose More info, then Run anyway." },
  mac: { name: "Mac", file: "Levi.dmg", needs: "macOS 11<br>or later", note: "The app isn't signed with Apple, so your Mac will block it the first time. Open System Settings, Privacy & Security, and choose Open Anyway.", keys: "<kbd>Control</kbd> <kbd>Option</kbd> <kbd>L</kbd>" },
};

const $ = (s) => document.querySelector(s), $$ = (s) => [...document.querySelectorAll(s)];
const calm = matchMedia("(prefers-reduced-motion: reduce)");
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
document.documentElement.classList.add("js");

// which computer is this? iPads say they're Macs, but no Mac has a touch screen
function system(n = navigator) {
  const p = `${n.userAgentData?.platform || ""} ${n.platform || ""} ${n.userAgent}`;
  if (/android|iphone|ipad|ipod|mobile/i.test(p) || (/mac/i.test(p) && n.maxTouchPoints > 1)) return "phone";
  if (/mac/i.test(p)) return "mac";
  return /win/i.test(p) ? "win" : "other";
}
const here = system(), mine = SYSTEMS[here] || SYSTEMS.win, other = mine === SYSTEMS.mac ? SYSTEMS.win : SYSTEMS.mac;
$$("[data-download]").forEach((a) => (a.href = FILES + mine.file));
$$("[data-for]").forEach((s) => (s.textContent = `for ${mine.name}`));
$$("[data-needs]").forEach((s) => (s.innerHTML = mine.needs));
$$("[data-note]").forEach((s) => (s.textContent = mine.note));
$$("[data-other]").forEach((a) => { a.href = FILES + other.file; a.textContent = `Download for ${other.name}`; });
if (mine.keys) $$("[data-keys]").forEach((s) => (s.innerHTML = mine.keys));

// ---- his face: 7 by 3 pictures of the real model, one for each way he can look
const face = $("#face"), hero = $("#hero"), ball = $("#ball"), bubble = $("#bubble");
const pics = { "look-13": $("#face-first") };
let shown = "look-13", at = [3, 1], want = [3, 1], busy = false, seen = true, ready = false;

function load(name) {
  if (pics[name]) return pics[name].decode();
  const i = new Image(960, 805);
  i.alt = "";
  i.src = `img/${name}.webp`;
  pics[name] = i;
  face.insertBefore(i, $("#nose"));
  return i.decode();
}
function show(name) {
  const next = pics[name];
  if (name === shown || !next || !next.complete || !next.naturalWidth) return;
  pics[shown].classList.remove("on");
  next.classList.add("on");
  shown = name;
}
const looking = () => show(`look-${at[1]}${at[0]}`);

// look towards a point on the screen
function lookAt(x, y) {
  const r = face.getBoundingClientRect();
  const dx = (x - r.left - r.width * 0.5) / (innerWidth * 0.36), dy = (y - r.top - r.height * 0.5) / (innerHeight * 0.36);
  want = [Math.max(0, Math.min(6, Math.round(3 + dx * 3))), Math.max(0, Math.min(2, Math.round(1 + dy)))];
}
// his head turns through the pictures in between instead of jumping
setInterval(() => {
  if (!ready || !seen || busy || document.hidden) return;
  const step = [Math.sign(want[0] - at[0]), Math.sign(want[1] - at[1])];
  if (!step[0] && !step[1]) return;
  at = [at[0] + step[0], at[1] + step[1]];
  looking();
}, 48);

let moved = -1e9;
addEventListener("pointermove", (e) => { moved = performance.now(); if (!thrown) lookAt(e.clientX, e.clientY); }, { passive: true });
addEventListener("pointerdown", (e) => { moved = performance.now(); if (!thrown) lookAt(e.clientX, e.clientY); }, { passive: true });

// left alone he blinks, and glances about
async function idle() {
  for (;;) {
    await wait(2600 + Math.random() * 3200);
    if (!ready || !seen || busy || thrown || document.hidden || calm.matches) continue;
    if (performance.now() - moved > 5000) want = Math.random() < 0.55 ? [3, 1] : [1 + Math.floor(Math.random() * 5), Math.floor(Math.random() * 3)];
    if (at[0] === 3 && at[1] === 1) { show("blink"); await wait(130); if (!busy) looking(); }
  }
}

async function wake() {
  const extras = ["boop", "ball", "ballhappy"];
  const looks = calm.matches ? [] : ["blink", ...[...Array(21).keys()].map((n) => `look-${Math.floor(n / 7)}${n % 7}`)];
  await Promise.allSettled([...extras, ...looks].map(load));
  ready = !calm.matches;
  if (ready) idle();
}
if (document.readyState === "complete") wake(); else addEventListener("load", wake);
new IntersectionObserver((e) => (seen = e[0].isIntersecting)).observe(hero);

let hush;
function say(t) {
  bubble.textContent = t;
  bubble.classList.add("on");
  clearTimeout(hush);
  hush = setTimeout(() => bubble.classList.remove("on"), 1100);
}

// ---- boop
$("#nose").addEventListener("click", async () => {
  if (busy) return;
  busy = true;
  await load("boop").catch(() => {});
  show("boop");
  say("Boop!");
  face.classList.add("boop");
  await wait(620);
  face.classList.remove("boop");
  at = want = [3, 1];
  looking();
  busy = false;
});

// ---- throw the ball: it bounces round the hero, he watches it, he catches it
let thrown = false;
ball.addEventListener("click", async () => {
  if (thrown || busy) return;
  thrown = true;
  ball.classList.add("away");
  await Promise.allSettled([load("ball"), load("ballhappy")]);
  if (!calm.matches) await fly();
  busy = true;
  ball.style.opacity = 0;
  show("ball");
  await wait(420);
  show("ballhappy");
  say("Good boy!");
  await wait(1250);
  at = want = [3, 1];
  looking();
  busy = false;
  ball.style.transform = "";
  ball.style.opacity = "";
  ball.classList.remove("away");
  thrown = false;
});
function fly() {
  const h = hero.getBoundingClientRect(), b = ball.getBoundingClientRect(), f = face.getBoundingClientRect();
  const size = b.width, floor = h.height - size, wall = h.width - size;
  let x = b.left - h.left, y = b.top - h.top;
  const x0 = x, y0 = y, mouth = [f.left - h.left + f.width * 0.5 - size / 2, f.top - h.top + f.height * 0.69 - size / 2];
  const g = h.height * 4.2;
  let vx = h.width * 1.05, vy = -Math.sqrt(2 * g * h.height * 0.62), last = performance.now(), t = 0, spin = 0, from = null;
  return new Promise((done) => {
    const frame = (now) => {
      const dt = Math.min(0.03, (now - last) / 1000);
      last = now;
      t += dt;
      if (t < 1.9) {
        vy += g * dt; x += vx * dt; y += vy * dt;
        if (y > floor) { y = floor; vy *= -0.74; vx *= 0.9; }
        if (x > wall) { x = wall; vx *= -0.82; }
        if (x < 0) { x = 0; vx *= -0.82; }
        spin += vx * dt * 0.7;
      } else {
        from ||= [x, y];
        const k = Math.min(1, (t - 1.9) / 0.42);
        x = from[0] + (mouth[0] - from[0]) * k;
        y = from[1] + (mouth[1] - from[1]) * k - Math.sin(k * Math.PI) * h.height * 0.16;
        if (k === 1) return done();
      }
      ball.style.transform = `translate(${x - x0}px, ${y - y0}px) rotate(${spin}deg)`;
      const now2 = hero.getBoundingClientRect();
      lookAt(now2.left + x + size / 2, now2.top + y + size / 2);
      requestAnimationFrame(frame);
    };
    requestAnimationFrame(frame);
  });
}

// ---- dressing up
const fit = $("#fit"), wearing = { plain: "in his tan collar and blue tag", sunglasses: "in sunglasses", santa_hat: "in a Santa hat", party_hat: "in a party hat", antlers: "in antlers", bow_tie: "in a bow tie", bandana: "in a bandana" };
$$(".rack input").forEach((r) => r.addEventListener("change", async () => {
  const i = new Image();
  i.src = `img/wear-${r.value}.webp`;
  await i.decode().catch(() => {});
  if (!r.checked) return;
  fit.src = i.src;
  fit.alt = `Levi ${wearing[r.value]}`;
}));
new IntersectionObserver((e, o) => {
  if (!e[0].isIntersecting) return;
  o.disconnect();
  Object.keys(wearing).forEach((w) => (new Image().src = `img/wear-${w}.webp`));
}, { rootMargin: "200px" }).observe(fit);

// ---- he pops up as you reach him
if (!calm.matches && "IntersectionObserver" in window) {
  const up = new IntersectionObserver((es) => es.forEach((e) => { if (e.isIntersecting) { e.target.firstRise.classList.add("up"); up.unobserve(e.target); } }), { rootMargin: "0px 0px -22% 0px" });
  $$(".band .pic").forEach((p) => { const s = p.closest(".band"); p.classList.add("rise"); s.firstRise = p; up.observe(s); });
}

// ---- phones and tablets can't run him
if (here === "phone") {
  // nothing to download on a phone: the tag sends the link to a computer instead
  $$(".notwin").forEach((p) => (p.hidden = false));
  $$("[data-note], .other").forEach((p) => (p.hidden = true));
  $$("[data-needs]").forEach((s) => (s.innerHTML = "For Windows<br>and Mac"));
  $$("[data-download]").forEach((a) => {
    const [big, small] = a.children, link = location.origin + "/";
    a.href = link; a.setAttribute("role", "button");
    big.textContent = navigator.share ? "Send link" : "Copy link"; small.textContent = `${navigator.share ? "to" : "for"} your computer`;
    a.addEventListener("click", async (e) => {
      e.preventDefault();
      if (navigator.share) return navigator.share({ title: "Levi, a desktop dog", url: link }).catch(() => {});
      try { await navigator.clipboard.writeText(link); big.textContent = "Copied"; } catch { small.textContent = location.host; }
    });
  });
}
