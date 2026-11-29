// What claude.ai gives an artifact, in an integration's page made from one
// (artifacts.rs): window.storage, localStorage and sessionStorage (the frame's
// origin is opaque, so the browser's ones throw), window.claude.complete and
// the Claude API's /v1/messages. Data: `window.__eiKV` (key → text, put in by
// EasyIsland when the page opens), written back with `easyisland.kv`, which
// keeps one record per key. In the preview of Impostazioni nothing is written.
(() => {
  "use strict";
  const ei = window.easyisland;
  const data = Object.assign(Object.create(null), window.__eiKV || {});
  const preview = !!window.__eiPreview;
  const timers = new Map();
  const write = (key, value) => (preview || !ei ? Promise.resolve() : ei.kv(key, value));
  // localStorage is written often (every keystroke, sometimes): once it settles.
  const later = (key, value) => {
    clearTimeout(timers.get(key));
    timers.set(key, setTimeout(() => {
      timers.delete(key);
      write(key, value).catch((e) => console.warn("EasyIsland:", e));
    }, 400));
  };

  /** A Storage like the browser's, over `prefix` keys of `data` (or only in memory). */
  function storage(prefix, keep) {
    const mem = Object.create(null);
    const box = keep ? data : mem;
    const names = () => Object.keys(box).filter((k) => k.startsWith(prefix)).map((k) => k.slice(prefix.length));
    const api = {
      get length() { return names().length; },
      key: (i) => names()[i] ?? null,
      getItem: (k) => { const v = box[prefix + String(k)]; return v === undefined ? null : v; },
      setItem: (k, v) => { const key = prefix + String(k); box[key] = String(v); if (keep) later(key, box[key]); },
      removeItem: (k) => { const key = prefix + String(k); if (!(key in box)) return; delete box[key]; if (keep) later(key, null); },
      clear: () => { for (const n of names()) api.removeItem(n); },
    };
    // localStorage.x = 1 and localStorage.x work too.
    return new Proxy(api, {
      get: (o, p) => (p in o || typeof p === "symbol" ? o[p] : o.getItem(p) ?? undefined),
      set: (o, p, v) => { if (p in o) return false; o.setItem(p, v); return true; },
      deleteProperty: (o, p) => { o.removeItem(p); return true; },
      has: (o, p) => p in o || (prefix + String(p)) in box,
      ownKeys: () => names(),
      getOwnPropertyDescriptor: (o, p) => ((prefix + String(p)) in box ? { value: box[prefix + String(p)], enumerable: true, configurable: true, writable: true } : undefined),
    });
  }
  // The artifact has its own look, made on white: the island's theme (the
  // bridge sets color-scheme on <html>) would darken its fields and controls.
  const light = () => { document.documentElement.style.colorScheme = "light"; };
  addEventListener("ei-theme", light);
  light();
  const define = (name, value) => { try { Object.defineProperty(window, name, { value, configurable: true, writable: true }); } catch (e) { console.warn(e); } };
  define("localStorage", storage("localStorage/", true));
  define("sessionStorage", storage("sessionStorage/", false));

  // claude.ai's persistent storage: shared or personal, here both in the
  // integration's records (shared with the group when the integration is).
  const S = "storage/";
  define("storage", {
    async get(key, shared = false) {
      const v = data[S + String(key)];
      return v === undefined ? null : { key: String(key), value: v, shared: !!shared };
    },
    async set(key, value, shared = false) {
      const k = S + String(key);
      const v = typeof value === "string" ? value : JSON.stringify(value);
      data[k] = v;
      await write(k, v);
      return { key: String(key), value: v, shared: !!shared };
    },
    async delete(key, shared = false) {
      const k = S + String(key);
      const had = k in data;
      delete data[k];
      if (had) await write(k, null);
      return { key: String(key), deleted: had, shared: !!shared };
    },
    async list(prefix = "", shared = false) {
      const p = S + String(prefix ?? "");
      return { keys: Object.keys(data).filter((k) => k.startsWith(p)).map((k) => k.slice(S.length)), prefix: prefix ?? "", shared: !!shared };
    },
  });

  // Questions to Claude: the chat's engine answers (easyisland.ask).
  const ask = (text) => {
    if (!ei) return Promise.reject(new Error("EasyIsland"));
    return ei.ask(String(text));
  };
  define("claude", { complete: ask });

  const textOf = (content) => (typeof content === "string" ? content
    : Array.isArray(content) ? content.map((p) => (p && p.type === "text" ? p.text : "")).filter(Boolean).join("\n") : "");
  const realFetch = window.fetch.bind(window);
  window.fetch = async (input, init) => {
    const url = typeof input === "string" ? input : input && input.url ? input.url : String(input);
    if (!/^https:\/\/api\.anthropic\.com\/v1\/messages\b/.test(url)) return realFetch(input, init);
    let body = {};
    try { body = JSON.parse((init && init.body) || (input && input.body) || "{}"); } catch { /* none */ }
    const msgs = Array.isArray(body.messages) ? body.messages : [];
    const system = textOf(body.system);
    const text = msgs.length === 1 && !system ? textOf(msgs[0].content)
      : [system && `Istruzioni: ${system}`, ...msgs.map((m) => `${m.role === "assistant" ? "Assistente" : "Utente"}: ${textOf(m.content)}`)].filter(Boolean).join("\n\n");
    const json = (status, value) => new Response(JSON.stringify(value), { status, headers: { "content-type": "application/json" } });
    try {
      const answer = await ask(text);
      return json(200, {
        id: `msg_easyisland_${Date.now()}`, type: "message", role: "assistant", model: body.model || "easyisland",
        content: [{ type: "text", text: String(answer ?? "") }], stop_reason: "end_turn", stop_sequence: null,
        usage: { input_tokens: 0, output_tokens: 0 },
      });
    } catch (e) {
      return json(500, { type: "error", error: { type: "api_error", message: String(e && e.message || e) } });
    }
  };

  // The compiled JSX made into a module that runs here (artifacts.rs `convert`):
  // libraries from esm.sh sharing this page's React, the ui pieces from
  // EasyIsland, the default export rendered in #root.
  // The ui pieces and an empty module (for CSS files) as blob: modules made here.
  const blobs = new Map();
  const blobOf = (name, text) => {
    if (!blobs.has(name)) blobs.set(name, URL.createObjectURL(new Blob([text], { type: "text/javascript" })));
    return blobs.get(name);
  };
  const resolve = (spec) => {
    if (/^(react|react-dom)(\/|$)/.test(spec) || /^(https?:|data:|blob:)/.test(spec)) return spec;
    if (spec.startsWith("@/components/ui/") || spec === "@/lib/utils") return blobOf("ui", window.__eiUi || "");
    if (spec.startsWith(".") || spec.startsWith("/")) return /\.css$/i.test(spec) ? blobOf("empty", "export {};") : spec;
    return `https://esm.sh/${spec}${spec.includes("?") ? "&" : "?"}external=react,react-dom`;
  };
  const used = new Set();
  const module = (code) => {
    code = code.replace(/(\bfrom\s*|\bimport\s*\(\s*|\bimport\s+)(["'])([^"'\n]+)\2/g, (m, pre, q, spec) => {
      const url = resolve(spec);
      used.add(url);
      return pre + q + url + q;
    });
    let app = "";
    code = code.replace(/export\s+default\s+(async\s+)?function\s*(\*?)\s*([A-Za-z_$][\w$]*)?\s*\(/, (m, a, star, name) => {
      if (name) { app = name; return `${a || ""}function${star} ${name}(`; }
      app = "__eiApp";
      return `const __eiApp = ${a || ""}function${star} (`;
    });
    if (!app) code = code.replace(/export\s+default\s+class\s+([A-Za-z_$][\w$]*)/, (m, name) => { app = name; return `class ${name}`; });
    if (!app) code = code.replace(/export\s+default\s+/, () => { app = "__eiApp"; return "const __eiApp = "; });
    if (!app && /\b(function|const|let|class)\s+App\b/.test(code)) app = "App";
    if (!app) throw new Error("export default: il componente da mostrare");
    return `${code}
import { createRoot as __eiRoot } from "react-dom/client";
import { createElement as __eiH } from "react";
__eiRoot(document.getElementById("root")).render(__eiH(${app}));
`;
  };
  // Which of the libraries did not load (the script's error does not say).
  const broken = async () => {
    let map = {};
    try { map = JSON.parse(document.querySelector('script[type="importmap"]')?.textContent || "{}").imports || {}; } catch { /* none */ }
    const out = [];
    for (const u of used) {
      const url = /^https:/.test(u) ? u : map[u];
      if (!url) continue;
      try {
        const r = await realFetch(url, { mode: "cors" });
        if (!r.ok) out.push(`${u} (${r.status})`);
      } catch (e) {
        out.push(`${u} (${(e && e.message) || e})`);
      }
    }
    return out;
  };
  // A React artifact (#ei-artifact-source): compiled here (Sucrase from esm.sh),
  // then run as a module; what goes wrong is shown in place of the page.
  const show = (e) => {
    const root = document.getElementById("root");
    if (!root || (root.childElementCount && !root.querySelector(".ei-artifact-error"))) return;
    root.innerHTML = "";
    const p = document.createElement("pre");
    p.className = "ei-artifact-error";
    p.textContent = `${window.__eiFailed || "L'artefatto non parte:"}\n${(e && (e.message || (e.reason && e.reason.message) || e.reason)) || e}`;
    root.append(p);
  };
  const start = async () => {
    const el = document.getElementById("ei-artifact-source");
    if (!el) return;
    addEventListener("error", show);
    addEventListener("unhandledrejection", show);
    try {
      const { transform } = await import("https://esm.sh/sucrase@3.35.0");
      const src = el.textContent.replace(/<\\\/script/gi, (m) => `</${m.slice(3)}`);
      const out = transform(src, { transforms: ["jsx", "typescript"], jsxRuntime: "automatic", production: true }).code;
      const s = document.createElement("script");
      s.type = "module";
      // A library that does not load fails on the script, not on the window.
      s.onerror = async () => show(new Error(`non si carica: ${(await broken()).join(", ") || "una libreria"}`));
      s.textContent = module(out);
      document.body.append(s);
    } catch (e) {
      show(e);
    }
  };
  if (document.readyState === "loading") addEventListener("DOMContentLoaded", start);
  else void start();
  define("__eiArtifact", { module, broken });
})();
