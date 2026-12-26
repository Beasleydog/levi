// levi.samschneider.dev: the page, the downloads and the updates.
// PORT, SITE (the page), FILES (Levi.exe, Levi.dmg)
import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import crypto from "node:crypto";
import { fileURLToPath } from "node:url";
import { pipeline } from "node:stream/promises";

const here = path.dirname(fileURLToPath(import.meta.url));
const env = (k, d) => process.env[k] || path.resolve(here, d);
const PORT = +(process.env.PORT || 3219), SITE = env("SITE", "../site"), FILES = env("FILES", "../dist");
const HOST = process.env.HOST_NAME || "levi.samschneider.dev";
const LOCAL = process.env.LOCAL === "1"; // trying it out over plain http

const sha = (s) => crypto.createHash("sha256").update(s).digest("hex");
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
    console.log(`build ${n} is out`);
    return json(res, 200, { build: n });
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

const read = (req) => new Promise((ok, no) => {
  let b = "";
  req.setEncoding("utf8");
  req.on("data", (d) => { b += d; if (b.length > 2000) { no(new Error("too long")); req.destroy(); } });
  req.on("end", () => { try { const v = JSON.parse(b || "{}"); ok(v && typeof v === "object" ? v : {}); } catch (e) { no(e); } });
  req.on("error", no);
});

const server = http.createServer(async (req, res) => {
  try {
    const url = decodeURIComponent(req.url.split("?")[0]);
    if (url.startsWith("/release/")) return await release(req, res, url);
    if (req.method !== "GET" && req.method !== "HEAD") return send(res, 405, "No");
    if (url === "/update.json") return json(res, current ? 200 : 404, current ? { build: current.build, files: current.files } : {});
    const g = /^\/get\/(\d{1,9})\/(Levi\.exe|Levi\.tar\.gz)$/.exec(url);
    if (g) return download(req, res, g[2], path.join(FILES, g[1], g[2]));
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

server.listen(PORT, "127.0.0.1", () => console.log(`Levi's on ${PORT}`));
for (const s of ["SIGTERM", "SIGINT"]) process.on(s, () => { server.close(); setTimeout(() => process.exit(0), 300); });
