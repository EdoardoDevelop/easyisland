// The bridge of an integration's page (custom.rs `page_response`): the page's
// scripts call `easyisland.…`, every call is a message to the island
// (src/views/custom-page.ts), which does it and answers. The frame has no
// network and no Tauri: this is its only way out.
(() => {
  "use strict";
  const waiting = new Map();
  const listeners = new Map();
  let seq = 0;
  // Calls wait until the island answered «ready» (its first theme): the
  // window that listens may be attached a moment after the page starts, as
  // when the integration opens in a window of its own.
  let heard = false;
  const queued = [];
  const post = (msg) => (heard ? parent.postMessage(msg, "*") : queued.push(msg));
  const call = (op, args) => new Promise((resolve, reject) => {
    const id = ++seq;
    waiting.set(id, { resolve, reject });
    post({ ei: 1, id, op, args: args ?? null });
  });
  const emit = (name, value) => (listeners.get(name) ?? []).forEach((fn) => { try { fn(value); } catch (e) { console.error(e); } });

  addEventListener("message", (e) => {
    // From the window it sits in, or from the island that drives a popped-out
    // window (its answers come from the island's page: popout.ts).
    let opener = null;
    try { opener = parent.opener; } catch { /* not reachable */ }
    if (e.source !== parent && (opener == null || e.source !== opener)) return;
    const m = e.data;
    if (!m || m.ei !== 1) return;
    if (m.event) {
      if (!heard) {
        heard = true;
        queued.splice(0).forEach((msg) => parent.postMessage(msg, "*"));
      }
      if (m.event === "theme") theme(m.value);
      emit(m.event, m.value);
      return;
    }
    const w = waiting.get(m.id);
    if (!w) return;
    waiting.delete(m.id);
    if (m.ok) w.resolve(m.value);
    else w.reject(new Error(m.error || "EasyIsland"));
  });

  // The island's colours as --ei-… on :root, and a look that matches it until the page sets its own.
  function theme(t) {
    if (!t) return;
    const root = document.documentElement;
    for (const [k, v] of Object.entries(t.vars ?? {})) root.style.setProperty(`--ei-${k}`, String(v));
    root.style.colorScheme = t.scheme === "light" ? "light" : "dark";
    root.dataset.eiScheme = t.scheme;
    dispatchEvent(new Event("ei-theme"));
  }
  // The look comes with the page (custom_page_ui.css, before this script).

  // Chart.js (/lib/chart.js) in the island's colours and font without the page
  // asking: set as the library arrives, before the page's first chart; a series
  // without colours takes the next of the palette; drawn again with the theme.
  const cssVar = (name, fallback) => getComputedStyle(document.documentElement).getPropertyValue(name).trim() || fallback;
  const palette = () => [1, 2, 3, 4, 5, 6, 7, 8].map((i) => cssVar(`--ei-c${i}`, "#3b7dbd"));
  // Canvas and Chart.js's hover colours read #rrggbbaa, not every CSS colour.
  const withAlpha = (c, a) => (/^#[0-9a-f]{6}$/i.test(c) ? c + Math.round(a * 255).toString(16).padStart(2, "0") : c);
  function chartLook(C) {
    if (!C || !C.defaults || C.__eiLook) return;
    C.__eiLook = true;
    const set = () => {
      C.defaults.color = cssVar("--ei-dim", "#9398a1");
      C.defaults.borderColor = cssVar("--ei-line", "rgba(127,127,127,0.2)");
      C.defaults.font.family = cssVar("--ei-font", "'Segoe UI', sans-serif");
      C.defaults.font.size = 12;
      C.defaults.maintainAspectRatio = false;
      if (C.defaults.plugins?.legend?.labels) { C.defaults.plugins.legend.labels.boxWidth = 10; C.defaults.plugins.legend.labels.color = cssVar("--ei-text", "#e4e5e8"); }
      if (C.defaults.plugins?.colors) C.defaults.plugins.colors.enabled = false;
      // Labels along the bottom need no lines of their own: only the values' grid.
      const cat = C.defaults.scales?.category;
      if (cat) cat.grid = { ...(cat.grid || {}), display: false };
      if (C.defaults.plugins?.tooltip) { C.defaults.plugins.tooltip.cornerRadius = 6; C.defaults.plugins.tooltip.padding = 8; }
    };
    set();
    C.register({
      id: "eiPalette",
      beforeUpdate(chart) {
        const p = palette();
        const round = ["pie", "doughnut", "polarArea"].includes(chart.config.type);
        chart.data.datasets.forEach((d, i) => {
          if (d.__eiOwn === undefined) d.__eiOwn = d.backgroundColor !== undefined || d.borderColor !== undefined;
          if (d.__eiOwn) return;
          const kind = d.type || chart.config.type;
          if (round) {
            d.backgroundColor = (d.data || []).map((_, j) => p[j % p.length]);
            d.borderColor = cssVar("--ei-card", "#16181c");
            d.borderWidth = 2;
          } else {
            const c = p[i % p.length];
            d.borderColor = c;
            d.backgroundColor = kind === "line" || kind === "radar" ? (d.fill ? withAlpha(c, 0.25) : c) : c;
            if (kind === "bar" && d.borderRadius === undefined) d.borderRadius = 4;
          }
        });
      },
    });
    addEventListener("ei-theme", () => {
      set();
      Object.values(C.instances || {}).forEach((c) => { try { c.update(); } catch { /* gone */ } });
    });
  }
  let chartLib;
  Object.defineProperty(window, "Chart", {
    configurable: true,
    get: () => chartLib,
    set: (v) => { chartLib = v; try { chartLook(v); } catch (e) { console.error(e); } },
  });

  // The frame as tall as the page (the island caps it and scrolls).
  // Pages made elsewhere (imported artifacts) often scroll inside the body or
  // a box as tall as the window (height: 100vh; overflow: auto): there the
  // document is never taller than the frame, and the frame stayed at its
  // first 160 px (30 Nov 2026, «Sizing» imported on the laptop). What such a
  // box hides is added, so the frame grows and the box has nothing to scroll.
  let last = 0;
  let measuring = false;
  // What the page fills, not the document: the document is never shorter than
  // its frame, so a page that got shorter (laid out in columns a moment after
  // it started) kept its frame, with an empty band under it (30 Nov 2026).
  const content = () => {
    const b = document.body;
    if (!b) return document.documentElement.scrollHeight;
    const cs = getComputedStyle(b);
    let bottom = b.getBoundingClientRect().bottom + (parseFloat(cs.marginBottom) || 0);
    for (const el of b.children) {
      const r = el.getBoundingClientRect();
      if (r.width || r.height) bottom = Math.max(bottom, r.bottom + (parseFloat(getComputedStyle(el).marginBottom) || 0) + (parseFloat(cs.paddingBottom) || 0));
    }
    return bottom + scrollY;
  };
  const measure = () => {
    const base = content();
    let h = base;
    const view = innerHeight;
    for (const el of document.querySelectorAll("body, body *")) {
      if (el.clientHeight < view - 2 || el.scrollHeight <= el.clientHeight + 1) continue;
      const o = getComputedStyle(el).overflowY;
      if (o === "auto" || o === "scroll") h = Math.max(h, base + el.scrollHeight - el.clientHeight);
    }
    return Math.ceil(h);
  };
  // A page tied to its window (height: 100% plus a margin) is always a bit
  // taller than the frame: each new height made it taller again, up to the
  // cap. The same overflow over the window with the page unchanged is that
  // loop, and the frame stops there.
  let slack = -1;
  let shape = "";
  const tell = () => {
    if (measuring) return;
    measuring = true;
    // A timer, not an animation frame: those never come while the window is hidden.
    setTimeout(() => {
      measuring = false;
      const h = measure();
      const s = h - innerHeight;
      const b = document.body;
      const now = b ? `${b.getElementsByTagName("*").length}:${b.textContent.length}` : "";
      const loop = s > 0 && s === slack && now === shape && innerHeight >= last - 1;
      slack = s;
      shape = now;
      if (loop) {
        // What is left over is the margin around a page as tall as its
        // window: no second scroll bar for it, the island's card scrolls.
        document.documentElement.style.overflowY = "hidden";
        return;
      }
      if (h !== last) {
        last = h;
        post({ ei: 1, op: "height", args: h });
        // Once more when the island has laid the new height: its card may get a
        // scroll bar then, the frame narrows and the page grows, and the
        // observers do not run while the window is hidden. Timers do.
        setTimeout(tell, 300);
      }
    }, 30);
  };
  // A field of the page in use: the island takes the keyboard and stays open (its own fields do the same).
  const typing = (el) => el instanceof HTMLElement && (el.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(el.tagName));
  addEventListener("focusin", (e) => { if (typing(e.target)) parent.postMessage({ ei: 1, op: "focus", args: true }, "*"); });
  addEventListener("focusout", (e) => { if (typing(e.target)) parent.postMessage({ ei: 1, op: "focus", args: false }, "*"); });
  addEventListener("load", () => {
    tell();
    new ResizeObserver(tell).observe(document.documentElement);
    // The frame narrowed by the card's scroll bar, which comes after the first
    // height: the observer missed it and the page scrolled 15 px inside the
    // frame, a second bar (30 Nov 2026, «Modulo» then «Pagina»).
    addEventListener("resize", tell);
    // Content growing inside a box of fixed height does not resize the document.
    if (document.body) new MutationObserver(tell).observe(document.body, { childList: true, subtree: true, attributes: true, characterData: true });
  });

  const api = {
    /** The integration: id, name, fields, action labels, source ids. */
    info: () => call("info"),
    /** The saved records: [{ id, created, updated, values }], newest last. */
    records: () => call("records"),
    /** Saves a record (a new one without `id`); answers the record saved. */
    save: (values, id) => call("save", { values, id: id ?? "" }),
    /** Deletes a saved record, after the user's yes in the island. */
    remove: (id) => call("remove", { id }),
    /** A source of the description read now: { status, ok, data }. */
    source: (id) => call("source", { id }),
    /** A call to a declared host: { method, url, headers, body } → { status, ok, data, file }. {{secret:nome}} goes in as the key. */
    http: (req) => call("http", req),
    /** Runs an action of the description by its label, with these values for its {{campi}}. */
    action: (label, values) => call("action", { label, values: values ?? {} }),
    /** A notice in the island. */
    notice: (text) => call("notice", { text: String(text) }),
    /** Text to the clipboard. */
    copy: (text) => call("copy", { text: String(text) }),
    /** A question to the chat's engine: the answer (text) comes back here. `context`: data the answer needs. */
    ask: (text, context) => call("ask", { text: String(text), context: context ?? null }),
    /** The question in EasyIsland's chat, where the user goes on (nothing comes back). */
    chat: (text) => call("chat", { text: String(text) }),
    /** Any tool of the chat (memory_search, notion_query, todo_list, document_create…): reads at once, the rest after Consenti in the island. Answers the tool's text. */
    tool: (name, args) => call("tool", { name: String(name), args: args ?? {} }),
    /** Records searched in EasyIsland: { of, q, where, sort, desc, offset, limit } → { total, items }. `of`: another integration's id. */
    query: (opts) => call("query", { opts: opts ?? {} }),
    /** The integrations there are: [{ id, name, fields }]. */
    integrations: () => call("integrations"),
    /** Windows' Open dialog: { name, path, size, type, base64 } or null. `accept`: extensions or groups (["pdf", "immagini"]). */
    pickFile: (opts) => call("pickFile", { accept: (opts && opts.accept) || [] }),
    /** Windows' Save dialog: a text, a Uint8Array, an ArrayBuffer or a Blob. Answers the path or null. */
    saveFile: async (name, data) => {
      let bytes = null;
      let text = null;
      if (typeof data === "string") text = data;
      else if (data instanceof Blob) bytes = Array.from(new Uint8Array(await data.arrayBuffer()));
      else if (data instanceof ArrayBuffer) bytes = Array.from(new Uint8Array(data));
      else if (ArrayBuffer.isView(data)) bytes = Array.from(new Uint8Array(data.buffer, data.byteOffset, data.byteLength));
      else text = JSON.stringify(data, null, 2);
      return call("saveFile", { name: String(name), text, bytes });
    },
    /** A link opened in the browser. */
    open: (url) => call("open", { url: String(url) }),
    /** Pages made from an artifact (artifacts.rs): keeps a value by key (null forgets it), no question asked. */
    kv: (key, value) => call("kv", { key: String(key), value: value == null ? null : String(value) }),
    /** "theme" ({ scheme, vars }), "records" (saved records changed). */
    on: (name, fn) => {
      if (!listeners.has(name)) listeners.set(name, []);
      listeners.get(name).push(fn);
    },
  };
  Object.defineProperty(window, "easyisland", { value: Object.freeze(api) });
  // «ready» again until the island answers (at most ~10 s).
  let tries = 0;
  const hello = () => {
    if (heard || tries++ > 50) return;
    parent.postMessage({ ei: 1, op: "ready" }, "*");
    setTimeout(hello, 200);
  };
  hello();
})();
