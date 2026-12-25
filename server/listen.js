// node server/listen.js minutes : listens on the live line like a copy of Levi would, and prints what it's told
import W from "ws";
const w = new W("wss://levi.samschneider.dev/ws");
w.on("open", () => console.log("connected")); w.on("message", (m) => console.log("told:", String(m))); w.on("close", (c) => { console.log("closed", c); process.exit(); }); w.on("error", (e) => console.log(e.message));
setTimeout(() => process.exit(), 6e4 * (process.argv[2] || 1));
