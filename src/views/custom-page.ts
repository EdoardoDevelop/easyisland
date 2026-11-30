// An integration's own page (custom.rs `page`, Edoardo 27 Nov 2026): HTML with
// its scripts, in place of the form. It runs in a sandboxed frame served by
// Rust (eipage://<id>, a CSP of its own: no network, no Tauri, no forms sent);
// its scripts reach EasyIsland only through `easyisland.…`
// (src-tauri/src/custom_page_bridge.js), messages answered here by `serve`.
// What a message can do is what the card does with a click: records, sources,
// calls to the declared hosts (checked and keyed in Rust), its own actions (a
// script still waits for «Esegui»), notices.

import { Bridge } from "../core/bridge";
import { h } from "./dom";
import { PALETTE } from "../core/diagram";
import type { Custom } from "../core/state";

/** What the card does for the page: one function per request. */
export type PageServe = (op: string, args: Record<string, unknown>) => Promise<unknown>;

export interface PageFrame {
  el: HTMLElement;
  /** An event to the page's scripts (`easyisland.on(name, …)`). */
  send(event: string, value: unknown): void;
}

/**
 * The tallest the frame grows to; only the card scrolls. 4,000 px cut long
 * pages (an imported sizing page is ~6,400 px with its tables) and they
 * scrolled inside the frame too: two bars (30 Nov 2026). The bridge stops a
 * page that grows with its frame, so the cap only guards against a broken one.
 */
const MAX_HEIGHT = 40000;

/** Black or white, whichever reads on `colour` (any CSS colour: the browser turns it into rgb). */
function inkOn(colour: string): string {
  const probe = document.createElement("span");
  probe.style.color = colour;
  document.body.append(probe);
  const [r, g, b] = (getComputedStyle(probe).color.match(/[\d.]+/g) ?? ["0", "0", "0"]).map(Number);
  probe.remove();
  return 0.299 * r + 0.587 * g + 0.114 * b > 150 ? "#111317" : "#ffffff";
}

/** The island's colours, read from its CSS, for the page's --ei-… variables. */
export function theme(): { scheme: string; vars: Record<string, string> } {
  const css = getComputedStyle(document.documentElement);
  const v = (name: string, fallback: string) => css.getPropertyValue(name).trim() || fallback;
  const scheme = document.documentElement.dataset.scheme === "light" ? "light" : "dark";
  const accent = v("--link", "#38bdf8");
  return {
    scheme,
    vars: {
      text: v("--ink", scheme === "light" ? "#1f2226" : "#f5f6f8"),
      dim: v("--dim", "#9398a1"),
      card: v("--card", scheme === "light" ? "#ffffff" : "#141518"),
      line: v("--int-line", "rgba(127,127,127,0.25)"),
      accent,
      // The style's accent can be almost white (Studio): the text on it, readable.
      "accent-text": inkOn(accent),
      red: v("--red", "#f4505e"),
      green: v("--green", "#22c55e"),
      amber: v("--amber", "#f5a524"),
      font: v("--font", "'Segoe UI', sans-serif"),
      // The chat's chart colours (diagram.ts), for the page's series: --ei-c1 … --ei-c8.
      ...Object.fromEntries(PALETTE.map((c, i) => [`c${i + 1}`, c])),
    },
  };
}

/** Where the page is served: Rust's scheme in the app, the text itself in a browser preview. */
function frameSource(frame: HTMLIFrameElement, c: Custom) {
  const inApp = "__TAURI_INTERNALS__" in window;
  if (inApp) frame.src = `http://eipage.localhost/${encodeURIComponent(c.id)}?v=${hash(c.page ?? "")}`;
  // npm run dev in a browser: no Rust, no scheme; the bridge comes with the scene (dev/scenes.ts).
  else frame.srcdoc = (window as unknown as { eiPageDev?: (page: string) => string }).eiPageDev?.(c.page ?? "") ?? (c.page ?? "");
}

/** A short mark of the page's text: a changed page is a new address, never an old copy. */
function hash(s: string): string {
  let x = 0;
  for (let i = 0; i < s.length; i++) x = (x * 31 + s.charCodeAt(i)) | 0;
  return (x >>> 0).toString(36);
}

export function pageFrame(c: Custom, serve: PageServe, onFocus: (on: boolean, el: HTMLElement) => void): PageFrame {
  const frame = h("iframe", { class: "custom-page", title: c.name }) as HTMLIFrameElement;
  // Scripts only: an opaque origin (nothing of the island's), no popups, no navigation of the island.
  frame.setAttribute("sandbox", "allow-scripts allow-forms");
  // As an artifact may (Edoardo, 28 Nov 2026): camera, microphone, position, screen, clipboard, full screen.
  frame.setAttribute("allow", "camera; microphone; geolocation; display-capture; clipboard-read; clipboard-write; fullscreen");
  frame.setAttribute("referrerpolicy", "no-referrer");
  frameSource(frame, c);
  const send = (event: string, value: unknown) => frame.contentWindow?.postMessage({ ei: 1, event, value }, "*");

  const onMessage = async (e: MessageEvent) => {
    if (e.source !== frame.contentWindow) return;
    const m = e.data as { ei?: number; id?: number; op?: string; args?: unknown } | null;
    if (!m || m.ei !== 1 || typeof m.op !== "string") return;
    if (m.op === "ready") {
      send("theme", theme());
      return;
    }
    if (m.op === "focus") {
      onFocus(!!m.args, frame);
      return;
    }
    if (m.op === "height") {
      const px = Math.min(MAX_HEIGHT, Math.max(40, Number(m.args) || 0));
      frame.style.height = `${px}px`;
      return;
    }
    const reply = (msg: Record<string, unknown>) => frame.contentWindow?.postMessage({ ei: 1, id: m.id, ...msg }, "*");
    try {
      const args = (m.args && typeof m.args === "object" ? m.args : {}) as Record<string, unknown>;
      reply({ ok: true, value: await serve(m.op, args) });
    } catch (err) {
      reply({ ok: false, error: String(err instanceof Error ? err.message : err).replace(/^Error:\s*/, "") });
    }
  };
  // The page talks to the window its frame is in: the island's, or the
  // integration's own window (popout.ts moves the card there). Listening only
  // on the island's window, the calls from a popped-out page never arrived
  // (found trying it in the app, 28 Nov 2026). The move is seen by `gone`
  // below as a microtask, before the moved frame loads its page again.
  // By document, not by window: the popped-out window swaps its blank page
  // once (popout.ts), same window object, new page, and a listener on the old
  // page is gone with it.
  let host: Window | null = null;
  let hostDoc: Document | null = null;
  const watched = new Set<Document>();
  const attach = () => {
    const doc = frame.ownerDocument;
    const w = doc?.defaultView ?? null;
    if (!w || doc === hostDoc) return;
    try {
      host?.removeEventListener("message", onMessage);
    } catch {
      // The old page is gone.
    }
    w.addEventListener("message", onMessage);
    host = w;
    hostDoc = doc;
    if (doc !== document) void Bridge.log(`pagina ${c.id}: ascolto nella finestra staccata`).catch(() => {});
    if (doc.body && !watched.has(doc)) {
      watched.add(doc);
      gone.observe(doc.body, { childList: true, subtree: true });
    }
  };
  // The theme follows the island's (light, dark, styles).
  const look = new MutationObserver(() => send("theme", theme()));
  look.observe(document.documentElement, { attributes: true, attributeFilter: ["data-scheme", "class", "style"] });
  // Gone with its card: no listener left behind.
  let shown = false;
  const gone = new MutationObserver(() => {
    if (frame.isConnected) {
      shown = true;
      attach();
    } else if (shown) {
      host?.removeEventListener("message", onMessage);
      host = null;
      look.disconnect();
      gone.disconnect();
    }
  });
  // Also when it loads: created in one document and laid in another one.
  frame.addEventListener("load", attach);
  queueMicrotask(() => {
    watched.add(document);
    gone.observe(document.body, { childList: true, subtree: true });
    attach();
  });
  window.addEventListener("message", onMessage);
  host = window;
  hostDoc = document;
  return { el: frame, send };
}
