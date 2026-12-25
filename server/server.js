// levi.samschneider.dev: the page, the downloads, and a line to every running Levi.
//   node server.js            run it
//   node server.js --setup NAME   print a one-time link for choosing the /sam password; NAME is who signs in
// PORT, SITE (the page), FILES (Levi.exe, Levi.dmg), DATA (the password hash, kept private)
import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import crypto from "node:crypto";
import { fileURLToPath } from "node:url";
import { pipeline } from "node:stream/promises";
import { WebSocketServer } from "ws";
import * as pics from "./pics.js";

const here = path.dirname(fileURLToPath(import.meta.url));
const env = (k, d) => process.env[k] || path.resolve(here, d);
const PORT = +(process.env.PORT || 3219), SITE = env("SITE", "../site"), FILES = env("FILES", "../dist"), DATA = env("DATA", "../art/out/server");
const HOST = process.env.HOST_NAME || "levi.samschneider.dev";
const LOCAL = process.env.LOCAL === "1"; // trying it out over plain http
const AUTH = path.join(DATA, "auth.json");
const ANIMALS = ["", "bunny", "squirrel", "mouse", "raccoon", "skunk", "fox", "deer", "snake", "frog", "duck", "turkey"];
const DOES = ["photo", "zoom", "bark", "come", "nap", "roll"];

const sha = (s) => crypto.createHash("sha256").update(s).digest("hex");
const same = (a, b) => a.length === b.length && crypto.timingSafeEqual(Buffer.from(a), Buffer.from(b));
const scrypt = (p, salt) => new Promise((ok, no) => crypto.scrypt(p.normalize("NFKC"), salt, 32, { N: 1 << 16, r: 8, p: 1, maxmem: 1 << 27 }, (e, k) => (e ? no(e) : ok(k.toString("hex")))));
const auth = () => { try { return JSON.parse(fs.readFileSync(AUTH, "utf8")); } catch { return {}; } };
function keepAuth(a) {
  fs.mkdirSync(DATA, { recursive: true, mode: 0o700 });
  fs.writeFileSync(AUTH + ".new", JSON.stringify(a), { mode: 0o600 });
  fs.renameSync(AUTH + ".new", AUTH);
}

if (process.argv.includes("--setup")) {
  const token = crypto.randomBytes(24).toString("base64url");
  const user = process.argv[process.argv.indexOf("--setup") + 1] || auth().user;
  if (!user) { console.error("Who signs in? --setup NAME"); process.exit(1); }
  keepAuth({ ...auth(), nextUser: user, setup: sha(token), until: Date.now() + 3 * 864e5 });
  console.log(`${LOCAL ? `http://localhost:${PORT}` : `https://${HOST}`}/sam#${token}`);
  process.exit(0);
}

// ---- files
const TYPES = { ".html": "text/html; charset=utf-8", ".css": "text/css; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".webp": "image/webp", ".png": "image/png", ".jpg": "image/jpeg", ".woff2": "font/woff2", ".bin": "application/octet-stream" };
const files = new Map();
(function walk(d, at) {
  for (const f of fs.readdirSync(d, { withFileTypes: true })) {
    if (f.name.startsWith(".")) continue;
    if (f.isDirectory()) walk(path.join(d, f.name), `${at}${f.name}/`);
    else if (TYPES[path.extname(f.name)]) {
      const body = fs.readFileSync(path.join(d, f.name));
      files.set(at + f.name, { body, type: TYPES[path.extname(f.name)], tag: `"${sha(body).slice(0, 20)}"` });
    }
  }
})(SITE, "/");
files.set("/", files.get("/index.html"));
const sam = fs.readFileSync(path.join(here, "sam.html"));

const SAFE = { "X-Content-Type-Options": "nosniff", "Referrer-Policy": "same-origin", "X-Frame-Options": "DENY", "Strict-Transport-Security": "max-age=31536000" };
function send(res, code, body = "", head = {}) {
  res.writeHead(code, { ...SAFE, "Content-Type": "text/plain; charset=utf-8", "Content-Length": Buffer.byteLength(body), ...head });
  res.end(res.req.method === "HEAD" ? undefined : body);
}
const json = (res, code, v, head) => send(res, code, JSON.stringify(v), { "Content-Type": "application/json", "Cache-Control": "no-store", ...head });

// ---- releases: FILES/current.json says which build is out, FILES/<build>/ holds its files
const PARTS = ["Levi.exe", "Levi.dmg", "Levi.tar.gz"];
let current = null;
try { current = JSON.parse(fs.readFileSync(path.join(FILES, "current.json"), "utf8")); } catch {}
const out = (name) => (current ? path.join(FILES, String(current.build), name) : path.join(FILES, name));

// Who may publish: a GitHub Actions run of this repository's release branch, and nobody else. GitHub vouches for
// it with a short-lived signed note, so there's no password to keep anywhere.
const REPO = "Beasleydog/levi", REF = "refs/heads/release", FLOW = `${REPO}/.github/workflows/release.yml@${REF}`;
const GITHUB = "https://token.actions.githubusercontent.com";
let keys = { at: 0, all: [] };
async function vouched(req) {
  const t = /^Bearer ([\w-]+)\.([\w-]+)\.([\w-]+)$/.exec(req.headers.authorization || "");
  if (!t) return null;
  const part = (s) => JSON.parse(Buffer.from(s, "base64url").toString("utf8"));
  const head = part(t[1]), c = part(t[2]), now = Date.now() / 1000;
  if (head.alg !== "RS256") return null;
  if (!keys.all.some((k) => k.kid === head.kid) && Date.now() - keys.at > 30e3) {
    keys.at = Date.now();
    keys.all = LOCAL ? JSON.parse(fs.readFileSync(process.env.TEST_KEYS, "utf8")).keys : (await (await fetch(`${GITHUB}/.well-known/jwks`, { signal: AbortSignal.timeout(8000) })).json()).keys;
  }
  const k = keys.all.find((k) => k.kid === head.kid && k.kty === "RSA");
  if (!k || !crypto.verify("RSA-SHA256", Buffer.from(`${t[1]}.${t[2]}`), crypto.createPublicKey({ key: k, format: "jwk" }), Buffer.from(t[3], "base64url"))) return null;
  const good = c.iss === GITHUB && c.aud === `https://${HOST}` && c.exp > now && (c.nbf || 0) < now + 60 && c.repository === REPO && c.ref === REF && c.workflow_ref === FLOW;
  return good ? c : null;
}
async function release(req, res, url) {
  const c = await vouched(req).catch(() => null);
  if (!c) return json(res, 403, { why: "Only this repository's release run can publish." });
  // the build number is the run's own number: nobody types it
  const n = +c.run_number, name = url.slice("/release/".length), room = path.join(FILES, String(n));
  if (!Number.isSafeInteger(n) || n < 1 || (current && n <= current.build)) return json(res, 409, { why: `Build ${current?.build} is already out.` });
  if (req.method === "PUT" && PARTS.includes(name)) {
    fs.mkdirSync(room, { recursive: true });
    let size = 0;
    const at = path.join(room, name + ".part");
    await pipeline(req, async function* (s) { for await (const b of s) { size += b.length; if (size > 200 << 20) throw new Error("too big"); yield b; } }, fs.createWriteStream(at));
    fs.renameSync(at, path.join(room, name));
    return json(res, 200, { size });
  }
  if (req.method === "POST" && name === "go") {
    const b = await read(req), made = {};
    for (const p of PARTS) {
      let f;
      try { f = fs.readFileSync(path.join(room, p)); } catch { return json(res, 400, { why: `${p} is missing.` }); }
      made[p] = { size: f.length, sha256: sha(f) };
      if (!f.length || b[p] !== made[p].sha256) return json(res, 400, { why: `${p} didn't arrive in one piece.` });
    }
    const next = { build: n, at: Date.now(), commit: String(c.sha || "").slice(0, 40), files: made };
    fs.writeFileSync(path.join(FILES, "current.json.new"), JSON.stringify(next));
    fs.renameSync(path.join(FILES, "current.json.new"), path.join(FILES, "current.json"));
    current = next;
    // keep the last three
    const old = fs.readdirSync(FILES).filter((d) => /^\d+$/.test(d)).map(Number).sort((a, b) => b - a).slice(3);
    for (const d of old) fs.rmSync(path.join(FILES, String(d)), { recursive: true, force: true });
    for (const w of line.clients) if (w.readyState === 1) w.send('{"do":"update"}');
    console.log(`build ${n} is out`);
    return json(res, 200, { build: n, told: line.clients.size });
  }
  return json(res, 404, { why: "Nothing here" });
}

function download(req, res, name, f = out(name)) {
  fs.stat(f, (e, s) => {
    if (e) return send(res, 404, "That download isn't ready yet.");
    const head = { ...SAFE, "Content-Type": "application/octet-stream", "Content-Disposition": `attachment; filename="${name}"`, "Accept-Ranges": "bytes", "Cache-Control": "no-cache", "Last-Modified": s.mtime.toUTCString() };
    const m = /^bytes=(\d+)-(\d*)$/.exec(req.headers.range || "");
    let [a, b] = m ? [+m[1], Math.min(m[2] ? +m[2] : s.size - 1, s.size - 1)] : [0, s.size - 1];
    if (m && a > b) return send(res, 416, "", { "Content-Range": `bytes */${s.size}` });
    res.writeHead(m ? 206 : 200, { ...head, "Content-Length": b - a + 1, ...(m && { "Content-Range": `bytes ${a}-${b}/${s.size}` }) });
    if (req.method === "HEAD") return res.end();
    const r = fs.createReadStream(f, { start: a, end: b });
    r.on("error", () => res.destroy());
    res.on("close", () => r.destroy());
    r.pipe(res);
  });
}

// ---- signing in
const sessions = new Map(), misses = new Map();
const WEEK = 7 * 864e5;
const who = (req) => (LOCAL ? "" : String(req.headers["x-forwarded-for"] || "").split(",").pop().trim()) || req.socket.remoteAddress || "?";
function signedIn(req) {
  const t = /(?:^|;\s*)sam=([\w-]{43})(?:;|$)/.exec(req.headers.cookie || "")?.[1];
  const until = t && sessions.get(sha(t));
  return until > Date.now() ? sha(t) : null;
}
function letIn(res) {
  const t = crypto.randomBytes(32).toString("base64url");
  sessions.set(sha(t), Date.now() + WEEK);
  json(res, 200, { ok: true }, { "Set-Cookie": `sam=${t}; Path=/sam; Max-Age=${WEEK / 1000}; HttpOnly; SameSite=Strict${LOCAL ? "" : "; Secure"}` });
}
// ten wrong goes from one place, or sixty from everywhere, and it stops listening for a while
const tooMany = (ip) => (misses.get(ip) || 0) >= 10 || (misses.get("all") || 0) >= 60;
const miss = (ip) => { for (const k of [ip, "all"]) misses.set(k, (misses.get(k) || 0) + 1); };
setInterval(() => { misses.clear(); for (const [k, t] of sessions) if (t < Date.now()) sessions.delete(k); }, 15 * 60e3).unref();

const read = (req) => new Promise((ok, no) => {
  let b = "";
  req.setEncoding("utf8");
  req.on("data", (d) => { b += d; if (b.length > 2000) { no(new Error("too long")); req.destroy(); } });
  req.on("end", () => { try { const v = JSON.parse(b || "{}"); ok(v && typeof v === "object" ? v : {}); } catch (e) { no(e); } });
  req.on("error", no);
});

const shelf = pics.shelf(path.join(DATA, "pics"));
const sent = [];
async function admin(req, res, url) {
  if (url === "/sam" && (req.method === "GET" || req.method === "HEAD")) {
    return send(res, 200, sam, { "Content-Type": TYPES[".html"], "Cache-Control": "no-store", "X-Robots-Tag": "noindex", "Content-Security-Policy": "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src 'self' blob:; font-src 'self'; connect-src 'self'; form-action 'none'; base-uri 'none'; frame-ancestors 'none'" });
  }
  const me = signedIn(req);
  if (url === "/sam/who" && req.method === "POST" && !tooMany(who(req))) {
    // the setup page shows whose password it's choosing, to whoever holds the link
    const a = auth(), b = await read(req), good = a.setup && a.until > Date.now() && same(sha(String(b.token || "")), a.setup);
    if (!good) miss(who(req));
    return json(res, good ? 200 : 403, good ? { user: a.nextUser } : { why: "This link has been used or has run out." });
  }
  if (url === "/sam/state" && req.method === "GET") {
    const a = auth();
    return json(res, 200, me ? { in: true, count: line.clients.size, sent, build: current && { n: current.build, at: current.at } } : { in: false, set: !!a.hash });
  }
  if (req.method !== "POST") return send(res, 405, "No");
  // only the page itself may ask
  const from = req.headers.origin;
  if (from !== (LOCAL ? `http://${req.headers.host}` : `https://${HOST}`)) return json(res, 403, { why: "Not from here" });
  if (url === "/sam/upload" || url === "/sam/link") {
    if (!me) { req.resume(); return json(res, 401, { why: "Sign in first." }); }
    // the page has already redrawn it, which leaves out where it was taken and anything else hidden in the file
    try {
      const p = shelf.keep(await pics.body(req), url === "/sam/link" ? "link" : "up");
      return json(res, 200, { id: p.id, url: `${LOCAL ? `http://${req.headers.host}` : `https://${HOST}`}/pic/${p.file}` });
    } catch (e) { return json(res, 400, { why: e.why || "That didn't work." }); }
  }
  const b = await read(req);
  if (url === "/sam/in" || url === "/sam/setup") {
    const ip = who(req), a = auth(), pass = typeof b.password === "string" ? b.password.slice(0, 200) : "";
    if (tooMany(ip)) return json(res, 429, { why: "Too many tries. Wait 15 minutes." });
    if (url === "/sam/setup") {
      if (!a.setup || a.until < Date.now() || !same(sha(String(b.token || "")), a.setup)) { miss(ip); return json(res, 403, { why: "This link has been used or has run out." }); }
      if (pass.length < 10) return json(res, 400, { why: "Use at least 10 characters." });
      const salt = crypto.randomBytes(16).toString("hex");
      const hash = await scrypt(pass, salt);
      if (auth().setup !== a.setup) return json(res, 403, { why: "This link has been used or has run out." });
      keepAuth({ user: a.nextUser, salt, hash });
      sessions.clear();
      return letIn(res);
    }
    miss(ip); // counted first, so guesses can't race each other
    // both are always worked out, so a wrong name takes as long as a wrong password and says the same
    const name = typeof b.user === "string" ? b.user.trim().toLowerCase().slice(0, 100) : "";
    const right = [a.hash && same(await scrypt(pass, a.salt || ""), a.hash), a.user && same(sha(name), sha(a.user.toLowerCase()))];
    if (!right.every(Boolean)) return json(res, 403, { why: "Wrong username or password." });
    misses.delete(ip);
    return letIn(res);
  }
  if (!me) return json(res, 401, { why: "Sign in first." });
  if (url === "/sam/out") {
    sessions.delete(me);
    return json(res, 200, { ok: true }, { "Set-Cookie": "sam=; Path=/sam; Max-Age=0" });
  }
  if (url === "/sam/fetch") {
    try {
      const p = await pics.pull(String(b.url || "").trim(), LOCAL && process.env.TEST_PICS);
      return send(res, 200, p.b, { "Content-Type": p.t, "Cache-Control": "no-store" });
    } catch (e) { return json(res, 400, { why: e.why || "Couldn't get that picture." }); }
  }
  if (url === "/sam/do") {
    const what = typeof b.what === "string" ? b.what : "";
    if (!(b.do === "animal" ? ANIMALS.includes(what) : b.do === "image" ? shelf.find(what) : DOES.includes(b.do))) return json(res, 400, { why: "He doesn't do that." });
    if (sent[0] && Date.now() - sent[0].at < 3000) return json(res, 429, { why: "Give them a second." });
    // "anything" is picked here, so everybody gets the same one
    const pick = b.do === "animal" ? what || ANIMALS[1 + crypto.randomInt(ANIMALS.length - 1)] : b.do === "image" ? what : "";
    const m = JSON.stringify({ do: b.do, what: pick });
    let n = 0;
    for (const c of line.clients) if (c.readyState === 1) { c.send(m); n++; }
    sent.unshift({ do: b.do, what: pick, n, at: Date.now() });
    sent.length = Math.min(sent.length, 12);
    return json(res, 200, { ok: true, n, what: pick });
  }
  return send(res, 404, "Nothing here");
}

const server = http.createServer(async (req, res) => {
  try {
    const url = decodeURIComponent(req.url.split("?")[0]);
    if (url === "/sam/") return send(res, 301, "", { Location: "/sam" });
    if (url === "/sam" || url.startsWith("/sam/")) return await admin(req, res, url);
    if (url.startsWith("/release/")) return await release(req, res, url);
    if (req.method !== "GET" && req.method !== "HEAD") return send(res, 405, "No");
    if (url === "/update.json") return json(res, current ? 200 : 404, current ? { build: current.build, files: current.files } : {});
    const g = /^\/get\/(\d{1,9})\/(Levi\.exe|Levi\.tar\.gz)$/.exec(url);
    if (g) return download(req, res, g[2], path.join(FILES, g[1], g[2]));
    const pic = /^\/pic\/([0-9a-f]{32})(?:\.(?:png|jpg))?$/.exec(url);
    if (pic) {
      const f = shelf.find(pic[1]);
      if (!f) return send(res, 404, "Nothing here");
      return send(res, 200, fs.readFileSync(f), { "Content-Type": f.endsWith("png") ? "image/png" : "image/jpeg", "Cache-Control": "public, max-age=86400", "X-Robots-Tag": "noindex" });
    }
    if (url === "/health") return send(res, 200, "ok");
    if (url === "/Levi.exe" || url === "/Levi.dmg") return download(req, res, url.slice(1));
    const f = files.get(url);
    if (!f) return send(res, 404, "Nothing here");
    const head = { "Content-Type": f.type, ETag: f.tag, "Cache-Control": /html|css|javascript/.test(f.type) ? "no-cache" : "public, max-age=86400" };
    if (req.headers["if-none-match"] === f.tag) { res.writeHead(304, head); return res.end(); }
    send(res, 200, f.body, head);
  } catch (e) {
    if (!res.headersSent) send(res, 400, "No"); else res.destroy();
  }
});

// ---- every running Levi. They only listen: anything one says is ignored
const line = new WebSocketServer({ noServer: true, maxPayload: 256, perMessageDeflate: false });
const per = new Map();
server.on("upgrade", (req, sock, head) => {
  sock.on("error", () => {});
  const ip = who(req);
  if (req.url !== "/ws" || req.headers.origin || line.clients.size >= 20000 || (per.get(ip) || 0) >= 60) return sock.end("HTTP/1.1 403 Forbidden\r\nConnection: close\r\n\r\n");
  line.handleUpgrade(req, sock, head, (c) => {
    per.set(ip, (per.get(ip) || 0) + 1);
    c.alive = true;
    c.on("pong", () => (c.alive = true));
    c.on("error", () => {});
    c.on("close", () => { const n = per.get(ip) - 1; n > 0 ? per.set(ip, n) : per.delete(ip); });
  });
});
setInterval(() => line.clients.forEach((c) => { if (!c.alive) return c.terminate(); c.alive = false; c.ping(); }), 45e3).unref();

server.listen(PORT, "127.0.0.1", () => console.log(`Levi's on ${PORT}`));
for (const s of ["SIGTERM", "SIGINT"]) process.on(s, () => { line.clients.forEach((c) => c.close(1001)); server.close(); setTimeout(() => process.exit(0), 300); });
