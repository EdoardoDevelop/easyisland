// The page of the group's integrations in the easymemory panel
// (vite.integrazioni.config.ts, served by easymemory at /pannello/integrazioni
// behind each person's own login). The integrations the panel turned on for
// the browser, each with the very card of the app (views/custom.ts): new
// record, saved records, preview, PDF; records are the group's shared ones.
// A menu of chips on top (on its own; in the panel its submenu chooses), the
// card under it; on a phone the chips scroll.

import "../style.css";
import "../style-light.css";
import "./integrazioni.css";
import { State, type AgentTask, type Custom } from "../core/state";
import { customCard, pageFor, recordTitle } from "../views/custom";
import { h, clear } from "../views/dom";
import { api, Bridge, catalogueOf, definitions, WebError } from "./bridge";
import pageBridge from "../../src-tauri/src/custom_page_bridge.js?raw";
import pageUi from "../../src-tauri/src/custom_page_ui.css?raw";

// An integration's own page (custom-page.ts): in the app Rust serves it with
// the bridge and the island's look put in front; here there is no Rust, and
// the page came bare: no `window.easyisland`, no height told, so the frame
// stayed at 160 px (30 Nov 2026, «Sizing Sophos XGS» in the panel). The same
// bridge and look go in front of it; the libraries the app serves at /lib/
// come from the CDN at the versions of package.json.
const PAGE_LIBS: Record<string, string> = {
  "chart.js": "https://cdn.jsdelivr.net/npm/chart.js@4.6.1/dist/chart.umd.min.js",
  "preact.js": "https://cdn.jsdelivr.net/npm/htm@3.1.1/preact/standalone.umd.js",
};
(window as unknown as { eiPageDev: (p: string) => string }).eiPageDev = (p: string) =>
  `<!doctype html><meta charset="utf-8"><style id="ei-ui">${pageUi}</style><script>${pageBridge}</script>${p.replace(/<script src="\/lib\/([\w.-]+)(?:\?[^"]*)?"><\/script>/g, (all, n: string) => (PAGE_LIBS[n] ? `<script src="${PAGE_LIBS[n]}"></script>` : all))}`;

interface WebIntegration {
  /** The integration's own id (records' space, linked fields). */
  id: string;
  /** Its id in the catalogue (files, what the panel turns on). */
  catalogo: string;
  nome: string;
  definizione: Custom;
}

interface WebList {
  integrazioni: WebIntegration[];
  /** Integrations the shown ones read from (a link to «Clienti»), not on the menu. */
  collegate: Custom[];
  persona: { nome: string };
}

const root = document.getElementById("app")!;

function toast(text: string, ok = true) {
  const el = h("div", { class: `web-toast${ok ? "" : " ko"}`, text });
  document.body.append(el);
  setTimeout(() => el.classList.add("via"), 3200);
  setTimeout(() => el.remove(), 3800);
}

function taskOf(c: Custom): AgentTask {
  return { id: `custom:${c.id}`, name: c.name, color: c.color, state: "idle", stepIndex: 0, steps: [], source: "integration" } as unknown as AgentTask;
}

/** `#<id>/documento/<scheda>`: the document of a record (the agent on the server gives this link). */
const DOC = /^([a-z0-9-]+)\/documento\/([a-z0-9-]+)$/.exec(decodeURIComponent(location.hash.slice(1)));

/**
 * The document of one record, made as the card's «Documento» makes it (same
 * template, pictures and look as on the PC), in place of the page, with a
 * button to print or save it as PDF.
 */
async function documento(id: string, record: string) {
  const c = definitions.get(id);
  if (!c) throw new WebError("Integrazione non trovata nel catalogo del gruppo.");
  const r = ((await Bridge.customRecords(id)) ?? []).find((x) => x.id === record);
  if (!r) throw new WebError("Questa scheda non c'è più (o non è condivisa con il gruppo).");
  const name = `${c.name} ${recordTitle(c, r)}`.trim();
  const html = await pageFor(c, r.values, null, name);
  const bar = `<div id="ei-stampa" style="position:fixed;right:16px;bottom:16px;z-index:9999;display:flex;gap:8px;font:600 14px system-ui,sans-serif">
<button onclick="print()" style="border:0;border-radius:10px;background:#cc785c;color:#fff;padding:11px 18px;font:inherit;box-shadow:0 4px 14px rgba(0,0,0,.18);cursor:pointer">Stampa o salva PDF</button></div>
<style>@media print{#ei-stampa{display:none!important}}</style>`;
  document.open();
  document.write(html.replace(/<\/body>/i, `${bar}</body>`).replace(/<head>/i, '<head><meta name="viewport" content="width=device-width,initial-scale=1">'));
  document.close();
  document.title = name;
}

async function start() {
  let list: WebList;
  try {
    list = await api<WebList>("GET", `/web/integrazioni${DOC ? `?con=${encodeURIComponent(DOC[1])}` : ""}`);
  } catch (e) {
    root.append(h("div", { class: "web-vuoto", text: e instanceof WebError ? e.message : String(e) }));
    return;
  }
  const all = [...list.integrazioni.map((x) => x.definizione), ...(list.collegate ?? [])];
  for (const c of all) definitions.set(c.id, c);
  for (const x of list.integrazioni) catalogueOf.set(x.id, x.catalogo);
  for (const c of list.collegate ?? []) {
    const k = (c as unknown as { _catalogo?: string })._catalogo;
    if (k) catalogueOf.set(c.id, k);
  }
  State.customs = all;
  if (DOC) {
    try {
      await documento(DOC[1], DOC[2]);
    } catch (e) {
      root.append(h("div", { class: "web-vuoto", text: e instanceof Error ? e.message : String(e) }));
    }
    return;
  }

  const menu = h("nav", { class: "web-menu", "aria-label": "Integrazioni" });
  // Inside the panel its menu chooses (a submenu under «Integrazioni», with #id): no chips here.
  if (window.top !== window) menu.style.display = "none";
  const area = h("main", { class: "web-area" });
  root.append(menu, area);
  if (!list.integrazioni.length) {
    area.append(h("div", { class: "web-vuoto" },
      h("b", { text: "Nessuna integrazione nel browser" }),
      h("p", { text: "Nel pannello, in Catalogo, accendi «Nel browser» sulle integrazioni condivise che vuoi usare da qui." })));
    return;
  }
  const hooks = {
    askChat: () => toast("La chat c'è solo nell'app EasyIsland.", false),
    runQuick: () => toast("Le azioni rapide ci sono solo nell'app EasyIsland.", false),
    holdOpen: () => undefined,
    showNotice: (n: { title?: string; text?: string; level?: string }) => toast([n.title, n.text].filter(Boolean).join(": "), n.level !== "error" && n.level !== "warn"),
  };
  let current = "";
  const show = (id: string) => {
    current = id;
    for (const b of Array.from(menu.children) as HTMLElement[]) b.classList.toggle("on", b.dataset.id === id);
    const c = definitions.get(id);
    clear(area);
    if (c) area.append(customCard(taskOf(c), hooks));
    try {
      history.replaceState(null, "", `#${encodeURIComponent(id)}`);
    } catch {
      /* not allowed */
    }
  };
  for (const x of list.integrazioni) {
    const b = h("button", { class: "web-chip", text: x.definizione.icon ? `${x.definizione.icon} ${x.nome}` : x.nome }) as HTMLButtonElement;
    b.dataset.id = x.id;
    b.style.setProperty("--c", x.definizione.color || "#c96a4a");
    b.addEventListener("click", () => {
      if (current !== x.id) show(x.id);
    });
    menu.append(b);
  }
  window.addEventListener("hashchange", () => {
    const id = decodeURIComponent(location.hash.slice(1));
    if (id !== current && definitions.has(id) && list.integrazioni.some((x) => x.id === id)) show(id);
  });
  const wanted = decodeURIComponent(location.hash.slice(1));
  show(list.integrazioni.some((x) => x.id === wanted) ? wanted : list.integrazioni[0].id);
}

void start();
