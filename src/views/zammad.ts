// The Zammad card (src-tauri/src/zammad.rs), laid out like a help desk:
// the list page (the agent's views with their counts and the search on the
// left, the tickets on the right: priority, number, title, state, «In ritardo»,
// customer, owner, time, messages) and the ticket page that replaces it
// («← Ticket»): header with the editable title, the conversation (first message
// and the last six when long, quoted mail folded, inline images, files), the
// reply (internal note, email to the customer after a confirmation, phone call;
// Cc, subject, files, minutes, ready answers) and on the right the properties
// (state with its date, priority, group, owner saved together; «Prendilo tu»,
// «Chiudi»), the customer, the tags, similar tickets, history and «Unisci…».
// Kept from before: «Consiglio IA», «Scheda cliente», RDM, «Collega Zammad».
//
// The view lives outside the card lifecycle (views.ts keys it on `zammadKey()`):
// it is redrawn here, and the field being typed in keeps focus and caret
// (`data-k`) and the scrolled boxes their place (`data-scroll`).

import { h, brandOrDot, clear, clipMark, svg } from "./dom";
import { ICONS } from "./icons";
import { State } from "../core/state";
import {
  Bridge, onEvent,
  type TicketAdvice, type ZammadArticle, type ZammadAttachment, type ZammadContact, type ZammadHistoryLine, type ZammadList,
  type ZammadNewFile, type ZammadOpt, type ZammadPatch, type ZammadRow, type ZammadSignatures, type ZammadTextModule, type ZammadTicket,
} from "../core/bridge";
import { openClientCard } from "./clientcard";
import { t } from "../core/i18n";
import { blankMail, cleanMail, composeMail, mailLines, textMail } from "../core/mailhtml";
import { richEdit, type RichEdit } from "../core/richedit";
import { frameFor } from "../core/motion";
import { Sound } from "../core/sound";
import { timeAgo, updatedAgo } from "./integrations";
import { rdmActive, rdmCopyText, rdmLookFor, rdmSkelRows, renderHighlight } from "./rdm";

export const ZAMMAD = "integration_zammad";
const COLOR = "#F59E0B";
const MAX_UPLOAD = 20 * 1024 * 1024;

/** Line icons drawn here (24×24, stroked). */
const ZI = {
  lock: "M6.5 11h11v8.5h-11zM8.5 11V8a3.5 3.5 0 0 1 7 0v3",
  clock: "M12 4a8 8 0 1 0 0 16 8 8 0 0 0 0-16zM12 8v4.5l3 1.8",
  alarm: "M12 6.5a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM12 10v3.2l2 1.3M4.5 6 7 3.8M19.5 6 17 3.8",
  building: "M5 20V5.5L12 4v16M12 9h7v11M8 8h1.5M8 11.5h1.5M8 15h1.5M15 12.5h1.5M15 16h1.5M3.5 20h17",
  merge: "M7 4.5v15M7 8.5c0 4.5 10 4 10 9.5M17 18v1.5",
  back: "M19 12H5.5M11 6l-6 6 6 6",
  up: "M12 19V5.5M6 11l6-6 6 6",
  down: "M12 5v13.5M6 13l6 6 6-6",
  equal: "M6 9.5h12M6 14.5h12",
  urgent: "M12 4.5 20 18.5H4zM12 10v3.8M12 16.3v.2",
  message: "M5 5.5h14v10H10l-4 3.5v-3.5H5z",
  note: "M7 4h7.5L18 7.5V20H7zM14 4v4h4M9.5 12h6M9.5 15.5h6",
  phone: "M8.2 4.5 10 8.6 8.4 10a10 10 0 0 0 5.6 5.6l1.4-1.6 4.1 1.8-.6 3.2A1.5 1.5 0 0 1 17.4 20 13.5 13.5 0 0 1 4 6.6a1.5 1.5 0 0 1 1-1.5z",
  mail: "M4 6.5h16v11H4zM4.5 7l7.5 6 7.5-6",
  tag: "M4 4h7.5l8.5 8.5-7.5 7.5L4 11.5zM8 8.5v.1",
  send: "M4.5 12 19.5 5l-4 14.5-4-5.8zM11.5 13.7 19.5 5",
  plus: "M12 5v14M5 12h14",
  x: "M6.5 6.5l11 11M17.5 6.5l-11 11",
  user: "M12 4.5a3.5 3.5 0 1 1 0 7 3.5 3.5 0 0 1 0-7zM5.5 19.5c0-3 2.9-5 6.5-5s6.5 2 6.5 5",
  inbox: "M4 13.5 6.5 5h11l2.5 8.5V19H4zM4 13.5h4.5l1 2h5l1-2H20",
  search: "M10.5 4.5a6 6 0 1 0 0 12 6 6 0 0 0 0-12zM15 15l4.5 4.5",
  external: "M13.5 5H19v5.5M19 5l-8 8M17 13.5V19H5V7h5.5",
  download: "M12 4.5v10M7.5 10.5 12 15l4.5-4.5M5 19.5h14",
};
const ico = (d: string, size = 13, stroke = 1.9) => svg(d, size, { stroke });

// ── Words ────────────────────────────────────────────────────────────────────

/** Zammad's standard states in words; the ones made by the user stay as they are. */
function stateLabel(name: string): string {
  const map: Record<string, string> = {
    new: t("Nuovo"), open: t("Aperto"), "pending reminder": t("In attesa (promemoria)"), "pending close": t("In chiusura"),
    closed: t("Chiuso"), merged: t("Unito"), removed: t("Rimosso"),
  };
  return map[name.trim().toLowerCase()] ?? name;
}

type Prio = "low" | "normal" | "high" | "urgent";
/** Zammad's priority ("1 low", "2 normal", "3 high") as one of four. */
function prioOf(name: string): Prio {
  const n = name.toLowerCase();
  if (/urgent|urgente|4/.test(n)) return "urgent";
  if (/high|alta|3/.test(n)) return "high";
  if (/low|bassa|1/.test(n)) return "low";
  return "normal";
}
/** The priority without its number ("2 normal" → «Normale»). */
function prioLabel(name: string): string {
  const bare = name.replace(/^\d+\s*/, "");
  const map: Record<string, string> = { low: t("Bassa"), normal: t("Normale"), high: t("Alta"), urgent: t("Urgente") };
  return map[bare.toLowerCase()] ?? bare;
}
function prioIcon(name: string): HTMLElement {
  const p = prioOf(name);
  const d = p === "urgent" ? ZI.urgent : p === "high" ? ZI.up : p === "low" ? ZI.down : ZI.equal;
  return h("span", { class: `zm-prio ${p}`, title: t("Priorità: {p}", { p: prioLabel(name) || t("Normale") }) }, ico(d, 13, 2.3));
}

/** Zammad's standard views in words; the ones made by the user stay as they are. */
function viewLabel(o: { link: string; name: string }): string {
  const map: Record<string, string> = {
    my_assigned: t("Assegnati a me"), all_unassigned: t("Non assegnati"), my_pending_reached: t("I miei promemoria scaduti"),
    my_subscribed_tickets: t("Che seguo"), all_open: t("Tutti aperti"), all_pending_reached: t("Promemoria scaduti"),
    all_escalated: t("In ritardo (SLA)"), my_replacement_tickets: t("Che sostituisco"),
  };
  return map[o.link] ?? o.name;
}

/** Past the SLA, for a new or open ticket. */
function late(escalation: string, kind: string): boolean {
  if (!escalation || !(kind === "new" || kind === "open")) return false;
  const at = Date.parse(escalation);
  return Number.isFinite(at) && at < Date.now();
}

/** The words of a title that find similar tickets (the longest that say something). */
function keywords(title: string, max = 2): string[] {
  const generic = new Set(
    "problema problemi richiesta assistenza supporto urgente ticket info informazioni aiuto della delle dello degli nella nelle sulla dalla come dopo prima sono questo questa quando anche ancora funziona riesco please issue request help with from".split(" "));
  const words = title.toLowerCase().split(/[^\p{L}\p{N}]+/u).filter((w) => w.length >= 4 && !generic.has(w) && !/^\d+$/.test(w));
  return [...new Set(words)].sort((a, b) => b.length - a.length).slice(0, max);
}

function senderName(from: string): string {
  return from.replace(/\s*<[^>]*>\s*$/, "").replace(/^"|"$/g, "").trim() || from;
}

function formatBytes(n: number): string {
  if (!Number.isFinite(n) || n <= 0) return "";
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${Math.round(n / 1024)} KB`;
  return `${(n / (1024 * 1024)).toFixed(1)} MB`;
}

function when(iso: string): string {
  const d = new Date(iso);
  if (!iso || Number.isNaN(d.getTime())) return "";
  const sameYear = d.getFullYear() === new Date().getFullYear();
  return d.toLocaleString([], { day: "numeric", month: "short", ...(sameYear ? {} : { year: "numeric" }), hour: "2-digit", minute: "2-digit" });
}
const ago = (iso: string) => {
  const a = timeAgo(iso);
  return !a ? "" : a === t("adesso") ? a : t("{a} fa", { a });
};

function toLocalInput(iso: string): string {
  if (!iso) return "";
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "";
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}T${p(d.getHours())}:${p(d.getMinutes())}`;
}
function tomorrowNine(): string {
  const d = new Date();
  d.setDate(d.getDate() + 1);
  d.setHours(9, 0, 0, 0);
  return toLocalInput(d.toISOString());
}

const errText = (e: unknown) => String(e).replace(/^Error:\s*/, "");

function fileBase64(f: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const r = new FileReader();
    r.onload = () => resolve(String(r.result).replace(/^data:[^,]*,/, ""));
    r.onerror = () => reject(new Error(t("«{n}» non leggibile", { n: f.name })));
    r.readAsDataURL(f);
  });
}
const filesOut = (files: File[]): Promise<ZammadNewFile[]> =>
  Promise.all(files.map(async (f) => ({ name: f.name, mime: f.type, data: await fileBase64(f) })));

// ── State ────────────────────────────────────────────────────────────────────

type Kind = "note" | "email" | "phone";
/** The list's order; "" = the one of the view in Zammad. */
type Sort = "" | "updated" | "updated-old" | "created" | "created-old";
interface Props { state: number; prio: number; owner: number; group: number; pending: string }
type Sign = "zammad" | "mine" | "none";
interface Draft {
  kind: Kind;
  /** The message as the editor has it. */
  html: string;
  to: string; cc: string; subject: string; minutes: string; files: File[];
  /** Email only, when chosen for this one: the size of the text in px (0 = Zammad's) and the signature. Else the settings'. */
  size?: number; sign?: Sign;
}
interface ImgEntry { state: "loading" | "ok" | "err"; src?: string; err?: string }
type Modal =
  | { kind: "modules"; q: string }
  | { kind: "history" }
  | { kind: "merge"; into: string; busy: boolean; err: string }
  | { kind: "email" }
  | { kind: "new" }
  | { kind: "lightbox"; src: string; name: string };

/** What views.ts keys the card on: a ticket open stays put, the list follows the checks. */
export function zammadKey(): string {
  return zm.openId ? `t${zm.openId}` : `l${State.widgetStatus[ZAMMAD]?.at ?? 0}`;
}

/** What the card asks the chat for (island.ts prepareTicket). */
export type TicketAsk = { id: number; title: string; url: string; mode?: "advice" | "talk"; advice?: string };

const zm = {
  el: null as HTMLElement | null,
  view: "",
  list: null as ZammadList | null,
  loading: false,
  error: "",
  seenAt: -1,
  activeRowId: 0,
  /** The search: at least 2 characters, asked to Zammad 350 ms after the last key. */
  q: "",
  found: null as ZammadRow[] | null,
  finding: false,
  findErr: "",
  findTimer: 0,
  findSeq: 0,

  openId: 0,
  openTitle: "",
  open: null as ZammadTicket | null,
  detailError: "",
  ticketBusy: false,
  props: null as Props | null,
  propsBusy: false,
  propsErr: "",
  titleEdit: false,
  titleText: "",
  showAll: false,
  quoted: new Set<number>(),
  drafts: new Map<number, Draft>(),
  /** The editor of the ticket open: the same element through the redraws. */
  editor: null as null | { id: number; edit: RichEdit },
  signs: null as null | { key: string; data: ZammadSignatures | null; err: string },
  sort: (localStorage.getItem("zm-sort") ?? "") as Sort,
  sending: false,
  sendErr: "",
  tagText: "",
  similar: null as null | { id: number; rows: ZammadRow[] | null },
  modal: null as Modal | null,
  modules: null as ZammadTextModule[] | null,
  modulesErr: "",
  history: null as null | { id: number; lines: ZammadHistoryLine[] | null; err: string },
  pollTimer: 0,

  advice: null as TicketAdvice | null,
  adviceFor: 0,
  adviceOpen: true,
  adviceHistory: false,
  adviceFull: false,
  adviceAsked: 0,
  imgCache: new Map<string, ImgEntry>(),
  attState: new Map<string, "saving" | "saved" | "err">(),
  toast: "",
  toastBad: false,
  toastTimer: 0,

  setup: null as null | { url: boolean; token: boolean },
  setupForm: false,
  setupBusy: false,
  setupErr: "",
  setupUrl: "",
  setupToken: "",

  openSettings: (() => {}) as () => void,
  prepare: ((_m: TicketAsk) => {}) as (m: TicketAsk) => void,
};

/** «Nuovo ticket»: what is being written (kept if the window is closed by mistake). */
const nt = {
  form: null as null | { groups: ZammadOpt[]; priorities: ZammadOpt[] },
  formErr: "",
  title: "",
  group: 0,
  prio: 0,
  kind: "phone" as Kind,
  text: "",
  assignMe: true,
  /** An email to the customer: with the signature of the settings. */
  sign: true,
  q: "",
  contacts: null as ZammadContact[] | null,
  contactTimer: 0,
  contact: null as ZammadContact | null,
  newCustomer: false,
  nc: { firstname: "", lastname: "", email: "", phone: "", organization: "" },
  files: [] as File[],
  busy: false,
  err: "",
};

export function zammadLookFor(customer: string, ticket?: { id: number; title: string }) {
  State.summary = false;
  State.setFocus(ZAMMAD);
  if (ticket) {
    void openTicket(ticket.id, ticket.title);
    if (!zm.list && !zm.loading) void loadList();
    return;
  }
  closeTicket();
  setSearch(customer.trim());
  if (!zm.list && !zm.loading) void loadList();
  else if (searching()) void runSearch();
  else draw();
  State.notify();
}

export function zammadCard(openSettings: () => void, prepare: (m: TicketAsk) => void): HTMLElement {
  zm.openSettings = openSettings;
  zm.prepare = prepare;
  if (!zm.el) {
    zm.el = h("div", { class: "int-card zm-card", tabindex: "-1", onpointerdown: () => void Bridge.focusWindow(true) });
    wireKeys(zm.el);
  }
  const at = State.widgetStatus[ZAMMAD]?.at ?? 0;
  if (!zm.openId && at !== zm.seenAt && !zm.loading) {
    zm.seenAt = at;
    void loadList();
  } else {
    draw();
  }
  return zm.el;
}

function say(msg: string, bad = false) {
  window.clearTimeout(zm.toastTimer);
  zm.toast = msg;
  zm.toastBad = bad;
  zm.toastTimer = window.setTimeout(() => { zm.toast = ""; draw(); }, bad ? 6000 : 2400);
  draw();
}

// ── Keys ─────────────────────────────────────────────────────────────────────

function wireKeys(card: HTMLElement) {
  card.addEventListener("paste", (e) => e.stopPropagation());
  card.addEventListener("keydown", (e) => {
    const target = e.target as HTMLElement | null;
    const inField = target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement || target instanceof HTMLSelectElement || !!target?.isContentEditable;
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      if (zm.modal) { zm.modal = null; draw(); return; }
      if (zm.titleEdit) { zm.titleEdit = false; draw(); return; }
      if (target instanceof HTMLInputElement && target.dataset.k === "q" && zm.q) { setSearch(""); draw(); return; }
      if (inField) { target?.blur(); return; }
      if (zm.openId) back();
      return;
    }
    if (inField) { e.stopPropagation(); return; }
    if (((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f") || e.key === "/") {
      if (zm.openId || zm.modal) return;
      e.preventDefault();
      e.stopPropagation();
      card.querySelector<HTMLInputElement>('[data-k="q"]')?.focus();
      return;
    }
    if (zm.openId || zm.modal) return;
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      const items = rowsShown();
      if (!items.length) return;
      e.preventDefault();
      e.stopPropagation();
      const idx = items.findIndex((x) => x.id === zm.activeRowId);
      const next = e.key === "ArrowDown" ? (idx < 0 ? 0 : Math.min(idx + 1, items.length - 1)) : Math.max(idx - 1, 0);
      zm.activeRowId = items[next].id;
      draw();
      card.querySelector<HTMLElement>(`.zm-row[data-id="${zm.activeRowId}"]`)?.scrollIntoView({ block: "nearest" });
    } else if (e.key === "Enter" && zm.activeRowId) {
      const hit = rowsShown().find((x) => x.id === zm.activeRowId);
      if (hit) { e.preventDefault(); e.stopPropagation(); void openTicket(hit.id, hit.title); }
    }
  });
}

// ── Loading ──────────────────────────────────────────────────────────────────

async function loadList(view?: string) {
  if (view !== undefined) zm.view = view;
  zm.loading = true;
  zm.error = "";
  draw();
  try {
    const list = await Bridge.zammadTickets(zm.view || null);
    zm.list = list;
    zm.view = list.view;
    zm.setup = null;
  } catch (e) {
    zm.error = errText(e);
    await checkSetup();
  }
  zm.loading = false;
  if (searching()) void runSearch();
  draw();
  State.notify();
}

function setSearch(q: string) {
  zm.q = q;
  window.clearTimeout(zm.findTimer);
  if (q.trim().length < 2) {
    zm.found = null;
    zm.finding = false;
    zm.findErr = "";
    zm.findSeq++;
    return;
  }
  zm.finding = true;
  zm.findTimer = window.setTimeout(() => void runSearch(), 350);
}

async function runSearch() {
  const q = zm.q.trim();
  if (q.length < 2) return;
  const seq = ++zm.findSeq;
  zm.finding = true;
  draw();
  try {
    const rows = await Bridge.zammadFind(q);
    if (seq !== zm.findSeq) return;
    zm.found = rows;
    zm.findErr = "";
  } catch (e) {
    if (seq !== zm.findSeq) return;
    zm.findErr = errText(e);
  }
  zm.finding = false;
  draw();
}

const searching = () => zm.q.trim().length >= 2;
function rowsShown(): ZammadRow[] {
  const list = (searching() ? zm.found : zm.list?.tickets) ?? [];
  if (!zm.sort) return list;
  const by = zm.sort.startsWith("updated") ? "updated" : "created";
  const way = zm.sort.endsWith("-old") ? 1 : -1;
  // No date: last, both ways.
  const at = (r: ZammadRow) => { const n = Date.parse(r[by]); return Number.isFinite(n) ? n * way : Infinity; };
  return [...list].sort((a, b) => { const [x, y] = [at(a), at(b)]; return x === y ? 0 : x < y ? -1 : 1; });
}

async function checkSetup() {
  const [url, token] = await Promise.all([
    Bridge.secretPresent("zammad-url").catch(() => false),
    Bridge.secretPresent("zammad-token").catch(() => false),
  ]);
  zm.setup = { url: !!url, token: !!token };
}

/** «Collega»: saves what was typed (Windows Credential Manager), then tries Zammad at once. */
async function connect() {
  if (zm.setupBusy) return;
  let url = zm.setupUrl.trim().replace(/\/+$/, "");
  const token = zm.setupToken.trim();
  if (url && !/^https?:\/\//i.test(url)) url = `https://${url}`;
  if (!url && !zm.setup?.url) { zm.setupErr = t("Scrivi l'indirizzo del tuo Zammad."); draw(); return; }
  if (!token && !zm.setup?.token) { zm.setupErr = t("Incolla il token di accesso."); draw(); return; }
  zm.setupBusy = true;
  zm.setupErr = "";
  draw();
  try {
    if (url) await Bridge.secretSet("zammad-url", url);
    if (token) await Bridge.secretSet("zammad-token", token);
    zm.setupToken = "";
    const list = await Bridge.zammadTickets(null);
    zm.list = list;
    zm.view = list.view;
    zm.error = "";
    zm.setup = null;
    zm.setupForm = false;
    zm.setupUrl = "";
    Sound.play("blip");
    void Bridge.widgetRefresh(ZAMMAD);
  } catch (e) {
    zm.setupErr = errText(e);
    await checkSetup();
    Sound.play("error");
  }
  zm.setupBusy = false;
  draw();
  State.notify();
}

async function loadAdvice(id: number) {
  const a = await Bridge.ticketAdviceGet(id).catch(() => null);
  if (zm.openId !== id) return;
  zm.advice = a;
  zm.adviceFor = id;
  if (a?.current && zm.adviceAsked === id) zm.adviceAsked = 0;
  draw();
}

// The user's own signature changed in the settings.
void onEvent("zammad-signature", () => { if (zm.open && zm.signs) void loadSigns(zm.open, true); });

void onEvent<number>("ticket-advice", (id) => {
  if (id === zm.openId) void loadAdvice(id);
});

function propsOf(d: ZammadTicket): Props {
  return { state: d.state_id, prio: d.priority_id, owner: d.owner_id, group: d.group_id, pending: toLocalInput(d.pending) };
}

/** A ticket read again from Zammad: the page shows it, the properties being changed stay. */
function show(d: ZammadTicket) {
  const before = zm.open;
  zm.open = d;
  zm.openTitle = d.title;
  if (!zm.props || !before || before.id !== d.id || !propsDirty(before)) zm.props = propsOf(d);
  // The list behind shows the same ticket as it is now.
  const row = zm.list?.tickets.find((r) => r.id === d.id);
  if (row) {
    const st = d.states.find((s) => s.id === d.state_id);
    if (st) { row.state = st.name; row.kind = st.kind ?? row.kind; }
    row.owner_id = d.owner_id;
    row.owner = d.owner_id > 1 ? d.owners.find((o) => o.id === d.owner_id)?.name ?? row.owner : "";
    row.priority_id = d.priority_id;
    row.priority = d.priorities.find((p) => p.id === d.priority_id)?.name ?? row.priority;
    row.title = d.title;
    row.updated = d.updated;
  }
}

async function openTicket(id: number, title: string) {
  if (zm.adviceFor !== id) {
    zm.advice = null;
    zm.adviceHistory = false;
    zm.adviceFull = false;
  }
  zm.openId = id;
  zm.activeRowId = id;
  zm.openTitle = title;
  zm.open = null;
  zm.props = null;
  zm.propsErr = "";
  zm.detailError = "";
  zm.titleEdit = false;
  zm.showAll = false;
  zm.quoted.clear();
  zm.sendErr = "";
  zm.tagText = "";
  zm.modal = null;
  zm.signs = null;
  zm.similar = null;
  zm.history = null;
  window.clearInterval(zm.pollTimer);
  draw();
  State.notify();
  try {
    const d = await Bridge.zammadTicket(id);
    if (zm.openId !== id) return;
    show(d);
    void loadAdvice(id);
    void loadSimilar(d);
  } catch (e) {
    if (zm.openId !== id) return;
    zm.detailError = errText(e);
  }
  draw();
  // Read again every minute while it is open and nothing is being done with it.
  zm.pollTimer = window.setInterval(() => {
    if (zm.openId !== id) { window.clearInterval(zm.pollTimer); return; }
    if (!zm.el?.isConnected || zm.ticketBusy || zm.propsBusy || zm.sending || zm.modal || zm.titleEdit) return;
    void reloadTicket(true);
  }, 60_000);
}

async function reloadTicket(quiet = false) {
  const id = zm.openId;
  if (!id) return;
  zm.ticketBusy = true;
  if (!quiet) draw();
  try {
    const d = await Bridge.zammadTicket(id);
    if (zm.openId === id) {
      const changed = !zm.open || d.updated !== zm.open.updated || d.articles.length !== zm.open.articles.length;
      show(d);
      if (changed && quiet) draw();
    }
  } catch (e) {
    if (!quiet) say(errText(e), true);
  }
  zm.ticketBusy = false;
  if (!quiet) draw();
}

function closeTicket() {
  window.clearInterval(zm.pollTimer);
  zm.openId = 0;
  zm.open = null;
  zm.props = null;
  zm.modal = null;
  zm.titleEdit = false;
}

function back() {
  closeTicket();
  zm.seenAt = State.widgetStatus[ZAMMAD]?.at ?? 0;
  void loadList();
  State.notify();
}

async function loadSimilar(d: ZammadTicket) {
  const words = keywords(d.title);
  if (!words.length) { zm.similar = { id: d.id, rows: [] }; return; }
  zm.similar = { id: d.id, rows: null };
  const rows = await Bridge.zammadFind(words.join(" ")).catch(() => [] as ZammadRow[]);
  if (zm.openId !== d.id) return;
  const who = d.org || d.customer;
  // Same customer first, then the closed ones (they tell how it was solved).
  zm.similar = {
    id: d.id,
    rows: rows.filter((r) => r.id !== d.id)
      .sort((a, b) => Number(b.who === who) - Number(a.who === who) || Number(b.kind === "closed") - Number(a.kind === "closed"))
      .slice(0, 5),
  };
  draw();
}

// ── Changing the ticket ──────────────────────────────────────────────────────

function propsDirty(d: ZammadTicket): boolean {
  const p = zm.props;
  if (!p) return false;
  const pending = d.states.find((s) => s.id === p.state)?.kind === "pending";
  return p.state !== d.state_id || p.prio !== d.priority_id || p.owner !== d.owner_id || p.group !== d.group_id
    || (pending && p.pending !== toLocalInput(d.pending));
}

async function saveTicket(patch: ZammadPatch, done: string) {
  const d = zm.open;
  if (!d || zm.propsBusy) return;
  zm.propsBusy = true;
  zm.propsErr = "";
  draw();
  try {
    const fresh = await Bridge.zammadSave(d.id, patch);
    if (zm.openId === d.id) {
      zm.props = propsOf(fresh);
      show(fresh);
    }
    Sound.play("blip");
    say(done);
    void Bridge.widgetRefresh(ZAMMAD);
  } catch (e) {
    zm.propsErr = errText(e);
    Sound.play("error");
  }
  zm.propsBusy = false;
  draw();
}

function saveProps() {
  const d = zm.open;
  const p = zm.props;
  if (!d || !p) return;
  const patch: ZammadPatch = {};
  if (p.state !== d.state_id) patch.state_id = p.state;
  if (p.prio !== d.priority_id) patch.priority_id = p.prio;
  if (p.owner !== d.owner_id) patch.owner_id = p.owner;
  if (p.group !== d.group_id) patch.group_id = p.group;
  if (d.states.find((s) => s.id === p.state)?.kind === "pending") {
    const at = new Date(p.pending);
    if (!p.pending || Number.isNaN(at.getTime())) { zm.propsErr = t("Scegli fino a quando resta in attesa"); draw(); return; }
    patch.pending = at.toISOString();
  }
  void saveTicket(patch, t("Ticket aggiornato"));
}

async function saveTitle() {
  const d = zm.open;
  zm.titleEdit = false;
  const v = zm.titleText.trim();
  if (!d || !v || v === d.title) { draw(); return; }
  await saveTicket({ title: v }, t("Titolo cambiato"));
}

function draftOf(d: ZammadTicket): Draft {
  let x = zm.drafts.get(d.id);
  if (!x) {
    x = {
      kind: "note", html: "", to: d.reply_to, cc: "", subject: d.title, minutes: "", files: [],
      ...savedDrafts()[d.id]?.draft,
    };
    zm.drafts.set(d.id, x);
  }
  return x;
}

// What is being written survives a restart (the attached files do not).
const DRAFTS = "zm-drafts";
type Saved = Record<string, { at: number; draft: Partial<Draft> }>;
function savedDrafts(): Saved {
  try { return JSON.parse(localStorage.getItem(DRAFTS) ?? "{}") as Saved; } catch { return {}; }
}
let draftTimer = 0;
function keepDraft(id: number) {
  window.clearTimeout(draftTimer);
  draftTimer = window.setTimeout(() => {
    const all = savedDrafts();
    const x = zm.drafts.get(id);
    if (!x || blankMail(x.html)) delete all[id];
    else {
      const { files: _files, ...draft } = x;
      all[id] = { at: Date.now(), draft };
    }
    const kept = Object.entries(all).sort((a, b) => b[1].at - a[1].at).slice(0, 40);
    // Full (big pictures in a draft): it stays in memory only.
    try { localStorage.setItem(DRAFTS, JSON.stringify(Object.fromEntries(kept))); } catch { /* kept until the app closes */ }
  }, 400);
}

/** Sent: at once, it must not come back. */
function forgetDraft(id: number) {
  window.clearTimeout(draftTimer);
  const all = savedDrafts();
  delete all[id];
  localStorage.setItem(DRAFTS, JSON.stringify(all));
}

/** The signatures for this ticket, read when an email is being written. */
async function loadSigns(d: { id: number; group_id: number }, again = false) {
  const key = `${d.id}:${d.group_id}`;
  if (zm.signs?.key === key && !again) return;
  // Read again: the one shown stays until the new one is here.
  zm.signs = { key, data: zm.signs?.key === key ? zm.signs.data : null, err: "" };
  const data = await Bridge.zammadSignatures(d.id, d.group_id).catch((e) => { if (zm.signs?.key === key) zm.signs.err = errText(e) || "?"; return null; });
  if (zm.signs?.key !== key) return;
  zm.signs.data = data;
  draw();
}

const sizeOf = (x: Pick<Draft, "size">): number => x.size ?? State.settings.integrationConfig.zammadFontSize ?? 0;
const signKind = (x: Pick<Draft, "sign">): Sign => x.sign ?? (State.settings.integrationConfig.zammadSign || "zammad");

function signOf(x: Pick<Draft, "sign">, data: ZammadSignatures | null | undefined): { html: string; id: number } {
  const kind = signKind(x);
  if (kind === "mine") return { html: data?.mine ?? "", id: 0 };
  return kind === "zammad" ? { html: data?.zammad ?? "", id: data?.zammad_id ?? 0 } : { html: "", id: 0 };
}

/** The email exactly as it leaves. */
function mailOf(x: Draft): string {
  const s = signOf(x, zm.signs?.data);
  return composeMail(x.html, { size: sizeOf(x), color: State.settings.integrationConfig.zammadColor ?? "", sign: s.html, signId: s.id });
}

const plain = (html: string) => {
  const el = document.createElement("div");
  el.innerHTML = mailLines(cleanMail(html).html).replace(/<br>|<\/(li|div|p)>/g, "\n");
  return (el.textContent ?? "").trim();
};

async function send(confirmed = false) {
  const d = zm.open;
  if (!d || zm.sending) return;
  const x = draftOf(d);
  if (blankMail(x.html) && !x.files.length) return;
  // Without its signature an email would leave half done: said, not guessed.
  if (x.kind === "email" && !confirmed && signKind(x) !== "none") {
    await loadSigns(d, true);
    if (!zm.signs?.data) { zm.sendErr = t("Firma non letta da Zammad: riprova, oppure scegli «Senza firma». {e}", { e: zm.signs?.err ?? "" }); draw(); return; }
  }
  // An email leaves only after «Invia» in the window that names the address.
  if (x.kind === "email" && !confirmed) { zm.modal = { kind: "email" }; draw(); return; }
  zm.modal = null;
  zm.sending = true;
  zm.sendErr = "";
  draw();
  try {
    const minutes = Number(x.minutes.replace(",", "."));
    const fresh = await Bridge.zammadArticle(d.id, {
      kind: x.kind, text: plain(x.html), html: x.kind === "email" ? mailOf(x) : mailLines(cleanMail(x.html).html),
      to: x.to, cc: x.cc, subject: x.subject, in_reply_to: x.kind === "email" ? d.in_reply_to : "",
      time_unit: minutes > 0 ? minutes : null,
      files: await filesOut(x.files),
    });
    zm.drafts.delete(d.id);
    zm.editor = null;
    forgetDraft(d.id);
    if (zm.openId === d.id) show(fresh);
    Sound.play("send");
    say(x.kind === "email" ? t("Email inviata") : x.kind === "phone" ? t("Telefonata registrata") : t("Nota aggiunta"));
    void Bridge.widgetRefresh(ZAMMAD);
  } catch (e) {
    zm.sendErr = errText(e);
    Sound.play("error");
  }
  zm.sending = false;
  draw();
}

async function changeTag(tag: string, remove: boolean) {
  const d = zm.open;
  const v = tag.trim();
  if (!d || !v || (!remove && d.tags.includes(v))) return;
  const before = d.tags;
  d.tags = remove ? d.tags.filter((x) => x !== v) : [...d.tags, v];
  draw();
  try {
    const tags = await Bridge.zammadTag(d.id, v, remove);
    if (zm.open?.id === d.id) zm.open.tags = tags;
  } catch (e) {
    if (zm.open?.id === d.id) zm.open.tags = before;
    say(errText(e), true);
  }
  draw();
}

async function merge() {
  const d = zm.open;
  const m = zm.modal;
  if (!d || m?.kind !== "merge" || m.busy || !m.into.trim()) return;
  m.busy = true;
  m.err = "";
  draw();
  try {
    const into = await Bridge.zammadMerge(d.id, m.into);
    zm.modal = null;
    Sound.play("blip");
    say(t("Ticket #{n} unito", { n: d.number }));
    void Bridge.widgetRefresh(ZAMMAD);
    if (into) void openTicket(into, "");
    else back();
  } catch (e) {
    m.busy = false;
    m.err = errText(e);
    draw();
  }
}

async function openModules() {
  zm.modal = { kind: "modules", q: "" };
  draw();
  if (zm.modules) return;
  try {
    zm.modules = await Bridge.zammadTextModules();
    zm.modulesErr = "";
  } catch (e) {
    zm.modulesErr = errText(e);
  }
  draw();
}

function pickModule(m: ZammadTextModule) {
  const d = zm.open;
  if (!d) return;
  const x = draftOf(d);
  const first = d.customer.split(" ")[0] ?? "";
  const filled = (m.html || textMail(m.text))
    .replace(/#\{ticket\.customer\.firstname\}/g, textMail(first))
    .replace(/#\{ticket\.number\}/g, textMail(d.number))
    .replace(/#\{ticket\.title\}/g, textMail(d.title));
  const edit = editorOf(d, x);
  edit.append(filled);
  zm.modal = null;
  draw();
  edit.focus();
}

async function openHistory() {
  const d = zm.open;
  if (!d) return;
  zm.modal = { kind: "history" };
  zm.history = { id: d.id, lines: null, err: "" };
  draw();
  try {
    const lines = await Bridge.zammadHistory(d.id);
    if (zm.history?.id === d.id) zm.history.lines = lines;
  } catch (e) {
    if (zm.history?.id === d.id) zm.history.err = errText(e);
  }
  draw();
}

// «Nuovo ticket»

async function openNew() {
  zm.modal = { kind: "new" };
  nt.err = "";
  draw();
  if (nt.form) return;
  try {
    const f = await Bridge.zammadForm();
    nt.form = f;
    nt.formErr = "";
    if (!nt.group) nt.group = f.groups[0]?.id ?? 0;
    if (!nt.prio) nt.prio = f.priorities.find((p) => /normal/i.test(p.name))?.id ?? f.priorities[0]?.id ?? 0;
  } catch (e) {
    nt.formErr = errText(e);
  }
  draw();
}

function findContacts() {
  window.clearTimeout(nt.contactTimer);
  const q = nt.q.trim();
  if (q.length < 2) {
    if (nt.contacts) { nt.contacts = null; draw(); }
    return;
  }
  nt.contactTimer = window.setTimeout(async () => {
    const list = await Bridge.zammadContacts(q).catch(() => [] as ZammadContact[]);
    if (nt.q.trim() === q) { nt.contacts = list; draw(); }
  }, 300);
}

async function createTicket() {
  if (nt.busy) return;
  nt.busy = true;
  nt.err = "";
  draw();
  try {
    let customer = nt.contact?.id ?? 0;
    if (nt.newCustomer) {
      const c = await Bridge.zammadCustomerCreate(nt.nc);
      customer = c.id;
      nt.contact = c;
      nt.newCustomer = false;
    }
    if (!customer) throw new Error(t("Scegli il cliente"));
    let html = "";
    if (nt.kind === "email") {
      const c = State.settings.integrationConfig;
      const x: Pick<Draft, "sign"> = nt.sign ? {} : { sign: "none" };
      const s = signOf(x, signKind(x) === "none" ? null : await Bridge.zammadSignatures(0, nt.group));
      html = composeMail(textMail(nt.text), { size: c.zammadFontSize ?? 0, color: c.zammadColor ?? "", sign: s.html, signId: s.id });
    }
    const r = await Bridge.zammadCreate({
      title: nt.title, group_id: nt.group, customer_id: customer, kind: nt.kind, text: nt.text, html,
      priority_id: nt.prio || null, assign_me: nt.assignMe, files: await filesOut(nt.files),
    });
    Object.assign(nt, { title: "", text: "", q: "", contacts: null, contact: null, files: [], nc: { firstname: "", lastname: "", email: "", phone: "", organization: "" } });
    nt.busy = false;
    zm.modal = null;
    Sound.play("blip");
    say(t("Ticket #{n} creato", { n: r.number }));
    void Bridge.widgetRefresh(ZAMMAD);
    void openTicket(r.id, "");
    return;
  } catch (e) {
    nt.err = errText(e);
    Sound.play("error");
  }
  nt.busy = false;
  draw();
}

// ── Images and files of the messages ─────────────────────────────────────────

function requestImage(ticketId: number, articleId: number, attId: number) {
  const key = `${ticketId}:${articleId}:${attId}`;
  if (zm.imgCache.has(key)) return;
  zm.imgCache.set(key, { state: "loading" });
  void Bridge.zammadImage(ticketId, articleId, attId)
    .then((src) => zm.imgCache.set(key, src?.startsWith("data:") ? { state: "ok", src } : { state: "err", err: t("Non è un'immagine") }))
    .catch((err) => zm.imgCache.set(key, { state: "err", err: errText(err) }))
    .finally(() => { if (zm.openId === ticketId) draw(); });
}

async function downloadAttachment(ticketId: number, articleId: number, att: ZammadAttachment) {
  const key = `${ticketId}:${articleId}:${att.id}`;
  if (zm.attState.get(key) === "saving") return;
  zm.attState.set(key, "saving");
  draw();
  try {
    await Bridge.zammadAttachmentSave(ticketId, articleId, att.id, att.name);
    zm.attState.set(key, "saved");
    Sound.play("blip");
    say(t("Salvato in Download: {n}", { n: att.name }));
  } catch (err) {
    zm.attState.set(key, "err");
    Sound.play("error");
    say(errText(err), true);
  }
  draw();
}

// ── Drawing ──────────────────────────────────────────────────────────────────

type Attrs = Record<string, string | boolean | undefined>;

/** A text field bound to a value: typing changes the value, never redraws. */
function field(k: string, value: string, set: (v: string) => void, attrs: Attrs = {}, area = false): HTMLInputElement | HTMLTextAreaElement {
  const el = area
    ? h("textarea", { class: "zm-input", spellcheck: "true", ...attrs, "data-k": k })
    : h("input", { class: "zm-input", spellcheck: "false", autocomplete: "off", ...attrs, "data-k": k });
  el.value = value;
  el.addEventListener("input", () => set(el.value));
  return el;
}

function select(k: string, opts: ZammadOpt[], value: number, set: (v: number) => void, label: (o: ZammadOpt) => string = (o) => o.name, disabled = false): HTMLSelectElement {
  const s = h("select", { class: "zm-input zm-select", "data-k": k });
  for (const o of opts) s.append(h("option", { value: String(o.id), text: label(o) }));
  s.value = String(value);
  s.disabled = disabled;
  s.addEventListener("change", () => set(Number(s.value)));
  return s;
}

function btn(text: string, onclick: () => void, cls = "zm-btn", icon?: string, attrs: Attrs = {}): HTMLButtonElement {
  return h("button", { class: cls, type: "button", ...attrs, onclick: (e: Event) => { e.stopPropagation(); onclick(); } },
    icon ? ico(icon, 13) : null, text ? h("span", { text }) : null);
}

function draw() {
  const el = zm.el;
  if (!el) return;
  // What is being typed and where each box was scrolled stay through the redraw.
  const active = el.ownerDocument.activeElement as HTMLElement | null;
  const focusKey = active && el.contains(active) ? active.dataset.k : undefined;
  const sel = active instanceof HTMLInputElement || active instanceof HTMLTextAreaElement
    ? [active.selectionStart, active.selectionEnd] as const : null;
  const caret = zm.editor && active === zm.editor.edit.box ? zm.editor.edit.hold() : null;
  const written = zm.editor?.edit.box.scrollTop ?? 0;
  const scrolls = new Map<string, number>();
  el.querySelectorAll<HTMLElement>("[data-scroll]").forEach((b) => scrolls.set(b.dataset.scroll!, b.scrollTop));

  clear(el);
  if (zm.setup && !zm.list && !zm.openId) {
    if (zm.setup.url && zm.setup.token) el.append(head());
    el.append(setupPane());
  } else if (zm.openId) {
    el.append(ticketPage());
  } else {
    el.append(head(), listPage());
  }
  const m = modal();
  if (m) el.append(m);
  if (zm.toast) el.append(h("div", { class: zm.toastBad ? "zm-toast bad" : "zm-toast", role: "status", text: zm.toast }));

  el.querySelectorAll<HTMLElement>("[data-scroll]").forEach((b) => {
    const top = scrolls.get(b.dataset.scroll!);
    if (top) b.scrollTop = top;
  });
  if (written && zm.editor) zm.editor.edit.box.scrollTop = written;
  if (focusKey) {
    const again = el.querySelector<HTMLElement>(`[data-k="${focusKey}"]`);
    if (again) {
      again.focus({ preventScroll: true });
      caret?.();
      if (sel && (again instanceof HTMLInputElement || again instanceof HTMLTextAreaElement) && again.type !== "datetime-local") {
        try { again.setSelectionRange(sel[0] ?? 0, sel[1] ?? 0); } catch { /* not a text field */ }
      }
    }
  }
}

function head(): HTMLElement {
  const st = State.widgetStatus[ZAMMAD];
  const unset = !!zm.setup && !zm.list;
  const stale = st?.level === "error" && !!zm.list && !zm.error;
  const status = unset
    ? h("span", { class: "rdm-status", text: !zm.setup!.url || !zm.setup!.token ? t("da collegare") : tokenRefused() ? t("token rifiutato") : t("non raggiungibile") })
    : h("span", { class: `rdm-status ${st?.level === "error" && !stale ? "bad" : st?.level === "warn" ? "warn" : "ok"}` },
      h("i", { class: "rdm-status-dot" }),
      h("span", { text: stale ? t("collegato") : st?.summary || t("Ticket") }));
  const busy = searching() ? zm.finding : zm.loading;
  return h("div", { class: "rdm-dash-top zm-dash-top" },
    h("div", { class: "rdm-dash-title" },
      h("span", { class: "rdm-kicker", text: t("ZAMMAD · HELPDESK") }),
      h("div", { class: "rdm-title-row" },
        brandOrDot(ZAMMAD, COLOR, 7),
        h("b", { class: "rdm-card-title", text: t("Ticket") }),
        st && !unset ? updatedAgo(st.at * 1000) : null),
      h("div", { class: "rdm-subline zm-subline" }, status)),
    unset ? null : h("div", { class: "rdm-dash-right zm-head-actions" },
      h("button", {
        class: busy ? "rdm-icon-act spinning" : "rdm-icon-act",
        title: t("Aggiorna"),
        onclick: (e: Event) => {
          e.stopPropagation();
          void Bridge.widgetRefresh(ZAMMAD);
          void loadList();
        },
      }, svg(ICONS.refresh, 14, { stroke: 1.8 })),
      btn(t("Apri Zammad"), () => void Bridge.openZammad(), "zm-btn", ZI.external),
      btn(t("Nuovo ticket"), () => void openNew(), "zm-btn primary", ZI.plus),
      h("button", {
        class: "rdm-icon-act",
        title: t("Impostazioni…"),
        onclick: (e: Event) => { e.stopPropagation(); zm.openSettings(); },
      }, svg(ICONS.sliders, 14))));
}

// ── «Collega Zammad»: not configured, or Zammad refusing ─────────────────────

/** 401/403 (zammad.rs get_json): Zammad answered, the token is the problem. */
const tokenRefused = () => /\((401|403)\)/.test(zm.error);

function setupPane(): HTMLElement {
  const s = zm.setup!;
  const missing = !s.url || !s.token;
  const refused = !missing && tokenRefused();
  const box = h("div", { class: missing ? "zm-setup alone" : "zm-setup" });

  box.append(h("div", { class: missing ? "zm-setup-hero" : "zm-setup-hero bad" },
    h("span", { class: "zm-setup-ico" }, missing ? brandOrDot(ZAMMAD, COLOR, 9) : svg(ICONS.bang, 16, { stroke: 1.9 })),
    h("div", { class: "zm-setup-copy" },
      h("b", { text: missing ? t("Collega il tuo Zammad") : refused ? t("Zammad non accetta il token") : t("Zammad non risponde") }),
      h("span", { text: missing
        ? t("I ticket assegnati a te e quelli da assegnare, qui nell'isola: li apri, rispondi e cambi stato senza aprire il browser.")
        : zm.error }))));

  if (!missing) {
    box.append(h("div", { class: "zm-setup-actions" },
      h("button", {
        class: "teams-btn light zm-mini",
        text: zm.loading ? t("Riprovo…") : t("Riprova"),
        disabled: zm.loading,
        onclick: (e: Event) => { e.stopPropagation(); void loadList(); },
      }),
      refused ? null : h("button", {
        class: "teams-btn plain zm-mini",
        text: zm.setupForm ? t("Chiudi") : t("Cambia indirizzo o token"),
        onclick: (e: Event) => { e.stopPropagation(); zm.setupForm = !zm.setupForm; zm.setupErr = ""; draw(); },
      }),
      s.url ? h("button", { class: "link-btn", text: t("Apri Zammad"), onclick: (e: Event) => { e.stopPropagation(); void Bridge.openZammad(); } }) : null));
  }
  if (!missing && !refused && !zm.setupForm) return box;

  const fieldBox = (label: string, input: HTMLInputElement, saved: boolean) => h("label", { class: "zm-setup-field" },
    h("span", {}, h("b", { text: label }), saved ? h("small", { class: "zm-setup-saved" }, svg(ICONS.check, 10, { stroke: 2.2 }), h("span", { text: t("salvato") })) : null),
    input);
  const enter = (input: HTMLInputElement) => input.addEventListener("keydown", (e) => {
    if (e.key === "Enter") { e.preventDefault(); void connect(); }
  });

  const url = h("input", {
    class: "zm-setup-input", type: "url", spellcheck: "false", autocomplete: "off", "data-k": "setup-url",
    placeholder: s.url ? t("già salvato: scrivi solo per cambiarlo") : "https://helpdesk.azienda.it",
  });
  url.value = zm.setupUrl;
  url.addEventListener("input", () => { zm.setupUrl = url.value; tokenLink.disabled = !url.value.trim() && !s.url; });
  enter(url);
  const token = h("input", {
    class: "zm-setup-input", type: "password", spellcheck: "false", autocomplete: "off", "data-k": "setup-token",
    placeholder: s.token ? t("già salvato: incolla solo per cambiarlo") : t("token di accesso"),
  });
  token.value = zm.setupToken;
  token.addEventListener("input", () => { zm.setupToken = token.value; });
  enter(token);

  const tokenLink = h("button", {
    class: "link-btn zm-setup-link",
    text: t("Crea il token in Zammad ↗"),
    title: t("Apre la pagina «Token di accesso» del tuo Zammad"),
    onclick: (e: Event) => {
      e.preventDefault();
      e.stopPropagation();
      const typed = zm.setupUrl.trim().replace(/\/+$/, "");
      if (typed) void Bridge.openUrl(`${/^https?:\/\//i.test(typed) ? typed : `https://${typed}`}/#profile/token_access`);
      else void Bridge.openZammad();
    },
  });
  tokenLink.disabled = !zm.setupUrl.trim() && !s.url;

  box.append(h("div", { class: "zm-setup-form" },
    h("div", { class: "zm-setup-fields" },
      fieldBox(t("Indirizzo"), url, s.url),
      fieldBox(t("Token"), token, s.token)),
    h("div", { class: "zm-setup-help" },
      h("span", { text: t("Il token: in Zammad avatar → Profilo → Token di accesso → Crea, con il permesso ticket.agent.") }),
      tokenLink),
    zm.setupErr ? h("div", { class: "zm-setup-err" }, svg(ICONS.bang, 12, { stroke: 1.9 }), h("span", { text: zm.setupErr })) : null,
    h("div", { class: "zm-setup-foot" },
      h("small", { text: t("Salvati in Gestione credenziali di Windows, mai su disco.") }),
      h("button", {
        class: "teams-btn light zm-mini",
        text: zm.setupBusy ? t("Collego…") : t("Collega"),
        disabled: zm.setupBusy,
        onclick: (e: Event) => { e.stopPropagation(); void connect(); },
      }))));
  if ((missing || refused) && !zm.setupBusy) frameFor(box, () => { if (!box.ownerDocument.activeElement?.closest?.(".zm-setup")) (s.url ? token : url).focus({ preventScroll: true }); });
  return box;
}

// ── The list page ────────────────────────────────────────────────────────────

function stateBadge(kind: string, name: string): HTMLElement {
  return h("span", { class: `zm-state ${kind || "open"}`, text: stateLabel(name) });
}
function lateBadge(text: string): HTMLElement {
  return h("span", { class: "zm-late" }, ico(ZI.alarm, 11, 2), h("span", { text }));
}

function listPage(): HTMLElement {
  const list = zm.list;
  const q = field("q", zm.q, (v) => {
    const was = searching();
    setSearch(v);
    // Only the switch between the view and the search redraws while typing.
    if (was !== searching()) draw();
  }, { type: "search", placeholder: t("Cerca numero, titolo, cliente…"), "aria-label": t("Cerca nei ticket") });

  const views = list?.overviews ?? [];
  const viewSelect = views.length ? select("view", views.map((o, i) => ({ id: i, name: `${viewLabel(o)} (${o.count})` })),
    Math.max(0, views.findIndex((o) => o.link === zm.view)),
    (i) => { setSearch(""); void loadList(views[i].link); }) : null;
  viewSelect?.classList.add("zm-view-select");
  const nav = h("nav", { class: "zm-nav", "aria-label": t("Viste di Zammad") },
    h("label", { class: "zm-search" }, ico(ZI.search, 14), q),
    viewSelect,
    h("ul", { class: "zm-views" }, ...views.map((o) => {
      const on = !searching() && o.link === zm.view;
      const tone = !o.count ? "" : /escalat/i.test(o.link) ? " danger" : /unassigned/i.test(o.link) ? " warn" : "";
      return h("li", {}, h("button", {
        class: `zm-view${on ? " on" : ""}${tone}`,
        "aria-current": on ? "page" : undefined,
        onclick: (e: Event) => { e.stopPropagation(); setSearch(""); void loadList(o.link); },
      }, h("span", { class: "zm-view-name", text: viewLabel(o) }), h("b", { class: o.count ? "" : "zero", text: String(o.count) })));
    })));

  const sort = h("select", { class: "zm-input zm-select zm-sort", "data-k": "sort", "aria-label": t("Ordine dei ticket"), title: t("Ordine dei ticket") },
    ...([["", t("Ordine della vista di Zammad")], ["updated", t("Aggiornati di recente")], ["updated-old", t("Aggiornati meno di recente")],
      ["created", t("Aperti di recente")], ["created-old", t("Aperti da più tempo")]] as [Sort, string][])
      .map(([value, text]) => h("option", { value, text })));
  sort.value = zm.sort;
  sort.addEventListener("change", () => {
    zm.sort = sort.value as Sort;
    localStorage.setItem("zm-sort", zm.sort);
    draw();
  });
  const box = h("div", { class: "zm-list-card" });
  const rows = rowsShown();
  const err = searching() ? zm.findErr : zm.error;
  const busy = searching() ? zm.finding && !zm.found : zm.loading && !list;
  if (err) box.append(h("div", { class: "zm-error", text: err }));
  if (rows.length > 1) box.append(h("div", { class: "zm-list-top" }, sort));
  if (busy) {
    box.append(rdmSkelRows(6));
  } else if (!rows.length) {
    box.append(h("div", { class: "zm-empty" },
      ico(ZI.inbox, 30, 1.5),
      h("b", { text: searching() ? t("Nessun ticket trovato") : t("Nessun ticket in questa vista") }),
      h("span", { text: searching() ? t("Prova con il numero del ticket o un'altra parola del titolo.") : t("Quando ne arriva uno lo vedi qui.") })));
  } else {
    const me = list?.me ?? 0;
    box.append(h("ul", { class: "zm-rows", "data-scroll": `rows:${searching() ? "q" : zm.view}`, "aria-label": t("Ticket") },
      ...rows.map((r) => h("li", {}, ticketRow(r, me)))));
  }
  if (!busy && (searching() ? zm.finding : zm.loading)) box.append(h("div", { class: "zm-loading", text: t("Aggiorno…") }));
  return h("div", { class: "zm-home" }, nav, box);
}

function ticketRow(x: ZammadRow, me: number): HTMLElement {
  const q = searching() ? zm.q.trim() : "";
  const hl = (s: string) => (q ? renderHighlight(s, q) : [s]);
  const client = rdmActive() ? x.who : "";
  return h("div", {
    class: `zm-row${zm.activeRowId === x.id ? " is-active" : ""}`,
    role: "button",
    tabindex: "0",
    "data-id": String(x.id),
    onclick: () => void openTicket(x.id, x.title),
    onkeydown: (e: Event) => { if ((e as KeyboardEvent).key === "Enter") void openTicket(x.id, x.title); },
  },
  prioIcon(x.priority),
  h("span", { class: "zm-row-main" },
    h("span", { class: "zm-row-top" },
      h("span", { class: "zm-num" }, ...hl(`#${x.number}`)),
      h("b", { class: "zm-row-title" }, ...hl(x.title || t("(senza titolo)")))),
    h("span", { class: "zm-row-sub" },
      stateBadge(x.kind, x.state),
      late(x.escalation_at, x.kind) ? lateBadge(t("In ritardo")) : null,
      x.who ? h("span", { class: "zm-who" }, ico(ZI.building, 12, 1.8), h("span", {}, ...hl(x.who))) : null,
      h("span", { class: "zm-who" }, ico(ZI.user, 12, 1.8),
        x.owner_id <= 1 ? h("em", { text: t("nessuno") }) : h("span", { class: x.owner_id === me ? "zm-me" : "", text: x.owner_id === me ? t("tu") : x.owner })),
      client ? h("button", {
        class: "link-btn rdm-link",
        text: "RDM",
        title: t("Connessioni di «{c}» in Remote Desktop Manager", { c: client }),
        onclick: (e: Event) => { e.stopPropagation(); rdmLookFor(client); },
      }) : null)),
  h("span", { class: "zm-row-side", title: when(x.updated) },
    h("span", { text: x.updated ? ago(x.updated) : "" }),
    x.articles > 0 ? h("span", { class: "zm-count" }, ico(ZI.message, 12, 1.8), h("span", { text: String(x.articles) })) : null));
}

// ── The ticket page ──────────────────────────────────────────────────────────

function ticketPage(): HTMLElement {
  const d = zm.open;
  const page = h("div", { class: "zm-page", "data-scroll": `t${zm.openId}` });
  page.append(h("button", { class: "zm-back", onclick: (e: Event) => { e.stopPropagation(); back(); } }, ico(ZI.back, 14), h("span", { text: t("Ticket") })));
  if (!d) {
    if (zm.detailError) page.append(h("div", { class: "zm-error", text: zm.detailError }));
    else page.append(h("h2", { class: "zm-title", text: zm.openTitle }), rdmSkelRows(5));
    return page;
  }
  page.append(ticketHeader(d));
  const main = h("div", { class: "zm-main" });
  const advice = adviceBox(d);
  if (advice) main.append(advice);
  main.append(thread(d), composer(d));
  const aside = h("aside", { class: "zm-aside" },
    propsCard(d), customerCard(d), tagsCard(d), similarCard(d),
    h("div", { class: "zm-more" },
      btn(t("Cronologia"), () => void openHistory(), "zm-btn ghost sm", ICONS.history),
      btn(t("Unisci…"), () => { zm.modal = { kind: "merge", into: "", busy: false, err: "" }; draw(); }, "zm-btn ghost sm", ZI.merge)));
  page.append(h("div", { class: "zm-grid" }, main, aside));
  return page;
}

function ticketHeader(d: ZammadTicket): HTMLElement {
  const st = d.states.find((s) => s.id === d.state_id);
  const client = (d.org || d.customer).trim();
  let title: HTMLElement;
  if (zm.titleEdit) {
    const input = field("title", zm.titleText, (v) => { zm.titleText = v; }, { class: "zm-input zm-title-input", "aria-label": t("Titolo del ticket") });
    input.addEventListener("keydown", (e) => { if ((e as KeyboardEvent).key === "Enter") { e.preventDefault(); void saveTitle(); } });
    input.addEventListener("blur", () => { if (zm.titleEdit) void saveTitle(); });
    frameFor(input, () => { if (input.isConnected && input.ownerDocument.activeElement !== input) { input.focus(); input.select(); } });
    title = input;
  } else {
    title = h("h2", { class: "zm-title" }, h("button", {
      class: "zm-title-btn",
      title: t("Cambia il titolo"),
      onclick: (e: Event) => { e.stopPropagation(); zm.titleEdit = true; zm.titleText = d.title; draw(); },
    }, d.title || t("(senza titolo)")));
  }
  return h("div", { class: "zm-tk-head" },
    h("div", { class: "zm-tk-head-main" },
      h("div", { class: "zm-tk-meta" },
        h("span", { class: "zm-num", text: `#${d.number}` }),
        stateBadge(d.kind, st?.name ?? ""),
        late(d.escalation_at, d.kind) ? lateBadge(t("In ritardo dal {d}", { d: when(d.escalation_at) })) : null,
        d.kind === "pending" && d.pending ? h("span", { class: "zm-wait" }, ico(ZI.alarm, 11, 2), h("span", { text: t("in attesa fino al {d}", { d: when(d.pending) }) })) : null,
        h("span", { text: `· ${t("aggiornato {a}", { a: ago(d.updated) })}`, title: when(d.updated) })),
      title),
    h("div", { class: "zm-tk-actions" },
      adviceButton(d),
      client ? btn(t("Scheda cliente"), () => openClientCard(client, { contactName: d.customer, email: d.customer_email, phone: d.customer_phone, source: "zammad" }), "zm-btn ghost") : null,
      rdmActive() && client ? btn("RDM", () => rdmLookFor(client), "zm-btn ghost", undefined, { title: t("Connessioni di «{c}» in Remote Desktop Manager", { c: client }) }) : null,
      h("button", {
        class: zm.ticketBusy ? "rdm-icon-act spinning" : "rdm-icon-act",
        title: t("Aggiorna"),
        onclick: (e: Event) => { e.stopPropagation(); void reloadTicket(); void loadAdvice(d.id); },
      }, svg(ICONS.refresh, 14, { stroke: 1.8 })),
      btn(t("In Zammad"), () => void Bridge.openUrl(d.url), "zm-btn", ZI.external)));
}

// The conversation

function thread(d: ZammadTicket): HTMLElement {
  const list = d.articles;
  // Long conversations show the first message and the last six; the rest on request.
  const hidden = !zm.showAll && list.length > 8 ? list.length - 7 : 0;
  const shown = hidden ? [list[0], ...list.slice(-6)] : list;
  const box = h("div", { class: "zm-thread", "aria-label": t("Conversazione") });
  shown.forEach((a, i) => {
    if (hidden && i === 1) {
      box.append(h("button", { class: "zm-show-more", onclick: (e: Event) => { e.stopPropagation(); zm.showAll = true; draw(); } },
        t("Mostra altri {n} messaggi", { n: hidden })));
    }
    box.append(articleCard(d, a));
  });
  if (!list.length) box.append(h("p", { class: "zm-muted", text: t("Nessun messaggio.") }));
  return box;
}

function articleCard(d: ZammadTicket, a: ZammadArticle): HTMLElement {
  const customer = a.sender === "Customer";
  const system = a.sender === "System";
  const kinds: Record<string, string> = { email: t("Email"), phone: t("Telefonata"), note: t("Nota"), web: t("Dal portale"), sms: "SMS" };
  const kindLabel = a.internal ? t("Nota interna") : kinds[a.kind] ?? a.kind;
  const kindIcon = a.internal ? ZI.lock : a.kind === "email" ? ZI.mail : a.kind === "phone" ? ZI.phone : a.kind === "note" ? ZI.note : ZI.message;
  const files = (a.attachments ?? []).filter((f) => !f.inline);
  const legacy = !a.attachments?.length ? a.files : [];
  const side = a.internal ? "internal" : customer ? "customer" : system ? "system" : "agent";
  return h("article", { class: `zm-msg ${side}` },
    h("header", { class: "zm-msg-head" },
      h("b", { text: senderName(a.from) || (customer ? d.customer || t("Cliente") : t("Agente")), title: a.from }),
      h("span", { class: "zm-msg-kind" }, ico(kindIcon, 12, 1.9), h("span", { text: kindLabel })),
      a.to && !a.internal && a.kind === "email" ? h("span", { class: "zm-msg-to", text: t("a {to}", { to: a.to }), title: a.to }) : null,
      a.time_unit ? h("span", { class: "zm-msg-kind" }, ico(ZI.clock, 12, 1.9), h("span", { text: t("{n} min", { n: a.time_unit }) })) : null,
      h("span", { class: "zm-msg-when", title: when(a.at), text: ago(a.at) })),
    a.cc ? h("p", { class: "zm-msg-cc", text: `Cc: ${a.cc}`, title: a.cc }) : null,
    articleText(d, a),
    files.length || legacy.length ? h("ul", { class: "zm-files" },
      ...files.map((f) => {
        const st = zm.attState.get(`${d.id}:${a.id}:${f.id}`);
        return h("li", {}, h("button", {
          class: st === "saved" ? "zm-file saved" : "zm-file",
          disabled: st === "saving",
          title: t("Scarica in Download e mostra in Esplora file"),
          onclick: (e: Event) => { e.stopPropagation(); void downloadAttachment(d.id, a.id, f); },
        }, clipMark(13), h("span", { class: "zm-file-name", text: f.name }), h("span", { class: "zm-muted", text: formatBytes(f.size) }),
        st === "saving" ? h("span", { text: "…" }) : st === "saved" ? svg(ICONS.check, 12, { stroke: 2 }) : ico(ZI.download, 13)));
      }),
      ...legacy.map((name) => h("li", {}, h("button", {
        class: "zm-file",
        title: t("Apri il ticket in Zammad per scaricarlo"),
        onclick: (e: Event) => { e.stopPropagation(); void Bridge.openUrl(d.url); },
      }, clipMark(13), h("span", { class: "zm-file-name", text: name }))))) : null);
}

/** The text: `[[img:ID]]` lines become the attached images; the quoted mail opens on request. */
function articleText(d: ZammadTicket, a: ZammadArticle): HTMLElement {
  const lines = (a.text || "").split("\n");
  const cut = lines.findIndex((l, i) => i > 0
    && /^(il .+ ha scritto:|on .+ wrote:|-{2,}\s*(original message|messaggio originale)|da:\s.+|from:\s.+)$/i.test(l.trim()));
  const open = zm.quoted.has(a.id);
  const body = cut > 0 && !open ? lines.slice(0, cut) : lines;
  const box = h("div", { class: "zm-msg-text" });
  let buf: string[] = [];
  const flush = () => {
    const text = buf.join("\n").replace(/^\n+|\n+$/g, "");
    if (text) box.append(h("p", { text }));
    buf = [];
  };
  for (const l of body) {
    const m = /^\[\[img:(\d+)\]\]$/.exec(l.trim());
    if (m) {
      flush();
      box.append(inlineImage(d, a, Number(m[1])));
    } else if (l.trim() === "[immagine]") {
      flush();
      box.append(h("span", { class: "zm-remote-img", title: t("Immagine remota bloccata per proteggere la privacy") },
        svg(ICONS.shield, 12, { stroke: 1.7 }), h("span", { text: t("[immagine]") })));
    } else {
      buf.push(l);
    }
  }
  flush();
  if (!box.childNodes.length) box.append(h("p", { class: "zm-muted", text: t("(nessun testo)") }));
  if (cut > 0) {
    box.append(h("button", {
      class: "zm-quote-btn",
      "aria-expanded": open ? "true" : "false",
      onclick: (e: Event) => { e.stopPropagation(); if (open) zm.quoted.delete(a.id); else zm.quoted.add(a.id); draw(); },
    }, open ? t("Nascondi il messaggio citato") : t("··· messaggio citato")));
  }
  return box;
}

function inlineImage(d: ZammadTicket, a: ZammadArticle, attId: number): HTMLElement {
  const key = `${d.id}:${a.id}:${attId}`;
  const att = (a.attachments ?? []).find((x) => x.id === attId);
  const name = att?.name || `#${attId}`;
  const cached = zm.imgCache.get(key);
  if (!cached) requestImage(d.id, a.id, attId);
  if (cached?.state === "ok" && cached.src) {
    const src = cached.src;
    return h("img", {
      class: "zm-img",
      src,
      alt: name,
      title: t("Clicca per ingrandire: {n}", { n: name }),
      onclick: (e: Event) => { e.stopPropagation(); zm.modal = { kind: "lightbox", src, name }; draw(); },
    });
  }
  if (cached?.state === "err") return h("span", { class: "zm-muted", text: t("[immagine {n} non disponibile]", { n: name }) });
  return h("span", { class: "zm-img-wait rdm-skel", "aria-label": t("Carico immagine {n}…", { n: name }) });
}

// The reply

function composer(d: ZammadTicket): HTMLElement {
  const x = draftOf(d);
  const tab = (k: Kind, label: string, icon: string) => h("button", {
    class: x.kind === k ? "zm-tab on" : "zm-tab",
    role: "tab",
    "aria-selected": x.kind === k ? "true" : "false",
    onclick: (e: Event) => { e.stopPropagation(); x.kind = k; zm.sendErr = ""; draw(); },
  }, ico(icon, 13), h("span", { text: label }));

  const mail = x.kind === "email";
  const { el: text, box } = editorOf(d, x);
  text.classList.toggle("note", x.kind === "note");
  text.classList.toggle("mail", mail);
  box.classList.toggle("mail-paper", mail);
  box.classList.toggle("on-theme", mail);
  box.style.fontSize = mail && sizeOf(x) ? `${sizeOf(x)}px` : "";
  box.style.color = mail ? State.settings.integrationConfig.zammadColor ?? "" : "";
  box.dataset.placeholder = x.kind === "note" ? t("Nota visibile solo ai collaboratori…") : mail ? t("Risposta al cliente…") : t("Cosa vi siete detti al telefono…");
  if (mail) void loadSigns(d);

  const total = x.files.reduce((n, f) => n + f.size, 0);
  const tooBig = total > MAX_UPLOAD;
  const picker = h("input", { type: "file", multiple: true, hidden: true });
  picker.addEventListener("change", () => {
    x.files = [...x.files, ...Array.from(picker.files ?? [])];
    picker.value = "";
    draw();
  });
  const label = zm.sending ? t("Invio…") : x.kind === "email" ? t("Invia email") : x.kind === "phone" ? t("Registra") : t("Aggiungi nota");
  const sendBtn = btn(label, () => void send(), "zm-btn primary zm-send", ZI.send, { "data-send": "1" });
  sendBtn.disabled = zm.sending || (blankMail(x.html) && !x.files.length) || tooBig;

  return h("section", { class: "zm-panel zm-compose" },
    h("div", { class: "zm-compose-top" },
      h("div", { class: "zm-tabs", role: "tablist", "aria-label": t("Tipo di risposta") },
        tab("note", t("Nota interna"), ZI.lock),
        tab("email", t("Email al cliente"), ZI.mail),
        tab("phone", t("Telefonata"), ZI.phone)),
      btn(t("Risposte pronte"), () => void openModules(), "zm-btn ghost sm", ZI.message)),
    x.kind === "email" ? h("div", { class: "zm-mailfields" },
      ...replyWay(d, x),
      h("span", { text: t("A") }), field("to", x.to, (v) => { x.to = v; keepDraft(d.id); }, { "aria-label": t("Destinatario"), placeholder: t("email del cliente") }),
      h("span", { text: "Cc" }), field("cc", x.cc, (v) => { x.cc = v; keepDraft(d.id); }, { "aria-label": t("Copia a"), placeholder: t("facoltativo") }),
      h("span", { text: t("Oggetto") }), field("subject", x.subject, (v) => { x.subject = v; keepDraft(d.id); }, { "aria-label": t("Oggetto") })) : null,
    text,
    mail ? mailLook(d, x) : null,
    x.files.length ? h("ul", { class: "zm-files" }, ...x.files.map((f, i) => h("li", { class: "zm-file static" },
      clipMark(12), h("span", { class: "zm-file-name", text: f.name }), h("span", { class: "zm-muted", text: formatBytes(f.size) }),
      h("button", { class: "zm-x", title: t("Togli {n}", { n: f.name }), onclick: (e: Event) => { e.stopPropagation(); x.files.splice(i, 1); draw(); } }, ico(ZI.x, 12, 2))))) : null,
    tooBig ? h("p", { class: "zm-error", text: t("Gli allegati superano 20 MB.") }) : null,
    h("div", { class: "zm-compose-foot" },
      picker,
      btn(t("Allega"), () => picker.click(), "zm-btn ghost sm", ICONS.clip),
      h("label", { class: "zm-minutes", title: t("Tempo contabilizzato nel ticket di Zammad") },
        ico(ZI.clock, 14),
        field("minutes", x.minutes, (v) => { x.minutes = v.replace(/[^\d.,]/g, ""); }, { inputmode: "decimal", placeholder: "0", "aria-label": t("Minuti di lavoro") }),
        h("span", { text: t("minuti") })),
      h("span", { class: "zm-keys", text: t("Ctrl+Invio") }),
      sendBtn),
    zm.sendErr ? h("div", { class: "zm-error", text: zm.sendErr }) : null);
}

/** The editor of this ticket's reply: made once, moved by the redraws. */
function editorOf(d: ZammadTicket, x: Draft): RichEdit {
  if (zm.editor?.id === d.id) return zm.editor.edit;
  const edit = richEdit(x.html, {
    key: "text", label: t("Messaggio"), colors: true,
    onInput: (html) => {
      const y = draftOf(d);
      const had = blankMail(y.html);
      y.html = html;
      if (had !== blankMail(html)) syncSend();
      keepDraft(d.id);
    },
    onLost: (msg) => say(msg, true),
  });
  edit.box.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) { e.preventDefault(); void send(); }
  });
  zm.editor = { id: d.id, edit };
  return edit;
}

const addresses = (list: string) => list.split(/[,;]/).map((a) => a.trim()).filter(Boolean);

/** «Rispondi» or «Rispondi a tutti»: the other addresses of the customer's last email, in Cc. */
function replyWay(d: ZammadTicket, x: Draft): (Node | null)[] {
  const others = d.reply_all ?? [];
  if (!others.length) return [];
  const cc = addresses(x.cc);
  const to = addresses(x.to.toLowerCase());
  const has = (a: string) => cc.some((c) => c.toLowerCase() === a) || to.includes(a);
  const all = others.every(has);
  const go = (every: boolean) => {
    const mine = cc.filter((c) => !others.includes(c.toLowerCase()));
    x.cc = [...mine, ...(every ? others.filter((a) => !to.includes(a)) : [])].join(", ");
    keepDraft(d.id);
    draw();
  };
  const one = (on: boolean, label: string, every: boolean) => h("button", {
    class: on ? "zm-tab on" : "zm-tab", type: "button", "aria-pressed": String(on),
    onclick: (e: Event) => { e.stopPropagation(); go(every); },
  }, h("span", { text: label }));
  return [h("span"), h("div", { class: "zm-reply-way" },
    h("div", { class: "zm-tabs" }, one(!all, t("Rispondi"), false), one(all, t("Rispondi a tutti (+{n})", { n: others.length }), true)),
    all ? null : h("span", { class: "zm-muted", text: t("in copia nell'ultima email: {a}", { a: others.join(", ") }) }))];
}

/** Under the text of an email: its size and the signature it ends with. */
function mailLook(d: ZammadTicket, x: Draft): HTMLElement {
  const pick = <T extends string>(k: string, label: string, value: T, opts: [T, string][], set: (v: T) => void) => {
    const s = h("select", { class: "zm-input zm-select", "data-k": k, "aria-label": label },
      ...opts.map(([v, text]) => h("option", { value: v, text })));
    s.value = value;
    s.addEventListener("change", () => { set(s.value as T); keepDraft(d.id); draw(); });
    return h("label", { class: "zm-look" }, h("span", { text: label }), s);
  };
  const signs = zm.signs?.data;
  const html = cleanMail(signOf(x, signs).html).html;
  const sizes = [0, 12, 13, 14, 15, 16, 18, 20];
  const size = sizeOf(x);
  const kind = signKind(x);
  if (!sizes.includes(size)) sizes.push(size);
  const settings = h("button", { class: "link-btn", type: "button", text: t("Firma e caratteri…"), onclick: (e: Event) => { e.stopPropagation(); zm.openSettings(); } });
  return h("div", { class: "zm-signature" },
    h("div", { class: "zm-looks" },
      pick("size", t("Dimensione"), String(size), sizes.map((n) => [String(n), n ? `${n} px` : t("Di Zammad")]), (v) => { x.size = Number(v); }),
      pick("sign", t("Firma"), kind, [["zammad", t("Del gruppo in Zammad")], ["mine", t("La mia")], ["none", t("Senza firma")]], (v) => { x.sign = v; }),
      settings),
    kind === "none" ? null
      : html ? h("div", { class: "mail-paper on-theme zm-sign-paper", html })
      : h("p", { class: "zm-muted", text: zm.signs?.err ? t("Firma non letta: {e}", { e: zm.signs.err })
        : !signs ? t("Leggo la firma…")
        : kind === "mine" ? t("Non hai ancora scritto la tua firma: aprila da «Firma e caratteri…».")
        : t("Questo gruppo non ha una firma in Zammad.") }));
}

/** The send button follows the text without a redraw. */
function syncSend() {
  const d = zm.open;
  const b = zm.el?.querySelector<HTMLButtonElement>("[data-send]");
  if (!d || !b) return;
  const x = draftOf(d);
  b.disabled = zm.sending || (blankMail(x.html) && !x.files.length) || x.files.reduce((n, f) => n + f.size, 0) > MAX_UPLOAD;
}

// The column on the right

function panel(title: string, body: (Node | null)[], actions?: (Node | null)[], icon?: string): HTMLElement {
  const acts = (actions ?? []).filter(Boolean);
  return h("section", { class: "zm-panel" },
    h("header", { class: "zm-panel-head" },
      icon ? ico(icon, 13) : null,
      h("b", { text: title }),
      acts.length ? h("span", { class: "zm-panel-actions" }, ...acts) : null),
    h("div", { class: "zm-panel-body" }, ...body));
}

function labeled(label: string, control: Node, icon?: string): HTMLElement {
  return h("label", { class: "zm-field" }, h("span", {}, icon ? ico(icon, 11, 2) : null, label), control);
}

function propsCard(d: ZammadTicket): HTMLElement {
  if (!zm.props) zm.props = propsOf(d);
  const p = zm.props;
  const busy = zm.propsBusy;
  const pendingState = d.states.find((s) => s.id === p.state)?.kind === "pending";
  const dirty = propsDirty(d);
  const closed = d.states.find((s) => s.kind === "closed");
  let pending: HTMLElement | null = null;
  if (pendingState) {
    const input = h("input", { class: "zm-input", type: "datetime-local", "data-k": "pending" });
    input.value = p.pending;
    input.disabled = busy;
    input.addEventListener("change", () => { p.pending = input.value; draw(); });
    pending = labeled(t("In attesa fino al"), input, ZI.alarm);
  }
  return panel(t("Ticket"), [
    labeled(t("Stato"), select("state", d.states, p.state, (v) => {
      p.state = v;
      if (d.states.find((s) => s.id === v)?.kind === "pending" && !p.pending) p.pending = tomorrowNine();
      draw();
    }, (o) => stateLabel(o.name), busy)),
    pending,
    d.priorities.length ? labeled(t("Priorità"), select("prio", d.priorities, p.prio, (v) => { p.prio = v; draw(); }, (o) => prioLabel(o.name), busy)) : null,
    d.groups.length ? labeled(t("Gruppo"), select("group", d.groups, p.group, (v) => { p.group = v; draw(); }, undefined, busy)) : null,
    labeled(t("Responsabile"), select("owner", d.owners, p.owner, (v) => { p.owner = v; draw(); },
      (o) => (o.id === d.me ? t("{n} (tu)", { n: o.name }) : o.name), busy)),
    p.group !== d.group_id ? h("p", { class: "zm-muted", text: t("I responsabili ammessi nel nuovo gruppo li controlla Zammad al salvataggio.") }) : null,
    zm.propsErr ? h("div", { class: "zm-error", text: zm.propsErr }) : null,
    dirty ? h("div", { class: "zm-save-row" },
      btn(t("Annulla"), () => { zm.props = propsOf(d); zm.propsErr = ""; draw(); }, "zm-btn ghost sm", undefined, { disabled: busy }),
      btn(busy ? t("Salvo…") : t("Salva"), () => saveProps(), "zm-btn primary sm", undefined, { disabled: busy })) : null,
    h("dl", { class: "zm-facts" },
      h("dt", { text: t("Creato") }), h("dd", { text: when(d.created), title: ago(d.created) }),
      d.time_unit > 0 ? h("dt", { text: t("Tempo") }) : null,
      d.time_unit > 0 ? h("dd", { text: t("{n} min contabilizzati", { n: d.time_unit.toLocaleString() }) }) : null),
  ], [
    d.owner_id !== d.me && d.me > 1 ? btn(t("Prendilo tu"), () => void saveTicket({ owner_id: d.me }, t("Ora è tuo")), "zm-btn ghost sm", undefined, { disabled: busy }) : null,
    closed && d.kind !== "closed" ? btn(t("Chiudi"), () => void saveTicket({ state_id: closed.id }, t("Ticket chiuso")), "zm-btn ghost sm", undefined, { disabled: busy }) : null,
  ]);
}

function copyLink(value: string, icon: string, what: string): HTMLElement {
  return h("button", {
    class: "zm-contact",
    title: t("Copia: {v}", { v: value }),
    onclick: (e: Event) => { e.stopPropagation(); void rdmCopyText(value, t("{l} copiato", { l: what }), (msg) => say(msg)); },
  }, ico(icon, 13), h("span", { text: value }));
}

function customerCard(d: ZammadTicket): HTMLElement {
  const client = (d.org || d.customer).trim();
  return panel(t("Cliente"), [
    h("p", { class: "zm-cust-name", text: d.customer || "—" }),
    d.org ? h("p", { class: "zm-cust-line" }, ico(ZI.building, 13), h("span", { text: d.org })) : null,
    d.customer_email ? copyLink(d.customer_email, ZI.mail, t("Email")) : null,
    d.customer_phone ? copyLink(d.customer_phone, ZI.phone, t("Telefono")) : null,
  ], client ? [
    btn(t("Scheda cliente"), () => openClientCard(client, { contactName: d.customer, email: d.customer_email, phone: d.customer_phone, source: "zammad" }), "zm-btn ghost sm"),
  ] : undefined);
}

function tagsCard(d: ZammadTicket): HTMLElement {
  const add = field("tag", zm.tagText, (v) => { zm.tagText = v; }, { class: "zm-input zm-tag-input", placeholder: t("+ tag"), "aria-label": t("Aggiungi un tag") });
  add.addEventListener("keydown", (e) => {
    const k = (e as KeyboardEvent).key;
    if (k === "Enter" || k === ",") {
      e.preventDefault();
      const v = zm.tagText;
      zm.tagText = "";
      void changeTag(v, false);
    }
  });
  return panel(t("Tag"), [h("div", { class: "zm-tags" },
    ...d.tags.map((tag) => h("span", { class: "zm-tag" },
      h("span", { text: tag }),
      h("button", { class: "zm-x", title: t("Togli il tag {t}", { t: tag }), onclick: (e: Event) => { e.stopPropagation(); void changeTag(tag, true); } }, ico(ZI.x, 11, 2)))),
    add)], undefined, ZI.tag);
}

function similarCard(d: ZammadTicket): HTMLElement | null {
  const s = zm.similar?.id === d.id ? zm.similar : null;
  if (!s || (s.rows && !s.rows.length)) return null;
  return panel(t("Ticket simili"), s.rows
    ? [h("ul", { class: "zm-similar" }, ...s.rows.map((r) => h("li", {}, h("button", {
      class: "zm-similar-row",
      onclick: (e: Event) => { e.stopPropagation(); void openTicket(r.id, r.title); },
    },
    h("span", { class: "zm-similar-title" }, h("span", { class: "zm-num", text: `#${r.number}` }), ` ${r.title}`),
    h("span", { class: "zm-similar-sub" }, stateBadge(r.kind, r.state), h("span", { text: r.who }))))))]
    : [h("p", { class: "zm-muted", text: t("Cerco…") })]);
}

// ── «Consiglio IA» (ticket_advice.rs) ────────────────────────────────────────

function adviceButton(d: ZammadTicket): HTMLElement {
  const title = `#${d.number} ${d.title}`;
  const current = zm.advice?.id === d.id ? zm.advice.current : null;
  if (current) {
    return btn(t("Parlane in chat"), () => zm.prepare({ id: d.id, title, url: d.url, mode: "talk", advice: current.text }), "zm-btn ghost", undefined,
      { title: t("La chat con il ticket e il consiglio attuale, per chiedere di più") });
  }
  return btn(t("💡 Consiglio IA"), () => {
    zm.adviceAsked = d.id;
    zm.prepare({ id: d.id, title, url: d.url, mode: "advice" });
  }, "zm-btn ghost", undefined, { title: t("Si apre la chat con il ticket, la pagina del cliente e i ticket simili: la risposta resta qui come consiglio del ticket e si aggiorna quando arrivano messaggi nuovi") });
}

const WHY: Record<string, string> = { chat: t("dalla chat"), news: t("con le novità"), manual: t("aggiornato a mano") };

function adviceBox(d: ZammadTicket): HTMLElement | null {
  const a = zm.advice?.id === d.id ? zm.advice : null;
  if (!a?.current && !a?.updating) {
    return zm.adviceAsked === d.id
      ? h("div", { class: "zm-advice wait" }, h("span", { text: t("💡 La chat sta scrivendo il consiglio: resta qui quando ha risposto.") }))
      : null;
  }
  const link = (text: string, fn: () => void, title?: string) =>
    h("button", { class: "link-btn", text, title: title ?? "", onclick: (e: Event) => { e.stopPropagation(); fn(); } });
  const box = h("div", { class: "zm-advice" });
  const cur = a.current;
  const sub = a.updating ? t("aggiorno con le novità…") : cur ? [cur.at, WHY[cur.why] ?? ""].filter(Boolean).join(" · ") : "";
  box.append(h("div", { class: "zm-advice-head" },
    h("button", {
      class: "link-btn zm-advice-title",
      text: `${zm.adviceOpen ? "▾" : "▸"} ${t("💡 Consiglio IA")}`,
      onclick: (e: Event) => { e.stopPropagation(); zm.adviceOpen = !zm.adviceOpen; draw(); },
    }),
    h("span", { class: "zm-advice-sub", text: sub }),
    h("span", { class: "zm-grow" }),
    a.updating ? null : link(t("Aggiorna"), () => { void Bridge.ticketAdviceRefresh(d.id).then(() => loadAdvice(d.id)); },
      t("Riscrive il consiglio adesso, con i messaggi di oggi (si aggiorna da solo quando arrivano messaggi nuovi)")),
    a.history.length ? link(zm.adviceHistory ? t("Nascondi lo storico") : t("Storico ({n})", { n: a.history.length }), () => {
      zm.adviceHistory = !zm.adviceHistory;
      draw();
    }) : null));
  if (a.error) box.append(h("div", { class: "zm-error", text: t("Aggiornamento non riuscito: {e}", { e: a.error }) }));
  if (zm.adviceOpen && cur) {
    box.append(h("div", { class: zm.adviceFull ? "zm-advice-text" : "zm-advice-text folded", text: cur.text }));
    if (!zm.adviceFull && (cur.text.split("\n").length > 8 || cur.text.length > 700)) {
      box.append(link(t("Mostra tutto"), () => { zm.adviceFull = true; draw(); }));
    }
  }
  if (zm.adviceHistory) {
    const list = h("div", { class: "zm-advice-history" });
    for (const v of a.history) {
      list.append(h("details", { class: "zm-advice-old" },
        h("summary", { text: [v.at, WHY[v.why] ?? "", t("{n} messaggi", { n: v.articles })].filter(Boolean).join(" · ") }),
        h("div", { class: "zm-advice-text", text: v.text })));
    }
    box.append(list);
  }
  return box;
}

// ── Windows over the card ────────────────────────────────────────────────────

function sheet(title: string, body: (Node | null)[], foot?: (Node | null)[], wide = false): HTMLElement {
  return h("div", {
    class: "zm-overlay",
    onclick: (e: Event) => { if (e.target === e.currentTarget) { zm.modal = null; draw(); } },
  }, h("div", { class: wide ? "zm-sheet wide" : "zm-sheet", role: "dialog", "aria-label": title },
    h("header", { class: "zm-sheet-head" },
      h("b", { text: title }),
      h("button", { class: "zm-x", title: t("Chiudi"), onclick: (e: Event) => { e.stopPropagation(); zm.modal = null; draw(); } }, ico(ZI.x, 14, 2))),
    h("div", { class: "zm-sheet-body", "data-scroll": "sheet" }, ...body),
    foot?.length ? h("footer", { class: "zm-sheet-foot" }, ...foot) : null));
}

/** Focus on the first field of a window just opened (not when something inside already has it). */
function focusFirst(input: HTMLElement) {
  frameFor(input, () => {
    if (input.isConnected && !input.closest(".zm-sheet")?.contains(input.ownerDocument.activeElement)) input.focus();
  });
}

function modal(): HTMLElement | null {
  const m = zm.modal;
  const d = zm.open;
  if (!m) return null;
  if (m.kind === "lightbox") {
    return h("div", { class: "zm-lightbox", onclick: () => { zm.modal = null; draw(); } },
      h("div", { class: "zm-lightbox-bar", onclick: (e: Event) => e.stopPropagation() },
        h("span", { class: "zm-lightbox-name", text: m.name }),
        h("button", { class: "rdm-icon-act", title: t("Chiudi"), onclick: () => { zm.modal = null; draw(); } }, svg(ICONS.xmark, 13))),
      h("img", { class: "zm-lightbox-img", src: m.src, alt: m.name, onclick: (e: Event) => e.stopPropagation() }));
  }
  if (m.kind === "new") return newTicketSheet();
  if (!d) return null;
  if (m.kind === "email") {
    const x = draftOf(d);
    const go = btn(t("Invia"), () => void send(true), "zm-btn primary", ZI.send);
    focusFirst(go);
    return sheet(t("Inviare l'email al cliente?"), [
      h("p", { text: t("Zammad la invia subito a {to}.", { to: x.to }) }),
      x.cc.trim() ? h("p", { text: t("In copia (Cc): {cc}", { cc: x.cc }) }) : null,
      h("p", { class: "zm-muted", text: t("Oggetto: {o}", { o: x.subject }) }),
      h("div", { class: "mail-paper zm-mail-preview", html: mailOf(x) }),
      x.files.length ? h("p", { class: "zm-muted", text: t("Allegati: {n}", { n: x.files.map((f) => f.name).join(", ") }) }) : null,
    ], [btn(t("Annulla"), () => { zm.modal = null; draw(); }, "zm-btn ghost"), go], true);
  }
  if (m.kind === "modules") {
    const q = m.q.trim().toLowerCase();
    const list = (zm.modules ?? []).filter((x) => `${x.name} ${x.keywords} ${x.text}`.toLowerCase().includes(q));
    const search = field("modules-q", m.q, (v) => { m.q = v; draw(); }, { placeholder: t("Cerca…"), "aria-label": t("Cerca una risposta pronta") });
    focusFirst(search);
    return sheet(t("Risposte pronte di Zammad"), [
      search,
      zm.modulesErr ? h("div", { class: "zm-error", text: zm.modulesErr }) : null,
      !zm.modules && !zm.modulesErr ? rdmSkelRows(3) : null,
      zm.modules && !list.length ? h("p", { class: "zm-muted", text: q ? t("Nessuna risposta pronta trovata.") : t("Nessuna risposta pronta: si creano in Zammad (Gestione → Moduli di testo).") }) : null,
      h("ul", { class: "zm-pick" }, ...list.map((x) => h("li", {}, h("button", {
        class: "zm-pick-row",
        onclick: (e: Event) => { e.stopPropagation(); pickModule(x); },
      }, h("b", { text: x.name }), h("span", { text: x.text }))))),
    ], undefined, true);
  }
  if (m.kind === "history") {
    const hs = zm.history?.id === d.id ? zm.history : null;
    return sheet(t("Cronologia del ticket"), [
      hs?.err ? h("div", { class: "zm-error", text: hs.err }) : null,
      !hs?.lines && !hs?.err ? rdmSkelRows(4) : null,
      hs?.lines && !hs.lines.length ? h("p", { class: "zm-muted", text: t("Nessuna modifica.") }) : null,
      h("ul", { class: "zm-history" }, ...(hs?.lines ?? []).map((l) => h("li", {},
        h("span", { class: "zm-muted", text: l.at ? when(l.at) : "" }),
        h("span", {}, l.who ? h("b", { text: `${l.who} ` }) : null, historyText(l.what))))),
    ], undefined, true);
  }
  if (m.kind === "merge") {
    const into = field("merge", m.into, (v) => { m.into = v; syncMerge(); }, { placeholder: t("Numero del ticket di destinazione"), "aria-label": t("Numero del ticket di destinazione") });
    into.addEventListener("keydown", (e) => { if ((e as KeyboardEvent).key === "Enter") { e.preventDefault(); void merge(); } });
    focusFirst(into);
    const go = btn(m.busy ? t("Unisco…") : t("Unisci"), () => void merge(), "zm-btn danger", ZI.merge, { "data-merge": "1" });
    go.disabled = m.busy || !m.into.trim();
    return sheet(t("Unisci #{n} in un altro ticket", { n: d.number }), [
      h("p", { text: t("Questo ticket viene chiuso come «unito» e la conversazione passa all'altro. Non si può annullare.") }),
      into,
      m.err ? h("div", { class: "zm-error", text: m.err }) : null,
    ], [btn(t("Annulla"), () => { zm.modal = null; draw(); }, "zm-btn ghost"), go]);
  }
  return null;
}

function syncMerge() {
  const m = zm.modal;
  const b = zm.el?.querySelector<HTMLButtonElement>("[data-merge]");
  if (b && m?.kind === "merge") b.disabled = m.busy || !m.into.trim();
}

/** History lines readable: dates and Zammad's state names in words. */
function historyText(what: string): string {
  const dated = what.replace(/\d{4}-\d\d-\d\dT[\d:.]+Z?/g, (iso) => when(iso));
  const m = /^(.+?): (.*?)(?: → (.*))?$/.exec(dated);
  if (!m || m[1] !== t("stato")) return dated;
  return m[3] ? `${m[1]}: ${stateLabel(m[2])} → ${stateLabel(m[3])}` : `${m[1]}: ${stateLabel(m[2])}`;
}

function newTicketSheet(): HTMLElement {
  const f = nt.form;
  const ready = () => !!nt.title.trim() && !!nt.text.trim() && (!!nt.contact || nt.newCustomer) && !!nt.group;
  const sync = () => {
    const b = zm.el?.querySelector<HTMLButtonElement>("[data-create]");
    if (b) b.disabled = nt.busy || !ready();
  };
  let contact: HTMLElement;
  if (nt.contact) {
    contact = h("div", { class: "zm-chosen" },
      h("span", {}, h("b", { text: nt.contact.name }), h("small", { text: [nt.contact.email, nt.contact.org_name].filter(Boolean).join(" · ") })),
      btn(t("Cambia"), () => { nt.contact = null; draw(); }, "zm-btn ghost sm"));
  } else if (nt.newCustomer) {
    contact = h("div", { class: "zm-newcust" },
      field("nc-first", nt.nc.firstname, (v) => { nt.nc.firstname = v; }, { placeholder: t("Nome"), "aria-label": t("Nome") }),
      field("nc-last", nt.nc.lastname, (v) => { nt.nc.lastname = v; }, { placeholder: t("Cognome"), "aria-label": t("Cognome") }),
      field("nc-email", nt.nc.email, (v) => { nt.nc.email = v; }, { placeholder: t("Email"), "aria-label": t("Email") }),
      field("nc-phone", nt.nc.phone, (v) => { nt.nc.phone = v; }, { placeholder: t("Telefono"), "aria-label": t("Telefono") }),
      field("nc-org", nt.nc.organization, (v) => { nt.nc.organization = v; }, { class: "zm-input wide", placeholder: t("Organizzazione (come si chiama in Zammad, facoltativa)"), "aria-label": t("Organizzazione") }),
      h("button", { class: "link-btn wide", text: t("← cerca tra i clienti di Zammad"), onclick: (e: Event) => { e.stopPropagation(); nt.newCustomer = false; draw(); } }));
  } else {
    const q = field("nt-q", nt.q, (v) => { nt.q = v; findContacts(); }, { placeholder: t("Nome, email o azienda"), "aria-label": t("Cliente") });
    focusFirst(q);
    contact = h("div", {}, q,
      nt.contacts ? h("ul", { class: "zm-pick small" },
        ...nt.contacts.map((c) => h("li", {}, h("button", {
          class: "zm-pick-row",
          onclick: (e: Event) => { e.stopPropagation(); nt.contact = c; draw(); },
        }, h("b", { text: c.name }), h("span", { text: [c.email, c.org_name].filter(Boolean).join(" · ") })))),
        nt.contacts.length ? null : h("li", { class: "zm-muted", text: t("Nessuno: crea un nuovo cliente.") })) : null);
  }

  const kinds: [Kind, string][] = [["phone", t("Telefonata ricevuta")], ["email", t("Email al cliente")], ["note", t("Nota interna")]];
  const picker = h("input", { type: "file", multiple: true, hidden: true });
  picker.addEventListener("change", () => { nt.files = [...nt.files, ...Array.from(picker.files ?? [])]; picker.value = ""; draw(); });
  const assign = h("input", { type: "checkbox" });
  assign.checked = nt.assignMe;
  assign.addEventListener("change", () => { nt.assignMe = assign.checked; });
  const sign = h("input", { type: "checkbox" });
  sign.checked = nt.sign;
  sign.addEventListener("change", () => { nt.sign = sign.checked; });
  const create = btn(nt.busy ? t("Creo…") : t("Crea il ticket"), () => void createTicket(), "zm-btn primary", undefined, { "data-create": "1" });
  create.disabled = nt.busy || !ready();

  return sheet(t("Nuovo ticket in Zammad"), [
    nt.formErr ? h("div", { class: "zm-error", text: nt.formErr }) : null,
    h("div", { class: "zm-field" },
      h("span", {}, ico(ZI.user, 11, 2), t("Cliente"),
        !nt.contact && !nt.newCustomer ? h("button", { class: "link-btn zm-field-hint", text: t("+ nuovo cliente"), onclick: (e: Event) => { e.stopPropagation(); nt.newCustomer = true; draw(); } }) : null),
      contact),
    labeled(t("Titolo"), field("nt-title", nt.title, (v) => { nt.title = v; sync(); }, { placeholder: t("Di cosa si tratta") })),
    h("div", { class: "zm-two" },
      labeled(t("Gruppo"), select("nt-group", f?.groups ?? [], nt.group, (v) => { nt.group = v; sync(); })),
      labeled(t("Priorità"), select("nt-prio", f?.priorities ?? [], nt.prio, (v) => { nt.prio = v; }, (o) => prioLabel(o.name)))),
    h("div", { class: "zm-field" },
      h("span", {}, t("Primo messaggio")),
      h("div", { class: "zm-radios", role: "radiogroup", "aria-label": t("Tipo del primo messaggio") }, ...kinds.map(([k, label]) => {
        const r = h("input", { type: "radio", name: "zm-nt-kind" });
        r.checked = nt.kind === k;
        r.addEventListener("change", () => { nt.kind = k; draw(); });
        return h("label", {}, r, h("span", { text: label }));
      })),
      field("nt-text", nt.text, (v) => { nt.text = v; sync(); }, { class: "zm-input zm-text", "aria-label": t("Testo del primo messaggio") }, true)),
    h("div", { class: "zm-compose-foot" },
      picker,
      btn(t("Allega"), () => picker.click(), "zm-btn ghost sm", ICONS.clip),
      ...nt.files.map((file, i) => h("span", { class: "zm-file static" }, h("span", { class: "zm-file-name", text: file.name }),
        h("button", { class: "zm-x", title: t("Togli {n}", { n: file.name }), onclick: (e: Event) => { e.stopPropagation(); nt.files.splice(i, 1); draw(); } }, ico(ZI.x, 11, 2)))),
      h("label", { class: "zm-check" }, assign, h("span", { text: t("Assegna a me") })),
      nt.kind === "email" && (State.settings.integrationConfig.zammadSign ?? "") !== "none"
        ? h("label", { class: "zm-check" }, sign, h("span", { text: t("Con la firma") })) : null),
    nt.err ? h("div", { class: "zm-error", text: nt.err }) : null,
  ], [btn(t("Annulla"), () => { zm.modal = null; draw(); }, "zm-btn ghost"), create], true);
}
