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

// ---- his face: 7 by 3 pictures of the real model, one for each way he can look, and a map of how everything
// moves from each to the next (art/flow.py), so the graphics chip can bend one into another and his head really turns
const face = $("#face"), hero = $("#hero"), ball = $("#ball"), bubble = $("#bubble"), still = $("#face-first");
const COLS = 7, ROWS = 3, GW = 48, GH = 40, small = Math.min(innerWidth, 760) * Math.min(devicePixelRatio || 1, 2) < 900;
const at = { x: 3, y: 1, vx: 0, vy: 0 }, want = { x: 3, y: 1 };
let gl = null, busy = false, seen = true, ready = false, thrown = false, held = false, ticking = false, last = 0;
let over = null, mix = 0, mixTo = 0, uni = {};
const tex = {};

const VERT = "attribute vec2 p; varying vec2 v; void main() { v = vec2(p.x * .5 + .5, .5 - p.y * .5); gl_Position = vec4(p, 0., 1.); }";
const FRAG = `precision highp float;
varying vec2 v; uniform sampler2D a, b, c, d, over, sides, updown; uniform vec2 cell, part; uniform float mixed;
const vec2 grid = vec2(48., 40.), tiles = vec2(7., 3.);
vec2 flow(sampler2D m, vec2 tile, vec2 at, float back) {
  vec4 f = texture2D(m, (tile * grid + clamp(at * grid, vec2(.5), grid - .5)) / (tiles * grid));
  return ((back > .5 ? f.zw : f.xy) * 255. - 128.) / 127. * 200. / vec2(960., 805.);
}
vec4 bent(sampler2D s, vec2 corner) {
  vec2 go = part - corner, q = v;
  for (int i = 0; i < 3; i++) q = v - abs(go.x) * flow(sides, cell + corner, q, step(go.x, 0.)) - abs(go.y) * flow(updown, cell + corner, q, step(go.y, 0.));
  return texture2D(s, q);
}
void main() {
  vec4 o = mix(mix(bent(a, vec2(0., 0.)), bent(b, vec2(1., 0.)), part.x), mix(bent(c, vec2(0., 1.)), bent(d, vec2(1., 1.)), part.x), part.y);
  gl_FragColor = mix(o, texture2D(over, v), mixed);
}`;

function picture(name) {
  const i = new Image(960, 805);
  i.src = `img/${name}.webp`;
  return i.decode().then(() => i);
}
function upload(src) {
  const t = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, t);
  for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, k, gl.CLAMP_TO_EDGE);
  for (const k of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, k, gl.LINEAR);
  if (src instanceof Uint8Array) {
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, GW * COLS, GH * ROWS, 0, gl.RGBA, gl.UNSIGNED_BYTE, src);
  } else {
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, src);
  }
  return t;
}
async function setUp() {
  const canvas = document.createElement("canvas"), W = small ? 640 : 960, H = small ? 537 : 805;
  canvas.width = W; canvas.height = H;
  canvas.setAttribute("aria-hidden", "true");
  gl = canvas.getContext("webgl", { alpha: true, premultipliedAlpha: true, antialias: false });
  if (!gl) return false;
  const prog = gl.createProgram();
  for (const [kind, text] of [[gl.VERTEX_SHADER, VERT], [gl.FRAGMENT_SHADER, FRAG]]) {
    const s = gl.createShader(kind);
    gl.shaderSource(s, text); gl.compileShader(s); gl.attachShader(prog, s);
  }
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) return false;
  gl.useProgram(prog);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0); gl.bindAttribLocation(prog, 0, "p"); gl.linkProgram(prog); gl.useProgram(prog);
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  for (const n of ["a", "b", "c", "d", "over", "sides", "updown", "cell", "part", "mixed"]) uni[n] = gl.getUniformLocation(prog, n);
  ["a", "b", "c", "d", "over", "sides", "updown"].forEach((n, i) => gl.uniform1i(uni[n], i));
  const map = fetch("img/look.bin").then((r) => { if (!r.ok) throw 0; return r.arrayBuffer(); });
  // phones get smaller copies on the chip; one at a time, so the page never stutters while it loads
  const shrink = document.createElement("canvas"), pen = shrink.getContext("2d");
  shrink.width = W; shrink.height = H;
  const names = ["blink", "boop", "ball", "ballhappy", ...[...Array(COLS * ROWS).keys()].map((n) => `look-${Math.floor(n / COLS)}${n % COLS}`)];
  const pics = names.map((n) => { const p = picture(n); p.catch(() => {}); return p; });
  for (const [k, n] of names.entries()) {
    const i = await pics[k];
    if (small) { pen.clearRect(0, 0, W, H); pen.drawImage(i, 0, 0, W, H); }
    tex[n] = upload(small ? shrink : i);
    await new Promise(requestAnimationFrame);
  }
  const m = new Uint8Array(await map), half = m.length / 2;
  tex.sides = upload(m.subarray(0, half)); tex.updown = upload(m.subarray(half));
  canvas.addEventListener("webglcontextlost", () => { ready = false; canvas.remove(); still.classList.add("on"); });
  draw();
  face.insertBefore(canvas, $("#nose"));
  still.classList.remove("on");
  return true;
}
function draw() {
  const cx = Math.min(COLS - 2, Math.floor(at.x)), cy = Math.min(ROWS - 2, Math.floor(at.y)), look = (x, y) => tex[`look-${cy + y}${cx + x}`];
  [look(0, 0), look(1, 0), look(0, 1), look(1, 1), tex[over] || look(0, 0), tex.sides, tex.updown].forEach((t, i) => { gl.activeTexture(gl.TEXTURE0 + i); gl.bindTexture(gl.TEXTURE_2D, t); });
  gl.uniform2f(uni.cell, cx, cy); gl.uniform2f(uni.part, at.x - cx, at.y - cy); gl.uniform1f(uni.mixed, over ? mix : 0);
  gl.drawArrays(gl.TRIANGLES, 0, 3);
}
// a soft spring takes his head to where he wants to look; nothing runs once he's there
function tick(now) {
  const dt = Math.min(0.034, (now - last) / 1000 || 0.016);
  last = now;
  let moving = false;
  for (const [k, v, far] of [["x", "vx", COLS - 1], ["y", "vy", ROWS - 1]]) {
    const stiff = 90;
    for (let i = 0; i < 4; i++) { at[v] += ((want[k] - at[k]) * stiff - at[v] * 2 * Math.sqrt(stiff)) * dt / 4; at[k] += at[v] * dt / 4; }
    at[k] = Math.max(0, Math.min(far, at[k]));
    if (Math.abs(want[k] - at[k]) > 0.002 || Math.abs(at[v]) > 0.01) moving = true; else { at[k] = want[k]; at[v] = 0; }
  }
  if (mix !== mixTo) { const s = dt / 0.075; mix = mixTo > mix ? Math.min(mixTo, mix + s) : Math.max(mixTo, mix - s); moving = true; }
  if (!mix && !mixTo) over = null;
  if (ready) draw();
  ticking = moving && ready && seen && !document.hidden;
  if (ticking) requestAnimationFrame(tick);
}
function go() { if (!ticking && ready && seen) { ticking = true; last = performance.now(); requestAnimationFrame(tick); } }
// a face he pulls (or null for his usual one), faded in and out quickly
function pull(name) {
  if (name && over && over !== name) mix = 1;
  if (name) over = name;
  mixTo = name ? 1 : 0;
  go();
}

// look towards a point on the screen
function lookAt(x, y) {
  const r = face.getBoundingClientRect();
  const dx = (x - r.left - r.width * 0.5) / (innerWidth * 0.36), dy = (y - r.top - r.height * 0.5) / (innerHeight * 0.36);
  want.x = Math.max(0, Math.min(6, 3 + dx * 3)); want.y = Math.max(0, Math.min(2, 1 + dy));
  go();
}
const ahead = () => { want.x = 3; want.y = 1; go(); };

let moved = -1e9;
// a finger that's scrolling the page isn't something to stare at: touches count when they land, a mouse all the time
for (const kind of ["pointermove", "pointerdown"]) addEventListener(kind, (e) => {
  if (e.pointerType === "touch" && kind === "pointermove") return;
  moved = performance.now();
  if (!thrown && !held && !busy) lookAt(e.clientX, e.clientY);
}, { passive: true });

// left alone he blinks, and glances about
async function idle() {
  for (;;) {
    await wait(2600 + Math.random() * 3200);
    if (!ready || !seen || busy || thrown || held || document.hidden) continue;
    if (performance.now() - moved > 4000) { if (Math.random() < 0.55) ahead(); else { want.x = 1 + Math.floor(Math.random() * 5); want.y = Math.floor(Math.random() * 3); go(); } }
    if (!ticking && Math.abs(at.x - 3) < 0.01 && Math.abs(at.y - 1) < 0.01) { pull("blink"); await wait(150); if (!busy) pull(null); }
  }
}
async function wake() {
  if (calm.matches) return;
  ready = await setUp().catch(() => false);
  if (ready) idle();
}
if (document.readyState === "complete") wake(); else addEventListener("load", wake);
new IntersectionObserver((e) => { seen = e[0].isIntersecting; if (seen) go(); }).observe(hero);
document.addEventListener("visibilitychange", () => { if (!document.hidden) { ticking = false; go(); } });

let hush;
function say(t) {
  bubble.textContent = t;
  bubble.classList.add("on");
  clearTimeout(hush);
  hush = setTimeout(() => bubble.classList.remove("on"), 1100);
}

// without the moving face, the one still picture changes instead
async function face_(name) {
  if (ready) return pull(name);
  still.src = `img/${name || "look-13"}.webp`;
}

// ---- boop
$("#nose").addEventListener("click", async () => {
  if (busy || thrown) return;
  busy = true;
  ahead();
  face_("boop");
  say("Boop!");
  face.classList.add("boop");
  await wait(620);
  face.classList.remove("boop");
  face_(null);
  busy = false;
});

// ---- the ball: pick it up and throw it. It bounces round the hero, he watches it, and he catches it
const b = { x: 0, y: 0, vx: 0, vy: 0, turn: 0 };   // how far it is from where it usually lies
let trail = [], grab = null, flying = 0, tapped = false;
const place = () => (ball.style.transform = b.x || b.y || b.turn ? `translate(${b.x}px, ${b.y}px) rotate(${b.turn}deg)` : "");
function room() {   // how far it can go each way, and where his mouth is
  const h = hero.getBoundingClientRect(), f = face.getBoundingClientRect(), s = ball.offsetWidth, x = ball.offsetLeft, y = ball.offsetTop;
  return { h, s, left: -x, right: h.width - s - x, top: -y, floor: h.height - ball.offsetHeight - y, mouth: [f.left - h.left + f.width * 0.5 - s / 2 - x, f.top - h.top + f.height * 0.69 - s / 2 - y] };
}
const watch = (r) => lookAt(r.h.left + ball.offsetLeft + b.x + r.s / 2, r.h.top + ball.offsetTop + b.y + r.s / 2);

ball.addEventListener("pointerdown", (e) => {
  if (thrown || busy || held || e.button) return;
  cancelAnimationFrame(flying);
  held = true; tapped = true;
  grab = { id: e.pointerId, x: e.clientX - b.x, y: e.clientY - b.y, x0: e.clientX, y0: e.clientY };
  trail = [[e.timeStamp, e.clientX, e.clientY]];
  ball.setPointerCapture(e.pointerId);
  ball.classList.add("held");
});
ball.addEventListener("pointermove", (e) => {
  if (!held || e.pointerId !== grab.id) return;
  if (Math.hypot(e.clientX - grab.x0, e.clientY - grab.y0) > 6) tapped = false;
  if (tapped) return;
  for (const p of e.getCoalescedEvents?.() || []) trail.push([p.timeStamp, p.clientX, p.clientY]);
  trail.push([e.timeStamp, e.clientX, e.clientY]);
  trail = trail.filter((p) => e.timeStamp - p[0] < 100);
  const r = room();
  b.x = Math.max(r.left, Math.min(r.right, e.clientX - grab.x)); b.y = Math.max(r.top, Math.min(r.floor, e.clientY - grab.y));
  place(); watch(r);
});
function letGo(e) {
  if (!held || e.pointerId !== grab.id) return;
  held = false;
  ball.classList.remove("held");
  if (tapped) return;      // that was a tap: the click below throws it for you
  const recent = trail.filter((p) => e.timeStamp - p[0] < 100), p = recent[0], t = p ? Math.max(0.016, (e.timeStamp - p[0]) / 1000) : 1, most = hero.clientWidth * 1.2 + 1800;
  b.vx = p ? (e.clientX - p[1]) / t : 0; b.vy = p ? (e.clientY - p[2]) / t : 0;
  const speed = Math.hypot(b.vx, b.vy), r = room(), near = Math.hypot(b.x - r.mouth[0], b.y - r.mouth[1]) < r.s * 1.3;
  if (speed > most) { b.vx *= most / speed; b.vy *= most / speed; }
  if (near && speed < 500) return fetchIt(0);
  if (speed > 260) return fetchIt(1.7);
  b.vx = b.vy = 0;         // put down, not thrown: it drops and stays there for another go
  last2 = 0; flying = requestAnimationFrame(settle);
}
ball.addEventListener("pointerup", letGo);
ball.addEventListener("pointercancel", letGo);
// a finger on the ball moves the ball, never the page
for (const kind of ["touchstart", "touchmove"]) ball.addEventListener(kind, (e) => { if (kind === "touchmove" && e.cancelable) e.preventDefault(); }, { passive: false });
ball.addEventListener("click", (e) => {
  if (thrown || busy || (e.detail && !tapped)) return;
  tapped = false;
  const h = hero.clientHeight;
  cancelAnimationFrame(flying);
  b.vx = hero.clientWidth * (b.x + ball.offsetLeft < hero.clientWidth / 2 ? 1.05 : -1.05); b.vy = -Math.sqrt(2 * 4.2 * h * h * 0.62);
  fetchIt(1.9);
});

let last2 = 0;
function step(dt, r, bounce = 0.74) {
  const g = hero.clientHeight * 4.2;
  b.vy += g * dt; b.x += b.vx * dt; b.y += b.vy * dt;
  if (b.y > r.floor) { b.y = r.floor; b.vy *= Math.abs(b.vy) < g * 0.05 ? 0 : -bounce; b.vx *= 0.9; }
  if (b.y < r.top) { b.y = r.top; b.vy *= -0.6; }
  if (b.x > r.right) { b.x = r.right; b.vx *= -0.82; }
  if (b.x < r.left) { b.x = r.left; b.vx *= -0.82; }
  b.turn += b.vx * dt * 0.7;
}
function settle(now) {
  const dt = last2 ? Math.min(0.03, (now - last2) / 1000) : 0.016, r = room();
  last2 = now;
  step(dt, r, 0.5); place(); watch(r);
  if (b.y < r.floor || b.vy) flying = requestAnimationFrame(settle);
}
async function fetchIt(secs) {
  thrown = true;
  ball.classList.add("away");
  if (!calm.matches) await fly(secs);
  busy = true;
  ahead();
  ball.style.opacity = 0;
  face_("ball");
  await wait(420);
  face_("ballhappy");
  say("Good boy!");
  await wait(1250);
  face_(null);
  busy = false;
  b.x = b.y = b.vx = b.vy = b.turn = 0;
  place();
  ball.style.opacity = "";
  ball.classList.remove("away");
  thrown = false;
}
function fly(secs) {
  let t = 0, then = performance.now(), from = null;
  return new Promise((done) => {
    const frame = (now) => {
      const dt = Math.max(0, Math.min(0.03, (now - then) / 1000)), r = room();
      then = now;
      t += dt;
      if (t < secs) step(dt, r);
      else {      // and back to him in an arc
        from ||= [b.x, b.y];
        const k = Math.min(1, (t - secs) / (secs ? 0.42 : 0.16)), e = k * k * (3 - 2 * k);
        b.x = from[0] + (r.mouth[0] - from[0]) * e;
        b.y = from[1] + (r.mouth[1] - from[1]) * e - (secs ? Math.sin(k * Math.PI) * r.h.height * 0.16 : 0);
        if (k === 1) return place(), done();
      }
      place(); watch(r);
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
