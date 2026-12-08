// Re-shoots the README screenshots from the browser preview, driving Microsoft
// Edge (already on every Windows PC) headless over the DevTools protocol — no
// dependencies, Node's own WebSocket. Needs the dev server:
//
//   npm run dev                        (in another terminal)
//   node scripts/screenshots.mjs       (all)  ·  node scripts/screenshots.mjs chat
//
// Island scenes are staged by dev/scenes.ts, which sets the page title to
// "scene ready" once the island has settled; the shot is clipped to the island,
// on a transparent background, at 2× for sharp images.

import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

/**
 * Edge's profile folder. Edge's child processes outlive edge.kill() for a
 * moment and keep it locked: retry, and sweep the ones earlier runs left
 * behind (they piled up to tens of GB in %TEMP%).
 */
function removeProfile(dir) {
  try { rmSync(dir, { recursive: true, force: true, maxRetries: 10, retryDelay: 500 }); } catch { /* the next run sweeps it */ }
}
for (const name of (() => { try { return readdirSync(tmpdir()); } catch { return []; } })()) {
  if (!name.startsWith("easyisland-shot-")) continue;
  const dir = join(tmpdir(), name);
  try { if (Date.now() - statSync(dir).mtimeMs > 3600_000) removeProfile(dir); } catch { /* gone already */ }
}


const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const BASE = process.env.PREVIEW_URL ?? "http://127.0.0.1:1420";
const PORT = 9333;
// SHOT_DIR=… saves elsewhere (trying a change without touching the README's
// images); SHOT_QUERY=ui=classic adds to every page's query.
const OUT = process.env.SHOT_DIR ?? join(ROOT, "screenshots");
// Italian unless asked: headless Edge reports English, and the page follows it.
const QUERY = process.env.SHOT_QUERY ?? "lang=it";

// The integrations a typical setup shows as pills next to the card.
const PILLS = "integration_network,integration_weather,integration_zammad,integration_media,integration_clipboard,integration_3cx";

const SHOTS = {
  greeting: { url: "/?scene=greeting" },
  compact: { url: `/?scene=compact&hoverStyle=bar&revealDuration=0&activeIntegrations=${PILLS}` },
  overview: { win: true, url: `/?scene=overview&activeIntegrations=${PILLS}` },
  approval: { win: true, url: "/?scene=approval" },
  chat: { win: true, url: "/?scene=chat" },
  "chat-history": { win: true, url: "/?scene=chat&history" },
  agenti: { win: true, url: "/?scene=agenti" },
  compiti: { win: true, url: "/?scene=compiti" },
  custom: { win: true, url: "/?scene=custom" },
  "custom-dati": { win: true, url: "/?scene=custom&dati" },
  "compiti-ask": { win: true, url: "/?scene=compiti&ask" },
  "compiti-proposte": { win: true, url: "/?scene=compiti&proposte" },
  recap: { win: true, url: "/?scene=recap" },
  drop: { url: "/?scene=drop" },
  actions: { win: true, url: "/?scene=actions&activeIntegrations=" },
  threecx: { win: true, url: `/?scene=threecx&activeIntegrations=${PILLS}` },
  clipboard: { win: true, url: `/?scene=clipboard&activeIntegrations=${PILLS}` },
  media: { win: true, url: `/?scene=media&activeIntegrations=${PILLS}` },
  network: { win: true, url: `/?scene=network&activeIntegrations=${PILLS}` },
  meteo: { win: true, url: `/?scene=meteo&sky=sun-cloud&activeIntegrations=${PILLS}` },
  files: { win: true, url: `/?scene=files&activeIntegrations=${PILLS}` },
  "strip-approval": { url: "/?scene=strip&strip=approval" },
  "strip-call": { url: "/?scene=strip&strip=call&activeIntegrations=integration_3cx" },
  rewrite: { win: true, url: "/?scene=rewrite" },
  "moment-download": { url: `/?scene=moment&moment=download&activeIntegrations=${PILLS}` },
  "moment-error": { url: `/?scene=moment&moment=port&activeIntegrations=${PILLS}` },
  "moment-card": { url: `/?scene=moment&moment=card&activeIntegrations=${PILLS}` },
  daily: { win: true, url: `/?scene=daily&activeIntegrations=${PILLS}` },
  // RDM with Devolutions Cloud: a customer tied to its folder (dev/scenes.ts `rdm&tied`).
  // The search field finding the cloud (folders and entries) and a 3CX contact (dev/scenes.ts `search`).
  "search-ovunque": { win: true, url: `/?scene=search&q=rossi&activeIntegrations=integration_rdm,integration_3cx,${PILLS}` },
  "rdm-cloud": { win: true, url: `/?scene=rdm&tied&activeIntegrations=integration_rdm,${PILLS}` },
  // An entry picked: its pane with user and the password shown with the eye.
  "rdm-cloud-voce": { win: true, url: `/?scene=rdm&tied&activeIntegrations=integration_rdm,${PILLS}`,
    then: `const wait = (ms) => new Promise((r) => setTimeout(r, ms));
      await wait(900);
      [...document.querySelectorAll(".dvc-folder")].find((x) => x.textContent.includes("COMUNALE"))?.click();
      await wait(300);
      [...document.querySelectorAll(".dvc-entry .rdm-row")].find((x) => x.textContent.includes("NAS"))?.click();
      await wait(400);
      document.querySelector(".dvc-pane .dvc-eye")?.click();
      await wait(400);` },
  // A password list's rows, then «+ Lista password» with its preview.
  "rdm-cloud-lista": { win: true, url: `/?scene=rdm&tied&activeIntegrations=integration_rdm,${PILLS}`,
    then: `const wait = (ms) => new Promise((r) => setTimeout(r, ms));
      await wait(900);
      [...document.querySelectorAll(".dvc-folder")].find((x) => x.textContent.includes("COMUNALE"))?.click();
      await wait(300);
      [...document.querySelectorAll(".dvc-entry .rdm-row")].find((x) => x.textContent.includes("Lista Password"))?.click();
      await wait(500);
      [...document.querySelectorAll(".dvc-view .link-btn")].find((x) => x.textContent.includes("Lista password"))?.click();
      await wait(200);
      [...document.querySelectorAll(".dvc-form .teams-btn")].find((x) => x.textContent.includes("Anteprima"))?.click();
      await wait(600);` },
  // The Zammad card: the tickets, and one open with its messages (dev/scenes.ts `zammad`).
  zammad: { win: true, url: `/?scene=zammad&activeIntegrations=${PILLS}` },
  "zammad-ticket": { win: true, url: `/?scene=zammad&email&activeIntegrations=${PILLS}` },
  "zammad-consiglio": { win: true, url: `/?scene=zammad&open&consiglio&activeIntegrations=${PILLS}` },
  // Every character but the cube, without the island (dev/characters.html).
  characters: { url: "/dev/characters.html" },
  // Whole windows, not an island.
  settings: { url: "/settings.html?page=aspetto", page: { w: 980, h: 720 } },
  "settings-integrations": { url: "/settings.html?page=integrazioni", page: { w: 980, h: 720 } },
  // The flows window (src/flows/), on a ready-made template.
  "settings-automations": { url: "/flussi.html", page: { w: 1180, h: 760 },
    then: `document.querySelector(".fl-side button.primary, button.primary")?.click();
      await new Promise((r) => setTimeout(r, 400));
      document.querySelectorAll(".fl-template")[2]?.click();` },
  "settings-compiti": { url: "/settings.html?page=compiti", page: { w: 980, h: 720 } },
  // The memory window (src/memory/), on its made-up memory.
  "memoria-panoramica": { url: "/memoria.html", page: { w: 1400, h: 1000 }, wait: 5000 },
  "memoria-grafo": { url: "/memoria.html?tab=graph&select=p:studio-rossi", page: { w: 1180, h: 760 }, wait: 5000 },
  "memoria-mappa": { url: "/memoria.html?tab=mind&select=p:studio-rossi", page: { w: 1180, h: 760 }, wait: 5000 },
  "memoria-concetti": { url: "/memoria.html?tab=concept", page: { w: 1180, h: 760 } },
  "memoria-timeline": { url: "/memoria.html?tab=timeline", page: { w: 1180, h: 760 } },
  // The preview window (src/preview/), on its made-up tabs (demo.ts).
  "anteprima-modifiche": { url: "/anteprima.html?tab=2", page: { w: 1180, h: 720 } },
  "anteprima-web": { url: "/anteprima.html?tab=1", page: { w: 1180, h: 720 } },
  "anteprima-markdown": { url: "/anteprima.html?tab=3", page: { w: 1180, h: 720 } },
  "anteprima-csv": { url: "/anteprima.html?tab=4", page: { w: 1180, h: 720 } },
  // The guide of the homepage (site/guida/, node scripts/guida.mjs).
  guida: { url: "/site/guida/memoria.html", page: { w: 1280, h: 800 } },
  "guide-en": { url: "/site/en/guide/tasks.html", page: { w: 1280, h: 800 } },
  "home-en": { url: "/site/index.html", page: { w: 1280, h: 800 } },
};

const EDGE = [
  join(process.env["ProgramFiles(x86)"] ?? "", "Microsoft/Edge/Application/msedge.exe"),
  join(process.env.ProgramFiles ?? "", "Microsoft/Edge/Application/msedge.exe"),
].find((p) => existsSync(p));
if (!EDGE) {
  console.error("Microsoft Edge non trovato.");
  process.exit(1);
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const profile = mkdtempSync(join(tmpdir(), "easyisland-shot-"));
const edge = spawn(EDGE, [
  "--headless=new", "--hide-scrollbars", `--remote-debugging-port=${PORT}`,
  `--user-data-dir=${profile}`, "--window-size=1100,800", "about:blank",
], { stdio: "ignore" });

async function target() {
  for (let i = 0; i < 50; i++) {
    try {
      const list = await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json();
      const page = list.find((t) => t.type === "page");
      if (page) return page.webSocketDebuggerUrl;
    } catch { /* not up yet */ }
    await sleep(200);
  }
  throw new Error("Edge non risponde sul DevTools protocol.");
}

let ws;
let nextId = 0;
const pending = new Map();
function send(method, params = {}) {
  const id = ++nextId;
  ws.send(JSON.stringify({ id, method, params }));
  return new Promise((resolve, reject) => pending.set(id, { resolve, reject }));
}
const evaluate = async (expression) =>
  (await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true })).result.value;

// `win`: the scene in the Launcher (the default since 27 Nov 2026), the whole
// page shot and then put inside a Windows 11 window frame, as on the PC.
const WIN = { w: 1000, h: 620, bar: 32, margin: 28 };
const ICON = readFileSync(join(ROOT, "src-tauri/icons/32x32.png")).toString("base64");

async function frame(png, w, h) {
  const m = WIN.margin;
  await send("Emulation.setDeviceMetricsOverride", { width: w + 2 * m, height: h + WIN.bar + 2 * m, deviceScaleFactor: 2, mobile: false });
  await send("Page.navigate", { url: "about:blank" });
  await sleep(300);
  const { frameTree } = await send("Page.getFrameTree");
  await send("Page.setDocumentContent", { frameId: frameTree.frame.id, html: `<!doctype html><html><head><style>
html,body{margin:0;background:transparent}
.w{position:absolute;left:${m}px;top:${m}px;width:${w}px;border-radius:8px;overflow:hidden;background:#1c1c1c;
  box-shadow:0 0 0 1px rgba(255,255,255,.10),0 16px 40px rgba(0,0,0,.45)}
.t{height:${WIN.bar}px;display:flex;align-items:center;background:#202020;color:#fff;font:12px "Segoe UI Variable Text","Segoe UI",sans-serif}
.t img{width:16px;height:16px;margin:0 10px 0 12px}.t span{flex:1}
.t i{width:46px;height:${WIN.bar}px;display:grid;place-items:center;font:normal 10px "Segoe Fluent Icons","Segoe MDL2 Assets";color:#fff}
.c{display:block;width:${w}px;height:${h}px}
</style></head><body><div class="w"><div class="t"><img src="data:image/png;base64,${ICON}"><span>EasyIsland</span><i>&#xE921;</i><i>&#xE922;</i><i>&#xE8BB;</i></div><img class="c" src="data:image/png;base64,${png}"></div></body></html>` });
  await evaluate(`Promise.all([...document.images].map((i) => i.decode())).then(() => document.fonts.ready).then(() => true)`);
  await sleep(200);
  const clip = { x: 0, y: 0, width: w + 2 * m, height: h + WIN.bar + 2 * m, scale: 1 };
  return { data: (await send("Page.captureScreenshot", { format: "png", clip })).data, clip };
}

async function shoot(name, s) {
  if (s.win) {
    const w = s.vw ?? WIN.w, h = s.vh ?? WIN.h;
    await send("Emulation.setDeviceMetricsOverride", { width: w, height: h, deviceScaleFactor: 2, mobile: false });
    const q = (s.url.includes("?") ? "&" : "?") + "launcher=true" + (QUERY ? "&" + QUERY : "");
    await send("Page.navigate", { url: BASE + s.url + q });
    let ready = false;
    for (let i = 0; i < 80 && !ready; i++) {
      await sleep(250);
      ready = await evaluate(`document.title.startsWith("scene ready")`);
    }
    if (!ready) throw new Error("la scena non è pronta");
    await sleep(600);
    if (s.then) {
      await evaluate(`(async () => { ${s.then} })()`);
      await sleep(800);
    }
    const raw = await send("Page.captureScreenshot", { format: "png", clip: { x: 0, y: 0, width: w, height: h, scale: 1 } });
    const out = await frame(raw.data, w, h);
    writeFileSync(join(OUT, `${name}.png`), Buffer.from(out.data, "base64"));
    console.log(`${name}.png ${Math.round(out.clip.width)}×${Math.round(out.clip.height)} (finestra)`);
    return;
  }
  const page = s.page ?? { w: s.vw ?? 760, h: s.vh ?? 600 };
  await send("Emulation.setDeviceMetricsOverride", { width: page.w, height: page.h, deviceScaleFactor: 2, mobile: false });
  const url = QUERY ? BASE + s.url + (s.url.includes("?") ? "&" : "?") + QUERY : BASE + s.url;
  await send("Page.navigate", { url });
  let clip = { x: 0, y: 0, width: page.w, height: page.h, scale: 1 };
  if (!s.page) {
    let rect = null;
    for (let i = 0; i < 80 && !rect; i++) {
      await sleep(250);
      rect = await evaluate(`document.title.startsWith("scene ready")
        ? (() => { const r = document.getElementById("island").getBoundingClientRect();
                   return { x: r.left, y: r.top, width: r.width, height: r.height }; })()
        : null`);
    }
    if (!rect) throw new Error("la scena non è pronta");
    clip = { ...rect, scale: 1 };
    // `then` on a scene too: clicks in the island before the shot.
    if (s.then) {
      await evaluate(`(async () => { ${s.then} })()`);
      await sleep(800);
    }
  } else {
    // `wait`: windows that draw slowly (the memory graph) get longer.
    await sleep(s.wait ?? 1500);
    // `then`: script run on the page before the shot (a click, a template).
    if (s.then) {
      await evaluate(`(async () => { ${s.then} })()`);
      await sleep(800);
    }
  }
  const shot = await send("Page.captureScreenshot", { format: "png", clip, captureBeyondViewport: true });
  writeFileSync(join(OUT, `${name}.png`), Buffer.from(shot.data, "base64"));
  console.log(`${name}.png ${Math.round(clip.width)}×${Math.round(clip.height)}`);
}

try {
  ws = new WebSocket(await target());
  await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; });
  ws.onmessage = (e) => {
    const msg = JSON.parse(e.data);
    const p = pending.get(msg.id);
    if (!p) return;
    pending.delete(msg.id);
    if (msg.error) p.reject(new Error(msg.error.message));
    else p.resolve(msg.result);
  };
  await send("Page.enable");
  await send("Emulation.setDefaultBackgroundColorOverride", { color: { r: 0, g: 0, b: 0, a: 0 } });
  const only = process.argv.slice(2);
  for (const [name, s] of Object.entries(SHOTS)) {
    if (only.length && !only.includes(name)) continue;
    try {
      await shoot(name, s);
    } catch (err) {
      console.log(`${name}.png NON riuscito: ${err.message}`);
    }
  }
} finally {
  ws?.close();
  edge.kill();
  await sleep(500);
  removeProfile(profile);
}
