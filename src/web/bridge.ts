// The bridge of the web page of integrations (vite.integrazioni.config.ts puts
// it in place of src/core/bridge.ts): what the card of an integration asks
// Rust in the app, here asked to easymemory through the panel's own login
// (`<prefisso>/pannello/api/v1`, the session's cookie and its CSRF token).
// Records are the group's shared ones (`/schede/<id>`), numbers come from the
// server's counter (unique for the group), documents and PDFs from the
// browser. What needs the PC answers «only in the app».

import type { CustomRecord } from "../core/state";
export type * from "../core/bridge";

export const IS_TAURI = false;

const BASE = location.pathname.replace(/\/integrazioni\/?.*$/, "");
const API = `${BASE}/api/v1`;
const CSRF = document.querySelector<HTMLMetaElement>('meta[name="csrf"]')?.content ?? "";

export class WebError extends Error {
  constructor(message: string, readonly status = 0, readonly body: Record<string, unknown> = {}) {
    super(message);
  }
}

/** A call to easymemory; errors carry the server's message. */
export async function api<T = Record<string, unknown>>(method: string, path: string, body?: unknown): Promise<T> {
  const r = await fetch(API + path, {
    method,
    credentials: "same-origin",
    cache: "no-store",
    headers: { "x-csrf": CSRF, ...(body === undefined ? {} : { "content-type": "application/json" }) },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const text = await r.text();
  let data: Record<string, unknown> = {};
  try {
    data = text ? JSON.parse(text) : {};
  } catch {
    /* not JSON */
  }
  if (r.status === 401) {
    // The panel's session ended: back to its login.
    window.top!.location.href = BASE;
    throw new WebError("Sessione scaduta: entra di nuovo.", 401);
  }
  if (!r.ok) throw new WebError(String(data.messaggio ?? data.errore ?? `easymemory: ${r.status}`), r.status, data);
  return data as T;
}

/** A file of an integration in the catalogue (logo, images of the template). */
export async function fileOf(id: string, name: string): Promise<Blob> {
  const r = await fetch(`${API}/catalogo/${encodeURIComponent(id)}/file/${name.split("/").map(encodeURIComponent).join("/")}`, {
    credentials: "same-origin",
    headers: { "x-csrf": CSRF },
  });
  if (!r.ok) throw new WebError(`«${name}» non trovato`, r.status);
  return r.blob();
}

// ── Records of the group ───────────────────────────────────────────────────────

interface ServerRecord {
  id: string;
  autore?: { nome?: string };
  ultimo?: { nome?: string };
  valori: Record<string, unknown>;
  versione: number;
  creata: string;
  aggiornata: string;
  tolta: boolean;
}

/** The server's version of each record (for `base`), by integration. */
const versions = new Map<string, Map<string, number>>();
const cache = new Map<string, CustomRecord[]>();

function asRecord(s: ServerRecord): CustomRecord {
  return { id: s.id, created: s.creata, updated: s.aggiornata, values: s.valori ?? {}, author: s.autore?.nome ?? "", editor: s.ultimo?.nome ?? "" };
}

async function records(id: string): Promise<CustomRecord[]> {
  const got = await api<{ schede: ServerRecord[] }>("GET", `/schede/${encodeURIComponent(id)}?dopo=0`);
  const v = new Map<string, number>();
  const list: CustomRecord[] = [];
  for (const s of got.schede ?? []) {
    v.set(s.id, s.versione);
    if (!s.tolta) list.push(asRecord(s));
  }
  versions.set(id, v);
  // Newest first, as the app lists them.
  list.sort((a, b) => (b.updated || b.created).localeCompare(a.updated || a.created));
  cache.set(id, list);
  return list;
}

/** Definitions of the integrations on the page (integrazioni.ts fills it). */
export const definitions = new Map<string, import("../core/state").Custom>();
/** An integration's id in the catalogue (`p_…:integrazione-<id>`), where its files are. */
export const catalogueOf = new Map<string, string>();

const empty = (v: unknown) => v === undefined || v === null || (typeof v === "string" && !v.trim()) || (Array.isArray(v) && !v.length);
const SHOWS_ONLY = new Set(["computed", "counter", "progress", "stat"]);

function prefixOf(prefix: string): string {
  const year = String(new Date().getFullYear());
  return prefix.replace("{anno}", year).replace("{year}", year);
}

/** The highest number of a counter field among the records, for a prefix. */
function topOf(list: CustomRecord[], field: string, prefix: string): number {
  let top = 0;
  for (const r of list) {
    const v = r.values[field];
    if (typeof v !== "string" || !v.startsWith(prefix)) continue;
    const n = parseInt(v.slice(prefix.length).trim(), 10);
    if (Number.isFinite(n) && n > top) top = n;
  }
  return top;
}

function format(prefix: string, n: number, digits: number): string {
  return prefix + String(n).padStart(Math.max(1, digits || 1), "0");
}

/** Like custom::save_record: only its fields, the required ones filled, a number once. */
async function save(id: string, record: string, values: Record<string, unknown>): Promise<CustomRecord> {
  const c = definitions.get(id);
  if (!c) throw new WebError("Integrazione non trovata.");
  const list = cache.get(id) ?? (await records(id));
  const old = list.find((r) => r.id === record);
  const kept: Record<string, unknown> = {};
  for (const f of c.fields ?? []) {
    if (f.id in values) kept[f.id] = values[f.id];
    if (f.required && empty(kept[f.id]) && !SHOWS_ONLY.has(f.kind)) throw new WebError(`Manca «${f.label}».`);
  }
  // Values of fields this description has not (a newer version elsewhere) stay.
  if (old) for (const [k, v] of Object.entries(old.values)) if (!(c.fields ?? []).some((f) => f.id === k) && !(k in kept)) kept[k] = v;
  for (const f of (c.fields ?? []).filter((x) => x.kind === "counter")) {
    if (!empty(kept[f.id])) continue;
    const prefix = prefixOf(String((f as { prefix?: string }).prefix ?? ""));
    const got = await api<{ valore: number }>("POST", `/schede/${encodeURIComponent(id)}/contatore`, { campo: f.id, prefisso: prefix, almeno: topOf(list, f.id, prefix) + 1 });
    kept[f.id] = format(prefix, got.valore, Number((f as { digits?: number }).digits ?? 1));
  }
  const now = new Date().toISOString().replace(/\.\d+Z$/, "Z");
  const rid = old?.id ?? `${now.replace(/\D/g, "").slice(0, 14)}-${Math.random().toString(16).slice(2, 6)}`;
  const base = versions.get(id)?.get(rid) ?? 0;
  try {
    const got = await api<{ versione: number }>("PUT", `/schede/${encodeURIComponent(id)}/${encodeURIComponent(rid)}`, { base, valori: kept, creata: old?.created ?? now });
    versions.get(id)?.set(rid, got.versione);
  } catch (e) {
    if (e instanceof WebError && e.status === 409) {
      await records(id);
      throw new WebError("Nel frattempo un collaboratore ha cambiato questa scheda: riaprila per vedere la sua versione.", 409);
    }
    throw e;
  }
  const saved: CustomRecord = { id: rid, created: old?.created ?? now, updated: now, values: kept };
  await records(id);
  return cache.get(id)?.find((r) => r.id === rid) ?? saved;
}

async function remove(id: string, record: string): Promise<void> {
  const base = versions.get(id)?.get(record);
  await api("DELETE", `/schede/${encodeURIComponent(id)}/${encodeURIComponent(record)}${base ? `?base=${base}` : ""}`);
  await records(id);
}

/** The numbers the next record would get, without taking them. */
async function counters(id: string): Promise<Record<string, unknown>> {
  const c = definitions.get(id);
  if (!c) return {};
  const list = cache.get(id) ?? (await records(id));
  const out: Record<string, unknown> = {};
  for (const f of (c.fields ?? []).filter((x) => x.kind === "counter")) {
    const prefix = prefixOf(String((f as { prefix?: string }).prefix ?? ""));
    out[f.id] = format(prefix, topOf(list, f.id, prefix) + 1, Number((f as { digits?: number }).digits ?? 1));
  }
  return out;
}

// ── Documents in the browser ──────────────────────────────────────────────────

function download(name: string, blob: Blob) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = name;
  document.body.append(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(a.href), 30_000);
}

const MIME: Record<string, string> = { html: "text/html", md: "text/markdown", csv: "text/csv", txt: "text/plain", json: "application/json" };

/** A page in a new tab (preview), or printed («Salva come PDF» of the browser). */
function openPage(html: string, print: boolean): string {
  const url = URL.createObjectURL(new Blob([html], { type: "text/html" }));
  const w = window.open(url, "_blank");
  if (print && w) w.addEventListener("load", () => setTimeout(() => w.print(), 300));
  if (!w) throw new WebError("Il browser ha bloccato la finestra: consenti i popup per questo sito.");
  return url;
}

const IMAGE: Record<string, string> = { png: "image/png", jpg: "image/jpeg", jpeg: "image/jpeg", gif: "image/gif", webp: "image/webp", svg: "image/svg+xml", ico: "image/x-icon", bmp: "image/bmp" };

/** An image of the integration as a data URI, as custom::asset gives it in the
 *  app (the server sends bytes: the type comes from the name, or cleanPage drops it). */
async function assetUri(id: string, name: string): Promise<string> {
  const type = IMAGE[name.split(".").pop()?.toLowerCase() ?? ""];
  if (!type) throw new WebError(`«${name}» non è un'immagine`);
  const blob = new Blob([await (await fileOf(catalogueOf.get(id) ?? id, `risorse/${name}`)).arrayBuffer()], { type });
  return await new Promise<string>((ok, ko) => {
    const r = new FileReader();
    r.onload = () => ok(String(r.result));
    r.onerror = () => ko(new WebError(`«${name}» non leggibile`));
    r.readAsDataURL(blob);
  });
}

const onlyApp = (what: string) => () => Promise.reject(new WebError(`${what}: solo nell'app EasyIsland.`));

const web: Record<string, (...a: never[]) => unknown> = {
  customRecords: (id: string) => records(id).catch(() => [] as CustomRecord[]),
  customRecordSave: (id: string, record: string, values: Record<string, unknown>) => save(id, record, values),
  customRecordDelete: (id: string, record: string) => remove(id, record),
  customCounters: (id: string) => counters(id),
  customAsset: (id: string, name: string) => assetUri(id, name),
  customCopy: async (text: string) => {
    await navigator.clipboard.writeText(text);
  },
  customDocument: async (name: string, ext: string, text: string) => {
    const file = name.toLowerCase().endsWith(`.${ext}`) ? name : `${name}.${ext}`;
    // A page (the DDT's «Anteprima»): open, to read or print, rather than a file to look for.
    if (ext === "html") {
      openPage(text, false);
      return { name: file, path: "" };
    }
    download(file, new Blob([ext === "csv" ? `﻿${text}` : text], { type: `${MIME[ext] ?? "text/plain"};charset=utf-8` }));
    return { name: file, path: "" };
  },
  customPdf: async (name: string, html: string) => {
    openPage(html, true);
    return { name: `${name}.pdf`, path: "" };
  },
  customPreviewFile: async (_id: string, html: string) => openPage(html, false),
  previewOpen: async (url: string) => {
    window.open(url, "_blank", "noopener");
  },
  openUrl: async (url: string) => {
    if (/^https?:/i.test(url)) window.open(url, "_blank", "noopener");
  },
  customSharedStatus: async () => null,
  customSharedVersions: async () => [],
  easymemoryInfo: async () => null,
  inboxList: async () => [],
  customAcceptExtensions: async () => [],
  focusWindow: async () => undefined,
  log: async () => undefined,
  customFill: onlyApp("«Compila da testo»"),
  customHttp: onlyApp("Le chiamate ai servizi"),
  customFetch: async () => null,
  actionRunScript: onlyApp("Gli script"),
  chatPick: onlyApp("Scegliere un file del PC"),
  customKeep: onlyApp("Salvare i file"),
  customToNotion: onlyApp("Notion"),
  taskNew: onlyApp("I compiti"),
};

/** Same names as the app's Bridge; what is not here is only in the app. */
export const Bridge = new Proxy(web, {
  get(target, key: string) {
    if (key in target) return target[key];
    return () => Promise.reject(new WebError("Disponibile solo nell'app EasyIsland."));
  },
}) as unknown as typeof import("../core/bridge").Bridge;

/** No events from Rust on the web. */
export async function onEvent(): Promise<() => void> {
  return () => {};
}

export function call(): Promise<null> {
  return Promise.resolve(null);
}

export function callOrThrow(): Promise<never> {
  return Promise.reject(new WebError("Disponibile solo nell'app EasyIsland."));
}
