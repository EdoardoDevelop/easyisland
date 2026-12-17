// The page script of the saved logins (logins.rs PAGE) tried in headless Edge,
// in its isolated world as in WebView2: suggestions, fill, what is captured.
//   node scripts/anteprima-password.mjs
import { spawn } from "node:child_process";
import { readFileSync, mkdtempSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";

const src = readFileSync("src-tauri/src/logins.rs", "utf8").replace(/\r\n/g, "\n");
const PAGE = src.match(/const PAGE: &str = r##"([\s\S]*?)"##;/)[1];
const form = (body) => `<!doctype html><meta charset=utf-8><body style="margin:40px">${body}`;
const pages = {
  "/login": form(`<form action="/dentro" method="get"><input name="q" type="hidden"><input id="u" name="user"><br><input id="p" name="pw" type="password"><button id="b">Accedi</button></form>`),
  "/spa": form(`<div><input id="u" placeholder="Utente"><input id="p" type="password"><button id="eye" type="button" aria-label="Mostra password" onclick="p.type='text'">o</button><button id="b" onclick="this.parentNode.remove()">Entra</button></div>`),
  "/uno": form(`<form action="/due"><input id="u" name="username" autocomplete="username"><button id="b">Avanti</button></form>`),
  "/due": form(`<form action="/dentro"><input id="p" name="pw" type="password"><button id="b">Accedi</button></form>`),
  "/cambio": form(`<form action="/dentro"><input id="old" type="password"><input id="p" type="password" autocomplete="new-password"><input id="p2" type="password" autocomplete="new-password"><button id="b">Cambia</button></form>`),
  "/news": form(`<form><input id="n" name="cognome"><input id="e" name="email" type="email"><input name="citta"></form>`),
  "/modale": form(`<dialog id="d"><form method="dialog"><input id="u" name="user"><input id="p" type="password"></form></dialog><script>d.showModal()</script>`),
  "/dentro": form("<h1>Dentro</h1>"),
};
const server = createServer((q, r) => { r.setHeader("content-type", "text/html"); if (q.url.startsWith("/spa")) r.setHeader("content-security-policy", "default-src 'self'; script-src 'unsafe-inline'; style-src 'self'; require-trusted-types-for 'script'"); r.end(pages[q.url.split("?")[0]] || "x"); });
await new Promise((ok) => server.listen(0, "127.0.0.1", ok));
const base = `http://127.0.0.1:${server.address().port}`;
const port = 9700 + Math.floor(Math.random() * 200);
const edge = spawn("C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe", ["--headless=new", `--remote-debugging-port=${port}`, `--user-data-dir=${mkdtempSync(join(tmpdir(), "ei-pw-"))}`, "--window-size=1000,800", "about:blank"], { stdio: "ignore" });
let targets;
for (let i = 0; i < 50; i++) { try { targets = await (await fetch(`http://127.0.0.1:${port}/json`)).json(); if (targets.some((x) => x.type === "page")) break; } catch {} await sleep(200); }
function sleep(ms) { return new Promise((r) => setTimeout(r, ms)); }
const ws = new WebSocket(targets.find((x) => x.type === "page").webSocketDebuggerUrl);
await new Promise((ok) => ws.addEventListener("open", ok));
let n = 0; const wait = new Map(); let got = [];
ws.addEventListener("message", (e) => {
  const m = JSON.parse(e.data);
  if (m.id) { wait.get(m.id)?.(m); wait.delete(m.id); }
  else if (m.method === "Runtime.bindingCalled") got.push({ ctx: m.params.executionContextId, ...JSON.parse(m.params.payload) });
});
const cdp = (method, params = {}) => new Promise((ok) => { const id = ++n; wait.set(id, ok); ws.send(JSON.stringify({ id, method, params })); });
const ev = async (expression, contextId) => { const r = await cdp("Runtime.evaluate", { expression, returnByValue: true, ...(contextId ? { contextId } : {}) }); return r.result?.exceptionDetails ? "ERR " + JSON.stringify(r.result.exceptionDetails.exception?.description) : r.result?.result?.value; };
// The same four calls as `install`.
await cdp("Runtime.enable"); await cdp("Page.enable");
await cdp("Runtime.addBinding", { name: "eiLogins", executionContextName: "easyisland-logins" });
await cdp("Page.addScriptToEvaluateOnNewDocument", { source: PAGE, worldName: "easyisland-logins", runImmediately: true });
await cdp("Emulation.setFocusEmulationEnabled", { enabled: true });
const go = async (p) => { await cdp("Page.navigate", { url: base + p }); await sleep(500); got = []; };
const click = async (x, y) => { for (const type of ["mousePressed", "mouseReleased"]) await cdp("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 }); await sleep(200); };
const at = (id) => ev(`(() => { const r = document.getElementById("${id}").getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2, r.bottom, r.left]; })()`);
const on = async (id) => { const p = await at(id); await click(p[0], p[1]); return p; };
const type = async (id, text) => { await on(id); await cdp("Input.insertText", { text }); await sleep(100); };
const key = async (k, code) => { for (const t of ["rawKeyDown", "keyUp"]) await cdp("Input.dispatchKeyEvent", { type: t, key: k, code: k, windowsVirtualKeyCode: code }); await sleep(150); };
const last = (t) => got.filter((m) => m.t === t).pop();
const LIST = `[{id:"a",user:"mario",name:""},{id:"b",user:"anna",name:"Studio Rossi"}]`;
const open = async (m) => { await ev(`__eiLogins.show(${LIST}, "Password salvate in EasyIsland")`, m.ctx); await sleep(400); };
let fails = 0;
const check = (what, ok, detail) => { console.log((ok ? "ok   " : "FAIL ") + what + (ok ? "" : "  → " + JSON.stringify(detail))); if (!ok) fails++; };

await go("/login");
check("la pagina non vede né il binding né lo script", (await ev(`typeof eiLogins + typeof __eiLogins`)) === "undefinedundefined");
let p = await on("u");
check("campo utente: chiede i suggerimenti", last("ask")?.origin === base, got);
await open(last("ask"));
check("elenco chiuso alla pagina", (await ev(`document.documentElement.lastElementChild.shadowRoot === null && !document.documentElement.outerHTML.includes("mario")`)) === true);
const shot = (await cdp("Page.captureScreenshot")).result.data;
(await import("node:fs")).writeFileSync(join(tmpdir(), "ei-password.png"), Buffer.from(shot, "base64"));
await ev(`document.documentElement.lastElementChild.click()`);
check("un clic finto della pagina non sceglie", !last("pick"), got);
await click(p[3] + 30, p[2] + 4 + 28 + 14);
check("clic vero sceglie la prima", last("pick")?.id === "a", got);
await ev(`__eiLogins.fill("mario", "Segreta1!")`, last("ask").ctx);
check("utente e password scritti", (await ev(`u.value + "/" + p.value`)) === "mario/Segreta1!");
got = [];
await on("b"); await sleep(400);
check("compilata da EasyIsland: non propone di salvarla", !last("typed"), got);
await go("/login"); await on("p"); await open(last("ask"));
await key("ArrowDown", 40); await key("ArrowDown", 40); await key("Enter", 13);
check("frecce e Invio scelgono la seconda, senza inviare", last("pick")?.id === "b" && (await ev("location.pathname")) === "/login", got);
await go("/login"); await on("u"); await open(last("ask")); await key("Escape", 27);
check("Esc chiude", (await ev(`document.documentElement.children.length`)) === 2);
await go("/login"); await type("u", "luca"); await type("p", "Nuova9!"); await on("b");
check("scritta a mano: utente e password all'invio", last("typed")?.user === "luca" && last("typed")?.password === "Nuova9!", got);
await go("/login"); await ev(`p.value = "X1"; u.value = "y"`); await on("b");
check("scritta da uno script: mai", !last("typed"), got);
await go("/spa"); await type("u", "a"); await type("p", "Spa1"); await on("eye");
check("l'occhio non è un invio", !last("typed"), got);
check("password mostrata dall'occhio: ancora lì", (await ev("p.type")) === "text");
await on("b");
check("pagina senza modulo, con CSP e Trusted Types", last("typed")?.password === "Spa1" && last("typed")?.user === "a", got);
check("dopo l'accesso il campo non c'è più", (await ev("__eiLogins.still()", last("typed").ctx)) === false);
await go("/spa"); await on("u"); await open(last("ask"));
check("elenco anche con CSP stretta", (await ev(`document.documentElement.lastElementChild.getBoundingClientRect().height`)) > 60);
await go("/uno"); await on("u"); check("solo utente: chiede", !!last("ask"), got);
await type("u", "gino"); await on("b");
check("solo utente: ricordato per la pagina dopo", got.some((m) => m.t === "user" && m.user === "gino"), got);
await sleep(300); got = []; await type("p", "Due2"); await on("b");
check("password sulla seconda pagina", last("typed")?.password === "Due2", got);
await go("/cambio"); await on("p"); check("password nuova: nessun suggerimento", !last("ask"), got);
await type("old", "Vecchia1"); await type("p", "Nuova2"); await type("p2", "Nuova2"); await on("b");
check("cambio password: quella nuova", last("typed")?.password === "Nuova2", got);
await go("/news"); await on("n"); await on("e"); check("modulo senza accesso: niente", !got.length, got);
await go("/modale"); p = await on("u"); await open(last("ask")); await click(p[3] + 30, p[2] + 4 + 28 + 14);
check("dentro una finestra modale", last("pick")?.id === "a", got);

ws.close(); edge.kill(); server.close();
console.log(fails ? `${fails} prove fallite` : "tutte le prove ok");
process.exit(fails ? 1 : 0);
