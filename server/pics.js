// Pictures for everybody's Levi to drag in. They're kept here under names nobody could guess, and a picture from
// somewhere else on the internet is fetched by this server, so nobody's computer ever visits that site.
import fs from "node:fs";
import path from "node:path";
import net from "node:net";
import dns from "node:dns";
import http from "node:http";
import https from "node:https";
import crypto from "node:crypto";

export const MOST = 6 << 20; // what a Levi will take
const FETCH = 25 << 20;
const oops = (why) => Object.assign(new Error(why), { why });

// what the bytes say they are, whatever anybody claims
export function kind(b) {
  const at = (i, s) => b.subarray(i, i + s.length).equals(Buffer.from(s, "latin1"));
  if (at(0, "\x89PNG\r\n\x1a\n")) return "image/png";
  if (at(0, "\xff\xd8\xff")) return "image/jpeg";
  if (at(0, "GIF8")) return "image/gif";
  if (at(0, "RIFF") && at(8, "WEBP")) return "image/webp";
  if (at(4, "ftypavif") || at(4, "ftypavis")) return "image/avif";
  if (at(0, "BM")) return "image/bmp";
  return null;
}

// ---- the shelf: uploads stay (the newest 300), copies of links make room sooner
export function shelf(dir) {
  const rooms = { up: [path.join(dir, "up"), 300], link: [path.join(dir, "link"), 40] };
  for (const [d] of Object.values(rooms)) fs.mkdirSync(d, { recursive: true, mode: 0o700 });
  const find = (id) => {
    if (!/^[0-9a-f]{32}$/.test(id)) return null;
    for (const [d] of Object.values(rooms)) for (const x of ["png", "jpg"]) { const f = path.join(d, `${id}.${x}`); if (fs.existsSync(f)) return f; }
    return null;
  };
  const keep = (b, room) => {
    const t = kind(b);
    if (t !== "image/png" && t !== "image/jpeg") throw oops("That isn't a picture.");
    const [d, most] = rooms[room], id = crypto.randomBytes(16).toString("hex"), f = `${id}.${t === "image/png" ? "png" : "jpg"}`;
    fs.writeFileSync(path.join(d, f + ".new"), b, { mode: 0o600 });
    fs.renameSync(path.join(d, f + ".new"), path.join(d, f));
    const old = fs.readdirSync(d).map((n) => [fs.statSync(path.join(d, n)).mtimeMs, n]).sort((a, b) => b[0] - a[0]).slice(most);
    for (const [, n] of old) fs.rmSync(path.join(d, n), { force: true });
    return { id, file: f };
  };
  return { find, keep };
}

export function body(req, most = MOST) {
  return new Promise((ok, no) => {
    const all = []; let n = 0;
    req.on("data", (d) => { n += d.length; if (n > most) { no(oops("That picture's too big.")); req.destroy(); } else all.push(d); });
    req.on("end", () => ok(Buffer.concat(all)));
    req.on("error", no);
  });
}

// ---- fetching a link. Only the open internet: never this machine, its neighbours or the cloud's own addresses
const shut = new net.BlockList();
for (const [a, n] of [["0.0.0.0", 8], ["10.0.0.0", 8], ["100.64.0.0", 10], ["127.0.0.0", 8], ["169.254.0.0", 16], ["172.16.0.0", 12], ["192.0.0.0", 24], ["192.0.2.0", 24], ["192.88.99.0", 24], ["192.168.0.0", 16], ["198.18.0.0", 15], ["198.51.100.0", 24], ["203.0.113.0", 24], ["224.0.0.0", 3]]) shut.addSubnet(a, n, "ipv4");
for (const [a, n] of [["2001::", 23], ["2001:db8::", 32], ["2002::", 16], ["3fff::", 20]]) shut.addSubnet(a, n, "ipv6");
const open6 = new net.BlockList();
open6.addSubnet("2000::", 3, "ipv6");
export function isOpen(ip) {
  const v = net.isIP(ip);
  return v === 4 ? !shut.check(ip, "ipv4") : v === 6 ? open6.check(ip, "ipv6") && !shut.check(ip, "ipv6") : false;
}
// the address that was checked is the one that's used, so a name can't change its mind in between
function lookup(host, opts, done) {
  dns.lookup(host, { ...opts, all: true }, (e, all) => {
    if (e) return done(e);
    if (!all.length || !all.every((a) => isOpen(a.address))) return done(oops("That link goes somewhere private."));
    opts.all ? done(null, all) : done(null, all[0].address, all[0].family);
  });
}
// `near` is for trying it out: one host:port on this computer that's allowed
export async function pull(link, near, hops = 4) {
  let u;
  try { u = new URL(link); } catch { throw oops("That doesn't look like a link."); }
  const local = near && u.host === near, host = u.hostname.replace(/^\[|\]$/g, "");
  if (!local) {
    if (!/^https?:$/.test(u.protocol) || u.port || u.username || u.password) throw oops("Use an ordinary https link.");
    if (net.isIP(host) && !isOpen(host)) throw oops("That link goes somewhere private.");
  }
  const r = await new Promise((ok, no) => {
    const q = (u.protocol === "https:" ? https : http).get(u, { ...(!local && { lookup }), agent: false, signal: AbortSignal.timeout(20e3), headers: { "User-Agent": "Mozilla/5.0 (compatible; picture-fetch/1.0)", Accept: "image/png,image/jpeg,image/webp,image/gif,image/*;q=0.8" } }, ok);
    q.on("error", (e) => no(e.why ? e : oops(e.name === "AbortError" || e.name === "TimeoutError" ? "That site took too long." : "Couldn't reach that site.")));
  });
  if (r.statusCode >= 300 && r.statusCode < 400 && r.headers.location) {
    r.destroy();
    if (!hops) throw oops("That link goes round in circles.");
    let next;
    try { next = new URL(r.headers.location, u).href; } catch { throw oops("That link leads nowhere."); }
    return pull(next, near, hops - 1);
  }
  if (r.statusCode !== 200) { r.destroy(); throw oops(`That site said no (${r.statusCode}). Save the picture and upload it instead.`); }
  const b = await body(r, FETCH).catch((e) => { throw e.why ? e : oops("The picture didn't arrive in one piece."); });
  const t = kind(b);
  if (!t) throw oops("That link is a page, not a picture. Right-click the picture and choose Copy image address.");
  return { b, t };
}
