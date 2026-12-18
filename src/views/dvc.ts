// Devolutions Cloud inside the RDM card (src-tauri/src/dvc.rs): vault pills,
// lightweight folder tree rail, flat center list with shaded gradient icon
// boxes and animated shimmer while loading, right detail pane (pop-in drawer
// when narrow), favorites and recents (integrationConfig.rdmPins and rdmRecent,
// never secrets), and preview-confirmed creation forms.
// Passwords are never stored in DOM or settings: «Copia password (30 s)» uses
// Rust's private 30s clipboard, and «Mostra» asks Rust for a 30s reveal.

import { h, clear, svg, drainBar } from "./dom";
import { ICONS } from "./icons";
import { State } from "../core/state";
import { Bridge, type DvcBrowse, type DvcDetails, type DvcItem, type DvcOutcome, type DvcQrScan } from "../core/bridge";
import { t } from "../core/i18n";
import { frameFor } from "../core/motion";
import { Sound } from "../core/sound";
import { openClientCard } from "./clientcard";
import {
  dvcToRef,
  getDvcPins,
  getDvcRecents,
  isPinnedRef,
  kindInfo,
  rdmCopyText,
  rdmFolderTail,
  rdmHoverBtn,
  rdmSkelRows,
  rdmTag,
  rdmToneBox,
  recordDvcRecent,
  renderHighlight,
  togglePinRef,
  forgetRef,
} from "./rdm";

/** Types written by dvc.rs new_entry (KINDS); cred and list have their own commands. */
type EntryKind = "otp" | "code" | "note" | "email" | "wifi" | "asset" | "rdp" | "ssh" | "web";
/** An entry being changed («Modifica»): which one, and where it is. */
type EditOf = { vault: string; id: string; folder: string };
type Form =
  | { kind: "pick" }
  | { kind: "cred"; name: string; user: string; domain: string; password: string; description: string; edit?: EditOf }
  | { kind: "list"; name: string; recurse: boolean }
  | { kind: "other"; name: string; description: string; edit: EditOf }
  | { kind: EntryKind; name: string; f: Record<string, string>; secret: string; description: string; edit?: EditOf };

/** The «+ Nuova voce» choices: label, and the (kind, cred, sub) that draws its icon. */
const NEW_KINDS: { kind: Exclude<Form["kind"], "pick" | "other">; group: "cred" | "info" | "conn"; label: () => string; hint: () => string; icon: [string, string, string] }[] = [
  { kind: "cred", group: "cred", label: () => t("Credenziale"), hint: () => t("utente e password"), icon: ["Credential", "", ""] },
  { kind: "list", group: "cred", label: () => t("Lista password"), hint: () => t("unisce quelle della cartella"), icon: ["Credential", "PasswordList", ""] },
  { kind: "otp", group: "cred", label: () => "OTP", hint: () => t("codice a 6 cifre"), icon: ["Credential", "OTP", "OTP"] },
  { kind: "code", group: "cred", label: () => t("Codice di accesso"), hint: () => t("PIN, allarme, porta"), icon: ["Credential", "AccessCode", "AccessCode"] },
  { kind: "note", group: "info", label: () => t("Nota sicura"), hint: () => t("testo nascosto"), icon: ["DataEntry", "", "SecureNote"] },
  { kind: "email", group: "info", label: () => t("Account email"), hint: () => t("indirizzo e password"), icon: ["DataEntry", "", "EmailAccount"] },
  { kind: "wifi", group: "info", label: () => "Wi-Fi", hint: () => t("rete e password"), icon: ["DataEntry", "", "Wifi"] },
  { kind: "asset", group: "info", label: () => t("Risorsa IT"), hint: () => t("apparato, con note"), icon: ["DataEntry", "", "ITAsset"] },
  { kind: "rdp", group: "conn", label: () => "RDP", hint: () => t("desktop remoto"), icon: ["RDPConfigured", "", ""] },
  { kind: "ssh", group: "conn", label: () => "SSH", hint: () => t("terminale"), icon: ["SSHShell", "", ""] },
  { kind: "web", group: "conn", label: () => t("Sito web"), hint: () => t("indirizzo e accesso"), icon: ["WebBrowser", "", ""] },
];

function startForm(kind: Exclude<Form["kind"], "pick" | "other">) {
  dv.preview = null;
  dv.error = "";
  dv.qr = { busy: false, found: null, error: "" };
  dv.form = kind === "cred"
    ? { kind, name: "", user: "", domain: "", password: "", description: "" }
    : kind === "list"
      ? { kind, name: t("Lista Password"), recurse: false }
      : { kind, name: "", f: {}, secret: "", description: "" };
  draw();
  State.notify();
  requestAnimationFrame(() => (dv.ws?.querySelector(".dvc-form input, .dvc-form textarea") as HTMLElement | null)?.focus());
}

/** «Modifica»: the entry's values as they are now (never a secret) in the same form as a new one. */
async function startEdit(e: DvcItem) {
  if (dv.editLoading) return;
  dv.editLoading = e.id;
  dv.preview = null;
  dv.error = "";
  dv.result = null;
  dv.qr = { busy: false, found: null, error: "" };
  draw();
  try {
    const v = await Bridge.dvcEditValues(e.vault, e.id);
    const edit: EditOf = { vault: e.vault, id: e.id, folder: e.folder };
    const fields = v.fields ?? {};
    dv.form = v.kind === "cred"
      ? { kind: "cred", name: v.name, user: fields.user ?? "", domain: fields.domain ?? "", password: "", description: v.description, edit }
      : (NEW_KINDS.some((k) => k.kind === v.kind) && v.kind !== "list")
        ? { kind: v.kind as EntryKind, name: v.name, f: { ...fields }, secret: "", description: v.description, edit }
        : { kind: "other", name: v.name, description: v.description, edit };
  } catch (err) {
    Sound.play("error");
    dv.editLoading = "";
    dvcSay(errText(err));
    return;
  }
  dv.editLoading = "";
  draw();
  State.notify();
  requestAnimationFrame(() => (dv.ws?.querySelector(".dvc-form input, .dvc-form textarea") as HTMLElement | null)?.focus());
}

/** How long a password shown with «Mostra» stays visible. */
const SHOW_MS = 30_000;

const dv = {
  ws: null as HTMLElement | null,
  onHeaderSync: null as (() => void) | null,
  vault: "",
  path: "",
  browse: null as DvcBrowse | null,
  loadingBrowse: false,
  warmState: "idle" as "idle" | "warming" | "ready",
  /** Cached folder reads ("vault|path" → DvcBrowse), cleared on sync or write. */
  browseCache: new Map<string, DvcBrowse>(),
  /** Folders expanded in the left tree rail ("vault|path"). */
  treeOpen: new Set<string>(),
  autoExpandedRoot: false,
  /** Center filter when search is empty: "browse" | "pins" | "recents". */
  filter: "browse" as "browse" | "pins" | "recents",
  /** Search query mirrored from rdm.ts. */
  searchQuery: "",
  searchFound: [] as DvcItem[],
  searchLoading: false,
  /** Highlighted keyboard row key. */
  activeKey: "",
  /** Entry whose details are shown in the right pane / drawer. */
  sel: "",
  selItem: null as DvcItem | null,
  details: new Map<string, DvcDetails | string>(),
  /** OTP codes shown in the details: id → code and when it expires, or the error. */
  otp: new Map<string, { code: string; until: number; total: number } | string>(),
  otpTimer: 0,
  /** Type chips above the entries: "" all, else a category (typeOf). */
  typeFilter: "" as TypeCat | "",
  /** Passwords shown with «Mostra»: "id|row" → password, hidden after SHOW_MS. */
  shown: new Map<string, string>(),
  shownTimers: new Map<string, number>(),
  shownUntil: new Map<string, number>(),
  revealing: "",
  copiedKey: "",
  copiedTimer: 0,
  clipWait: null as { key: string; until: number; totalMs: number; note: string } | null,
  clipWaitTimer: 0,
  form: null as Form | null,
  preview: null as string[] | null,
  result: null as DvcOutcome | null,
  /** The result above is of a change («Modifica»), not of a new entry. */
  resultEdit: false,
  /** «Modifica» reading the entry's values: its id. */
  editLoading: "",
  /** «Elimina» of the open entry: what goes (null while reading), its name then, or why not. */
  del: null as { id: string; name: string; lines: string[] | null; busy: boolean; error: string } | null,
  busy: false,
  error: "",
  /** «Leggi il QR» of the OTP form: reading, what it found, or why not. */
  qr: { busy: false, found: null as DvcQrScan | null, error: "" },
  note: "",
  noteTimer: 0,
  tieOpen: false,
  tie: "",
  onClearSearch: null as (() => void) | null,
};

const errText = (e: unknown) => String(e).replace(/^Error:\s*/, "");
const cacheKey = (vault: string, path: string) => `${vault}|${path.toLowerCase()}`;

function warmOnce() {
  if (dv.warmState === "warming" || dv.warmState === "ready") return;
  dv.warmState = "warming";
  dv.onHeaderSync?.();
  void Bridge.dvcWarm()
    .then(() => {
      dv.warmState = "ready";
      dv.onHeaderSync?.();
    })
    .catch(() => {
      dv.warmState = "idle";
      dv.onHeaderSync?.();
    });
}

/** Exposes current vault name, warm status and tied customers for the Panoramica header. */
export function dvcStateSummary() {
  const b = dv.browse;
  const vaultName = b?.vaults.find((v) => v.id === dv.vault)?.name ?? b?.vaults[0]?.name ?? "";
  const tied = dv.path ? tiesForPath(dv.vault, dv.path) : [];
  return {
    warmState: dv.warmState,
    vaultName,
    inFolder: !!dv.path,
    tied,
    untie: (name: string) => { tieFolder(name, null); draw(); dv.onHeaderSync?.(); },
  };
}

export function dvcToggleTieInput() {
  if (!dv.path) return;
  dv.tieOpen = !dv.tieOpen;
  draw();
  if (dv.tieOpen) {
    frameFor(dv.ws, () => dv.ws?.querySelector<HTMLInputElement>('.dvc-tie input')?.focus());
  }
}

export function dvcSetFilter(f: "browse" | "pins" | "recents") {
  dv.filter = f;
  dv.onClearSearch?.();
  draw();
}

/** Clears cached folder listings (called on Sincronizza or after creating an item). */
export function dvcResetCache() {
  dv.browseCache.clear();
  dv.details.clear();
  dv.autoExpandedRoot = false;
  if (dv.ws && dv.browse) void reloadExpanded();
}

async function reloadExpanded() {
  await go(dv.path, { keepSel: true });
  for (const key of [...dv.treeOpen]) {
    const idx = key.indexOf("|");
    if (idx < 0) continue;
    const vault = key.slice(0, idx);
    const path = key.slice(idx + 1);
    if (vault !== dv.vault) continue;
    const b = await Bridge.dvcBrowse(vault, path).catch(() => null);
    if (b) dv.browseCache.set(cacheKey(vault, b.path), b);
  }
  draw();
}

/** Updates the search results shown inside the DVC 3-zone workspace. */
export function dvcSetSearch(query: string, found: DvcItem[], loading: boolean, onClear?: () => void) {
  dv.searchQuery = query;
  dv.searchFound = found;
  dv.searchLoading = loading;
  if (onClear) dv.onClearSearch = onClear;
  draw();
}

/** Opens the cloud view on a folder (a customer tied to it, rdm.ts rdmLookFor). */
export function dvcGoTo(vault: string, path: string) {
  dv.vault = vault;
  dv.filter = "browse";
  dv.searchQuery = "";
  dv.searchFound = [];
  void go(path);
}

/** The cloud view on an entry's folder, with its pane open (the search field, rdm.ts rdmShowEntry). */
export async function dvcShowEntry(e: DvcItem) {
  dv.vault = e.vault;
  dv.filter = "browse";
  dv.searchQuery = "";
  dv.searchFound = [];
  await go(e.folder);
  const here = dv.browse?.entries.find((x) => x.id === e.id) ?? e;
  if (dv.sel !== here.id) await openDetails(here);
  dv.ws?.querySelector(".rdm-flat-row.on")?.scrollIntoView({ block: "nearest" });
}

function ties(): Record<string, { vault: string; path: string }> {
  return State.settings.integrationConfig.rdmFolders ?? {};
}

export function dvcFolderFor(customer: string): { vault: string; path: string } | null {
  return ties()[customer.trim().toLowerCase()] ?? null;
}

function tiesForPath(vault: string, path: string): string[] {
  const low = path.toLowerCase();
  return Object.entries(ties())
    .filter(([, f]) => f.vault === vault && f.path.toLowerCase() === low)
    .map(([name]) => name);
}

function tieFolder(customer: string, folder: { vault: string; path: string } | null) {
  const key = customer.trim().toLowerCase();
  if (!key) return;
  const all = { ...ties() };
  if (folder) all[key] = folder;
  else delete all[key];
  State.settings.integrationConfig.rdmFolders = all;
  void Bridge.saveSettings(State.settings);
}

async function fetchBrowse(vault: string, path: string): Promise<DvcBrowse | null> {
  const b = await Bridge.dvcBrowse(vault, path).catch(() => null);
  if (b) dv.browseCache.set(cacheKey(b.vault, b.path), b);
  return b;
}

async function ensureAncestorsOpen(vault: string, path: string) {
  const parts = path.split("\\").filter(Boolean);
  let cur = "";
  for (let i = 0; i < parts.length; i++) {
    cur = cur ? `${cur}\\${parts[i]}` : parts[i];
    const k = cacheKey(vault, cur);
    dv.treeOpen.add(k);
    if (!dv.browseCache.has(k)) await fetchBrowse(vault, cur);
  }
}

async function go(path: string, opts: { keepSel?: boolean } = {}) {
  dv.path = path;
  dv.filter = "browse";
  dv.form = null;
  dv.preview = null;
  dv.result = null;
  dv.error = "";
  dv.tieOpen = false;
  if (!opts.keepSel) {
    dv.sel = "";
    dv.selItem = null;
    hideAll();
  }
  const cached = dv.browseCache.get(cacheKey(dv.vault, path));
  if (!cached) {
    dv.loadingBrowse = true;
    draw();
  }
  const b = await fetchBrowse(dv.vault, path);
  dv.loadingBrowse = false;
  if (b) {
    dv.browse = b;
    dv.vault = b.vault;
    if (!dv.browseCache.has(cacheKey(b.vault, ""))) {
      await fetchBrowse(b.vault, "");
    }
    if (!b.path && !dv.autoExpandedRoot && b.folders.length === 1) {
      dv.autoExpandedRoot = true;
      const only = b.folders[0];
      dv.treeOpen.add(cacheKey(b.vault, only.path));
      await fetchBrowse(b.vault, only.path);
    } else if (b.path) {
      await ensureAncestorsOpen(b.vault, b.path);
    }
  }
  draw();
  dv.onHeaderSync?.();
  State.notify();
}

export function dvcSay(text: string) {
  dv.note = text;
  window.clearTimeout(dv.noteTimer);
  dv.noteTimer = window.setTimeout(() => { dv.note = ""; draw(); }, 5000);
  draw();
}

async function copyPassword(e: DvcItem, row: number | null, field: string | null = null) {
  try {
    const secs = await Bridge.dvcCopyPassword(e.vault, e.id, row, field);
    recordDvcRecent(e);
    Sound.play("blip");
    const key = secretKey(e, row, field);
    dv.copiedKey = key;
    window.clearTimeout(dv.copiedTimer);
    dv.copiedTimer = window.setTimeout(() => { dv.copiedKey = ""; draw(); }, 2500);
    const ms = Math.max(1000, secs * 1000);
    const note = field
      ? t("Copiato negli appunti: si svuotano tra {s} secondi.", { s: secs })
      : t("Password negli appunti: si svuotano tra {s} secondi.", { s: secs });
    dv.clipWait = { key, until: Date.now() + ms, totalMs: ms, note };
    window.clearTimeout(dv.clipWaitTimer);
    dv.clipWaitTimer = window.setTimeout(() => { dv.clipWait = null; draw(); }, ms);
    dvcSay(note);
    dv.onHeaderSync?.();
  } catch (err) {
    Sound.play("error");
    dvcSay(errText(err));
  }
}

async function copyUser(e: DvcItem) {
  let user = (e.user ?? "").trim();
  if (!user) {
    const cached = dv.details.get(e.id);
    if (cached && typeof cached !== "string") user = cached.user.trim();
    else {
      try {
        const d = await Bridge.dvcDetails(e.vault, e.id);
        dv.details.set(e.id, d);
        user = d.user.trim();
      } catch (err) {
        Sound.play("error");
        dvcSay(errText(err));
        return;
      }
    }
  }
  if (!user) {
    dvcSay(t("Nessun utente salvato in questa voce."));
    return;
  }
  recordDvcRecent(e);
  await rdmCopyText(user, t("Utente copiato: {u}", { u: user }), dvcSay);
  dv.onHeaderSync?.();
}

async function openInRdm(e: DvcItem) {
  try {
    recordDvcRecent(e);
    await Bridge.rdmOpen(dvcToRef(e));
    Sound.play("blip");
    dvcSay(t("Aperto «{n}» in RDM.", { n: e.name }));
    dv.onHeaderSync?.();
  } catch (err) {
    Sound.play("error");
    dvcSay(errText(err));
  }
}

function hideAll() {
  for (const timer of dv.shownTimers.values()) window.clearTimeout(timer);
  dv.shownTimers.clear();
  dv.shownUntil.clear();
  dv.shown.clear();
}

/** "id|row" for a password, "id||field" for a secret field of an information entry. */
function secretKey(e: DvcItem, row: number | null, field: string | null = null): string {
  return field ? `${e.id}||${field}` : `${e.id}|${row ?? ""}`;
}

/** The OTP code of the entry shown, asked again when it expires while still shown. */
async function fetchOtp(e: DvcItem) {
  window.clearTimeout(dv.otpTimer);
  try {
    const o = await Bridge.dvcOtp(e.vault, e.id);
    const total = Math.max(1, o.left) * 1000;
    dv.otp.set(e.id, { code: o.code, until: Date.now() + total, total });
    // Expired: the next one while the entry is still shown (the old one stays until it comes).
    dv.otpTimer = window.setTimeout(() => {
      if (dv.sel === e.id && dv.ws?.isConnected) void fetchOtp(e);
      else dv.otp.delete(e.id);
    }, total + 300);
  } catch (err) {
    dv.otp.set(e.id, errText(err));
  }
  if (dv.sel === e.id) draw();
}

async function copyOtp(e: DvcItem) {
  const key = `${e.id}|otp`;
  try {
    const secs = await Bridge.dvcCopyOtp(e.vault, e.id);
    recordDvcRecent(e);
    Sound.play("blip");
    dv.copiedKey = key;
    window.clearTimeout(dv.copiedTimer);
    dv.copiedTimer = window.setTimeout(() => { dv.copiedKey = ""; draw(); }, 2500);
    const ms = Math.max(1000, secs * 1000);
    const note = t("Codice negli appunti: si svuotano tra {s} secondi.", { s: secs });
    dv.clipWait = { key, until: Date.now() + ms, totalMs: ms, note };
    window.clearTimeout(dv.clipWaitTimer);
    dv.clipWaitTimer = window.setTimeout(() => { dv.clipWait = null; draw(); }, ms);
    dvcSay(note);
    dv.onHeaderSync?.();
  } catch (err) {
    Sound.play("error");
    dvcSay(errText(err));
  }
}

type TypeCat = "conn" | "cred" | "otp" | "info" | "list";

/** The chip an entry falls under. */
function typeOf(e: DvcItem): TypeCat {
  if (e.cred === "PasswordList") return "list";
  if (e.cred === "OTP" || e.sub === "OTP") return "otp";
  if (e.kind.startsWith("Credential")) return "cred";
  if (e.kind === "DataEntry" || e.kind === "Document" || e.kind === "Contact") return "info";
  return "conn";
}

function typeLabel(c: TypeCat): string {
  return c === "conn" ? t("Connessioni") : c === "cred" ? t("Credenziali") : c === "otp" ? "OTP" : c === "info" ? t("Note e info") : t("Liste");
}

function byType(entries: DvcItem[]): DvcItem[] {
  return dv.typeFilter ? entries.filter((e) => typeOf(e) === dv.typeFilter) : entries;
}

/** Chips «Tutte · Connessioni · Credenziali · OTP · …» with counts, when there are two kinds or more. */
function typeChips(entries: DvcItem[]): HTMLElement | null {
  const counts = new Map<TypeCat, number>();
  for (const e of entries) counts.set(typeOf(e), (counts.get(typeOf(e)) ?? 0) + 1);
  if (counts.size < 2 && !dv.typeFilter) return null;
  const order: TypeCat[] = ["conn", "cred", "otp", "list", "info"];
  const chip = (c: TypeCat | "", text: string, n: number) => h("button", {
    class: dv.typeFilter === c ? "rdm-pill on" : "rdm-pill",
    onclick: (ev: Event) => { ev.stopPropagation(); dv.typeFilter = c; draw(); },
  }, h("span", { text }), h("b", { text: String(n) }));
  return h("div", { class: "dvc-type-chips" },
    chip("", t("Tutte"), entries.length),
    ...order.filter((c) => counts.has(c) || dv.typeFilter === c).map((c) => chip(c, typeLabel(c), counts.get(c) ?? 0)));
}

/** A field's name for people (RDM's own name when unknown). */
function fieldLabel(key: string): string {
  const known: Record<string, string> = {
    OTPQRCodeAccountName: t("Account"),
    OTPQRCodeApplicationName: t("Servizio"),
    Filename: t("File"),
    SecureNote: t("Nota sicura"),
    EmailIMAPUserName: t("Utente email"),
    EmailIMAPPassword: t("Password email"),
  };
  return known[key] ?? key.replace(/([a-z])([A-Z])/g, "$1 $2");
}

async function toggleShown(e: DvcItem, row: number | null, field: string | null = null) {
  const key = secretKey(e, row, field);
  if (dv.shown.has(key)) {
    dv.shown.delete(key);
    dv.shownUntil.delete(key);
    window.clearTimeout(dv.shownTimers.get(key));
    draw();
    return;
  }
  dv.revealing = key;
  draw();
  try {
    dv.shown.set(key, await Bridge.dvcReveal(e.vault, e.id, row, field));
    dv.shownUntil.set(key, Date.now() + SHOW_MS);
    dv.shownTimers.set(key, window.setTimeout(() => {
      dv.shown.delete(key);
      dv.shownUntil.delete(key);
      dv.shownTimers.delete(key);
      draw();
    }, SHOW_MS));
  } catch (err) {
    dvcSay(errText(err));
  }
  dv.revealing = "";
  draw();
}

async function openDetails(e: DvcItem) {
  hideAll();
  window.clearTimeout(dv.otpTimer);
  dv.otp.clear();
  dv.sel = e.id;
  dv.selItem = e;
  dv.form = null;
  if (!dv.del?.busy) dv.del = null;
  recordDvcRecent(e);
  if (!dv.details.has(e.id) || typeof dv.details.get(e.id) === "string") {
    dv.details.set(e.id, t("Leggo…"));
    draw();
    try {
      dv.details.set(e.id, await Bridge.dvcDetails(e.vault, e.id));
    } catch (err) {
      dv.details.set(e.id, errText(err));
    }
  }
  draw();
  dv.onHeaderSync?.();
  State.notify();
}

async function toggleTreeFolder(vault: string, path: string) {
  const k = cacheKey(vault, path);
  if (dv.treeOpen.has(k)) {
    dv.treeOpen.delete(k);
    draw();
    return;
  }
  dv.treeOpen.add(k);
  if (!dv.browseCache.has(k)) {
    await fetchBrowse(vault, path);
  }
  draw();
}

/** «Elimina»: first what goes, read from the vault now; the second click deletes it. */
async function remove(e: DvcItem, confirm: boolean) {
  if (dv.del?.busy) return;
  const mine = { id: e.id, name: confirm ? dv.del?.name ?? "" : "", lines: confirm ? dv.del?.lines ?? null : null, busy: true, error: "" };
  dv.del = mine;
  draw();
  try {
    const out = await Bridge.dvcDeleteEntry({ vault: e.vault, id: e.id, name: mine.name, confirm });
    if (confirm) {
      forgetRef(e.id);
      dv.details.delete(e.id);
      dv.browseCache.clear();
      dv.searchFound = dv.searchFound.filter((x) => x.id !== e.id);
      if (dv.del === mine) dv.del = null;
      Sound.play("send");
      const filter = dv.filter;
      if (dv.sel === e.id) { dv.sel = ""; dv.selItem = null; hideAll(); }
      await reloadExpanded();
      dv.filter = filter;
      dvcSay(t("«{n}» eliminata", { n: e.name }));
    } else {
      mine.lines = out.preview;
      mine.name = out.id;
    }
  } catch (err) {
    mine.error = errText(err);
    mine.lines = null;
    Sound.play("error");
  }
  mine.busy = false;
  draw();
  State.notify();
  // In a short card the confirmation would stay below the fold.
  if (!confirm || mine.error) requestAnimationFrame(() => dv.ws?.querySelector(".dvc-del")?.scrollIntoView({ block: "nearest" }));
}

function deletePart(e: DvcItem): HTMLElement | null {
  const x = dv.del;
  if (!x || x.id !== e.id) return null;
  return h("div", { class: "dvc-form dvc-del" },
    ...(x.lines ?? []).map((l, i) => h(i ? "div" : "b", { text: l })),
    x.error ? h("div", { class: "notion-note bad", text: x.error }) : null,
    x.busy && !x.lines ? h("div", { text: t("Controllo…") }) : null,
    h("div", { class: "dvc-actions" },
      x.lines ? h("button", { class: "teams-btn light dvc-go danger", text: x.busy ? t("Elimino…") : t("Conferma ed elimina"), disabled: x.busy ? "true" : undefined,
        onclick: (ev: Event) => { ev.stopPropagation(); void remove(e, true); } }) : null,
      x.busy && x.lines ? null : h("button", { class: "teams-btn plain", text: x.error ? t("Chiudi") : t("Annulla"),
        onclick: (ev: Event) => { ev.stopPropagation(); dv.del = null; draw(); } })));
}

async function submit(confirm: boolean) {
  const f = dv.form;
  if (!f || f.kind === "pick" || dv.busy) return;
  if (!f.name.trim() && "f" in f) {
    const guess = suggestedName(f.kind, f.f, f.secret);
    if (guess) f.name = guess;
  }
  dv.busy = true;
  dv.error = "";
  draw();
  try {
    const ed = "edit" in f ? f.edit : undefined;
    const out = ed
      ? await Bridge.dvcEditEntry({
        vault: ed.vault, id: ed.id, kind: f.kind, name: f.name,
        fields: f.kind === "cred" ? { user: f.user, domain: f.domain } : "f" in f ? f.f : {},
        secret: f.kind === "cred" ? f.password : "secret" in f ? f.secret : "",
        description: "description" in f ? f.description : "", confirm })
      : f.kind === "other"
        ? (() => { throw new Error(t("Voce non valida")); })()
      : f.kind === "cred"
      ? await Bridge.dvcNewCredential({ vault: dv.vault, folder: dv.path, name: f.name, user: f.user, domain: f.domain, password: f.password, description: f.description, confirm })
      : f.kind === "list"
        ? await Bridge.dvcNewPasswordList({ vault: dv.vault, folder: dv.path, name: f.name, source: dv.path, recurse: f.recurse, confirm })
        : await Bridge.dvcNewEntry({ vault: dv.vault, folder: dv.path, kind: f.kind, name: f.name, fields: f.f, secret: f.secret, description: f.description, confirm });
    if (confirm) {
      dv.result = out;
      dv.resultEdit = !!ed;
      if (ed) {
        dv.details.delete(ed.id);
        dv.otp.delete(ed.id);
      }
      dv.preview = null;
      if (f.kind === "cred") f.password = "";
      if ("secret" in f) f.secret = "";
      dv.form = null;
      Sound.play(out.rows.every((r) => r.userOk && r.passwordOk) ? "send" : "error");
      dv.busy = false;
      const keep = dv.result;
      dv.browseCache.delete(cacheKey(dv.vault, dv.path));
      await go(dv.path);
      dv.result = keep;
    } else {
      dv.preview = out.preview;
    }
  } catch (err) {
    dv.error = errText(err);
    Sound.play("error");
  }
  dv.busy = false;
  draw();
  State.notify();
}

function isConnection(e: DvcItem): boolean {
  return e.kind !== "Group" && !e.kind.startsWith("Credential") && e.kind !== "Document";
}

function btn(text: string, onclick: () => void, title = ""): HTMLElement {
  return h("button", { class: "link-btn", text, title, onclick: (ev: Event) => { ev.stopPropagation(); onclick(); } });
}

/** After a redraw, the field with this label gets the focus back, caret at the end. */
function refocus(label: string) {
  const el = dv.ws?.querySelector<HTMLInputElement | HTMLTextAreaElement>(`.dvc-form [data-k="${CSS.escape(label)}"]`);
  if (!el) return;
  el.focus();
  const n = el.value.length;
  try { el.setSelectionRange(n, n); } catch { /* not a text field */ }
}

/** Enter in a field: the preview, then (preview shown) create. */
function enterSubmits(e: KeyboardEvent) {
  if (e.key !== "Enter" || e.shiftKey || e.isComposing) return;
  e.preventDefault();
  void submit(!!dv.preview);
}

/** A strong password for a new entry: 20 characters, no look-alikes. */
function newPassword(): string {
  const chars = "ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789!#$%&*+-=?@_";
  const bytes = new Uint32Array(20);
  crypto.getRandomValues(bytes);
  return Array.from(bytes, (b) => chars[b % chars.length]).join("");
}

function field(label: string, value: string, set: (v: string) => void, type = "text", placeholder = "", opts: { generate?: boolean } = {}): HTMLElement {
  const input = h("input", { class: "nc-input dvc-input", type, value, placeholder, spellcheck: "false", autocomplete: type === "password" ? "new-password" : "off", "data-k": label }) as HTMLInputElement;
  input.addEventListener("input", () => { set(input.value); if (dv.preview) { dv.preview = null; draw(); refocus(label); } });
  input.addEventListener("keydown", (e) => { e.stopPropagation(); enterSubmits(e); });
  input.addEventListener("paste", (e) => e.stopPropagation());
  if (type !== "password") return h("label", { class: "dvc-field" }, h("span", { text: label }), input);
  const eye = h("button", { class: "dvc-in-btn", type: "button", title: t("Mostra o nascondi"),
    onclick: (e: Event) => { e.preventDefault(); e.stopPropagation(); input.type = input.type === "password" ? "text" : "password"; eye.classList.toggle("on", input.type === "text"); } },
    svg(ICONS.eye, 13));
  const gen = opts.generate ? h("button", { class: "dvc-in-btn wide", type: "button", title: t("Genera una password sicura di 20 caratteri"), text: t("Genera"),
    onclick: (e: Event) => { e.preventDefault(); e.stopPropagation(); input.value = newPassword(); input.type = "text"; eye.classList.add("on"); set(input.value); dv.preview = null; draw(); refocus(label); } }) : null;
  return h("label", { class: "dvc-field" }, h("span", { text: label }), h("span", { class: "dvc-input-wrap" }, input, eye, gen));
}

/** Two short fields side by side (computer and port). */
function fieldRow(...cells: HTMLElement[]): HTMLElement {
  return h("div", { class: "dvc-row2" }, ...cells);
}

/** «Leggi il QR»: the site's QR on any screen (even behind EasyIsland) or a copied picture
 *  fills the key, the account and the service. The link stays in the hidden field. */
function qrReader(f: Extract<Form, { f: Record<string, string> }>): HTMLElement {
  const q = dv.qr;
  const read = async () => {
    if (q.busy) return;
    q.busy = true;
    q.error = "";
    draw();
    try {
      const got = await Bridge.dvcScanQr();
      q.found = got;
      f.secret = got.link;
      if (!f.f.account?.trim()) f.f.account = got.account;
      if (!f.f.service?.trim()) f.f.service = got.service;
      dv.preview = null;
      Sound.play("blip");
    } catch (e) {
      q.found = null;
      q.error = String(e);
      Sound.play("error");
    }
    q.busy = false;
    draw();
  };
  const what = q.found ? [q.found.service, q.found.account].filter(Boolean).join(" · ") : "";
  const status = q.busy
    ? h("span", { class: "dvc-qr-txt", text: t("Cerco il QR sugli schermi…") })
    : q.found
      ? h("span", { class: "dvc-qr-txt ok" }, h("b", { text: t("QR letto") }),
        h("small", { text: (what || t("codice OTP")) + " · " + (q.found.from === "screen" ? t("dallo schermo") : t("dall'immagine copiata")) }))
      : q.error
        ? h("span", { class: "dvc-qr-txt err", text: q.error })
        : h("span", { class: "dvc-qr-txt" }, h("b", { text: t("Hai il QR del sito sullo schermo?") }),
          h("small", { text: t("Premi e lo trovo da solo, anche dietro EasyIsland. Oppure copialo con Win+Maiusc+S.") }));
  return h("div", { class: q.found ? "dvc-qr ok" : q.error ? "dvc-qr err" : "dvc-qr" },
    h("span", { class: "dvc-qr-icon" }, svg(q.found ? ICONS.check : ICONS.qr, 18)),
    status,
    h("button", { class: q.found ? "dvc-in-btn wide" : "teams-btn light dvc-go", type: "button", disabled: q.busy ? "true" : undefined,
      text: q.busy ? t("Leggo…") : q.found ? t("Rileggi") : t("Leggi il QR"),
      onclick: (e: Event) => { e.preventDefault(); e.stopPropagation(); void read(); } }));
}

/** What «Nome» proposes when left empty: the address, the network, the account. */
function suggestedName(kind: EntryKind, f: Record<string, string>, secret: string): string {
  const host = (f.host ?? "").trim().replace(/^https?:\/\//i, "").replace(/\/.*$/, "");
  switch (kind) {
    case "rdp": case "ssh": case "web": return host;
    case "wifi": return (f.network ?? "").trim();
    case "email": return (f.email ?? "").trim() || (f.user ?? "").trim();
    case "otp": {
      const m = /^otpauth:\/\/totp\/([^?]+)/i.exec(secret.trim());
      const label = m ? decodeURIComponent(m[1]) : "";
      return [(f.service ?? "").trim(), (f.account ?? "").trim()].filter(Boolean).join(" · ") || label.replace(":", " · ");
    }
    default: return "";
  }
}

function namePlaceholder(kind: EntryKind): string {
  return ["rdp", "ssh", "web", "wifi", "email", "otp"].includes(kind) ? t("se vuoto, dall'indirizzo") : "";
}

/** Credentials of the open folder a connection can use instead of its own user and password. */
function folderCredentials(): DvcItem[] {
  return (dv.browse?.entries ?? []).filter((e) => e.kind.startsWith("Credential") && !["OTP", "PasswordList", "AccessCode"].includes(e.cred) && e.sub !== "OTP");
}

/** A multi-line field (a secure note's text): never kept anywhere but the form. */
function textArea(label: string, value: string, set: (v: string) => void, placeholder = ""): HTMLElement {
  const area = h("textarea", { class: "nc-input dvc-input dvc-area", placeholder, spellcheck: "false", rows: "5", "data-k": label }) as HTMLTextAreaElement;
  area.value = value;
  area.addEventListener("input", () => { set(area.value); if (dv.preview) { dv.preview = null; draw(); area.focus(); } });
  area.addEventListener("keydown", (e) => e.stopPropagation());
  area.addEventListener("paste", (e) => e.stopPropagation());
  return h("label", { class: "dvc-field top" }, h("span", { text: label }), area);
}

/** The fields of an OTP, a code, a note, an e-mail account, a Wi-Fi, an IT asset, an RDP, SSH or web connection. */
function entryFields(box: HTMLElement, f: Extract<Form, { f: Record<string, string> }>) {
  const opt = t("facoltativo");
  const v = (key: string) => f.f[key] ?? "";
  const set = (key: string) => (x: string) => { f.f[key] = x; };
  box.append(field(t("Nome"), f.name, (x) => { f.name = x; }, "text", f.edit ? "" : namePlaceholder(f.kind)));
  const keep = f.edit ? t("vuoto = resta quella di prima") : "";
  const secretField = (label: string, generate = false) => field(label, f.secret, (x) => { f.secret = x; }, "password", keep, { generate });
  const withCredential = () => {
    const creds = folderCredentials();
    const linked = v("linked");
    // An entry being changed may use a credential of another folder: it stays in the list.
    const elsewhere = linked && !creds.some((c) => c.id.toLowerCase() === linked.toLowerCase().replace(/[{}]/g, ""))
      ? h("option", { value: linked, text: findEntryById(linked.replace(/[{}]/g, ""))?.name ?? t("Credenziale collegata (altra cartella)") }) : null;
    if (creds.length || elsewhere) {
      const sel = h("select", { class: "nc-input dvc-input" },
        h("option", { value: "", text: t("Utente e password propri") }),
        elsewhere,
        ...creds.map((c) => h("option", { value: c.id, text: c.user ? `${c.name} — ${c.user}` : c.name }))) as HTMLSelectElement;
      sel.value = linked;
      sel.addEventListener("change", () => { f.f.linked = sel.value; if (sel.value) f.secret = ""; dv.preview = null; draw(); });
      sel.addEventListener("keydown", (e) => e.stopPropagation());
      box.append(h("label", { class: "dvc-field" }, h("span", { text: t("Credenziali") }), sel));
    }
    if (!linked) {
      box.append(field(t("Utente"), v("user"), set("user"), "text", opt));
      if (f.kind === "rdp") box.append(field(t("Dominio"), v("domain"), set("domain"), "text", opt));
      box.append(secretField(t("Password"), true));
    }
  };
  switch (f.kind) {
    case "otp":
      box.append(qrReader(f),
        secretField(t("Chiave segreta")),
        h("div", { class: "dvc-hint", text: dv.qr.found ? t("Presa dal QR. Puoi anche incollare la chiave che il sito mostra sotto il codice.") : t("Oppure la chiave che il sito mostra sotto il codice QR, o il collegamento otpauth://.") }),
        field(t("Account"), v("account"), set("account"), "text", opt),
        field(t("Servizio"), v("service"), set("service"), "text", opt));
      break;
    case "code":
      box.append(secretField(t("Codice")));
      break;
    case "note":
      box.append(textArea(t("Testo"), f.secret, (x) => { f.secret = x; }, f.edit ? t("Vuoto = il testo resta quello di prima. Scrivi qui il testo nuovo per sostituirlo.") : ""));
      break;
    case "email":
      box.append(field(t("Email"), v("email"), set("email"), "text", "nome@ditta.it"),
        field(t("Server"), v("server"), set("server"), "text", opt),
        field(t("Utente"), v("user"), set("user"), "text", opt),
        secretField(t("Password"), true));
      break;
    case "wifi":
      box.append(field(t("Rete"), v("network"), set("network")), secretField(t("Password"), true));
      break;
    case "rdp":
      box.append(field(t("Computer"), v("host"), set("host"), "text", t("nome o IP")));
      withCredential();
      break;
    case "ssh":
      box.append(fieldRow(field(t("Computer"), v("host"), set("host"), "text", t("nome o IP")),
        field(t("Porta"), v("port"), set("port"), "text", "22")));
      withCredential();
      break;
    case "web":
      box.append(field(t("Indirizzo"), v("host"), set("host"), "text", "https://"));
      withCredential();
      break;
    default:
      break;
  }
  box.append(field(t("Descrizione"), f.description, (x) => { f.description = x; }, "text", t("facoltativa")));
}

function formPart(): HTMLElement | null {
  const f = dv.form;
  if (!f) return null;
  const box = h("div", { class: "dvc-form" });
  if (f.kind === "pick") {
    const groups: [string, "cred" | "info" | "conn"][] = [[t("Credenziali"), "cred"], [t("Informazioni"), "info"], [t("Connessioni"), "conn"]];
    box.append(h("b", { text: t("Che voce crei in «{p}»?", { p: rdmFolderTail(dv.path, 1) }) }),
      ...groups.flatMap(([title, g]) => [
        h("div", { class: "dvc-kinds-title", text: title }),
        h("div", { class: "dvc-kinds" }, ...NEW_KINDS.filter((k) => k.group === g).map((k) => h("button", { class: "dvc-kind", type: "button",
          onclick: (e: Event) => { e.stopPropagation(); startForm(k.kind); } },
          rdmToneBox(k.icon[0], k.icon[1], "sm", k.icon[2]),
          h("span", { class: "dvc-kind-txt" }, h("b", { text: k.label() }), h("small", { text: k.hint() }))))),
      ]),
      h("div", { class: "dvc-actions" }, h("button", { class: "teams-btn plain", text: t("Annulla"),
        onclick: (e: Event) => { e.stopPropagation(); dv.form = null; draw(); State.notify(); } })));
    return box;
  }
  const ed = "edit" in f ? f.edit : undefined;
  const meta = NEW_KINDS.find((x) => x.kind === f.kind);
  if (ed) {
    const item = findEntryById(ed.id);
    const icon: [string, string, string] = meta ? meta.icon : [item?.kind ?? "", item?.cred ?? "", item?.sub ?? ""];
    box.append(h("div", { class: "dvc-form-head" },
      rdmToneBox(icon[0], icon[1], "sm", icon[2]),
      h("span", { class: "dvc-kind-txt" }, h("b", { text: t("Modifica: {name}", { name: item?.name ?? f.name }) }),
        h("small", { text: `${meta ? meta.label() : kindInfo(icon[0], icon[1], icon[2]).longLabel} · ${t("in {p}", { p: rdmFolderTail(ed.folder, 2) })}` }))));
  } else if (meta) {
    box.append(h("div", { class: "dvc-form-head" },
      rdmToneBox(meta.icon[0], meta.icon[1], "sm", meta.icon[2]),
      h("span", { class: "dvc-kind-txt" }, h("b", { text: t("Nuovo: {type}", { type: meta.label() }) }), h("small", { text: t("in {p}", { p: rdmFolderTail(dv.path, 2) }) })),
      h("button", { class: "link-btn", type: "button", text: t("‹ Altro tipo"),
        onclick: (e: Event) => { e.stopPropagation(); dv.form = { kind: "pick" }; dv.preview = null; dv.error = ""; draw(); } })));
  }
  if (f.kind === "other") {
    box.append(field(t("Nome"), f.name, (v) => { f.name = v; }),
      field(t("Descrizione"), f.description, (v) => { f.description = v; }, "text", t("facoltativa")),
      h("div", { class: "dvc-hint flush", text: t("Di questo tipo qui cambi nome e descrizione; il resto si modifica in RDM.") }));
  } else if (f.kind !== "cred" && f.kind !== "list") {
    entryFields(box, f);
  } else if (f.kind === "cred") {
    box.append(field(t("Nome"), f.name, (v) => { f.name = v; }),
      field(t("Utente"), f.user, (v) => { f.user = v; }),
      field(t("Dominio"), f.domain, (v) => { f.domain = v; }, "text", t("facoltativo")),
      field(t("Password"), f.password, (v) => { f.password = v; }, "password", f.edit ? t("vuoto = resta quella di prima") : "", { generate: true }),
      field(t("Descrizione"), f.description, (v) => { f.description = v; }, "text", t("facoltativa")));
  } else {
    const rec = h("input", { type: "checkbox" }) as HTMLInputElement;
    rec.checked = f.recurse;
    rec.addEventListener("change", () => { f.recurse = rec.checked; dv.preview = null; draw(); });
    box.append(h("div", { class: "dvc-hint flush", text: t("Unisce in una voce le credenziali di «{p}»; quelle di partenza restano dove sono.", { p: rdmFolderTail(dv.path, 1) }) }),
      field(t("Nome"), f.name, (v) => { f.name = v; }),
      h("label", { class: "dvc-check" }, rec, h("span", { text: t("anche dalle sottocartelle") })));
  }
  if (dv.preview) {
    box.append(h("div", { class: "dvc-preview" }, ...dv.preview.map((l) => h("div", { text: l }))));
  }
  if (dv.error) box.append(h("div", { class: "notion-note bad", text: dv.error }));
  box.append(h("div", { class: "dvc-actions" },
    dv.preview
      ? h("button", { class: "teams-btn light dvc-go", text: dv.busy ? t("Scrivo e verifico…") : ed ? t("Conferma e salva") : t("Conferma e crea"), disabled: dv.busy ? "true" : undefined,
        onclick: (e: Event) => { e.stopPropagation(); void submit(true); } })
      : h("button", { class: "teams-btn light dvc-go", text: dv.busy ? t("Controllo…") : t("Anteprima"), title: t("Invio"), disabled: dv.busy ? "true" : undefined,
        onclick: (e: Event) => { e.stopPropagation(); void submit(false); } }),
    h("button", { class: "teams-btn plain", text: t("Annulla"),
      onclick: (e: Event) => { e.stopPropagation(); dv.form = null; dv.preview = null; dv.error = ""; draw(); State.notify(); } })));
  return box;
}

function resultPart(): HTMLElement | null {
  const r = dv.result;
  if (!r) return null;
  const ok = r.rows.every((x) => x.userOk && x.passwordOk);
  return h("div", { class: ok ? "dvc-result ok" : "dvc-result bad" },
    h("b", { text: dv.resultEdit
      ? (ok ? t("Modificata e verificata ✓") : t("Modificata, ma la verifica non torna: controlla in RDM"))
      : (ok ? t("Creata e verificata ✓") : t("Creata, ma la verifica non torna: controlla in RDM")) }),
    ...r.rows.map((x) => h("div", { text: `${x.userOk && x.passwordOk ? "✓" : "✗"} ${x.row}${x.userOk ? "" : ` · ${t("dati diversi")}`}${x.passwordOk ? "" : ` · ${t("segreto diverso o codice OTP non calcolabile")}`}` })),
    btn(t("Chiudi"), () => { dv.result = null; draw(); State.notify(); }));
}

function findEntryById(id: string): DvcItem | null {
  if (!id) return null;
  if (dv.selItem && dv.selItem.id === id) return dv.selItem;
  const fromCur = dv.browse?.entries.find((x) => x.id === id);
  if (fromCur) return fromCur;
  const fromSearch = dv.searchFound.find((x) => x.id === id);
  if (fromSearch) return fromSearch;
  for (const b of dv.browseCache.values()) {
    const hit = b.entries.find((x) => x.id === id);
    if (hit) return hit;
  }
  return null;
}

/** Right detail pane (3-zone on wide, pop-in drawer on narrow). */
function detailPane(): HTMLElement {
  const pane = h("div", { class: "rdm-detail-pane" });
  const e = findEntryById(dv.sel);
  if (!e) {
    pane.append(h("div", { class: "rdm-detail-empty" },
      svg(ICONS.rdmKey, 26, { stroke: 1.4 }),
      h("b", { text: t("Seleziona una voce") }),
      h("span", { text: t("Frecce ↑ ↓ per scorrere, Invio per i dettagli, Alt+P per copiare la password o il codice OTP.") })));
    return pane;
  }

  const d = dv.details.get(e.id);
  const info = kindInfo(e.kind, e.cred, e.sub);
  const pinned = isPinnedRef(e.id, e.vault);
  const conn = isConnection(e);
  const vaultName = dv.browse?.vaults.find((v) => v.id === e.vault)?.name ?? "";

  pane.append(h("div", { class: "rdm-detail-bar" },
    h("button", { class: "rdm-back-btn", onclick: (ev: Event) => { ev.stopPropagation(); dv.sel = ""; dv.selItem = null; hideAll(); draw(); } },
      svg(ICONS.chevronLeft, 12, { stroke: 2 }), h("span", { text: t("Elenco") })),
    h("button", { class: "dvc-close", title: t("Chiudi"), onclick: (ev: Event) => { ev.stopPropagation(); dv.sel = ""; dv.selItem = null; hideAll(); draw(); } },
      svg(ICONS.xmark, 13))));

  pane.append(h("div", { class: "rdm-detail-hero" },
    rdmToneBox(e.kind, e.cred, "lg", e.sub),
    h("div", { class: "rdm-detail-titles" },
      h("span", { class: "rdm-kicker", text: info.longLabel }),
      h("b", { class: "rdm-detail-name", text: e.name }))));

  const pwKey = `${e.id}|`;
  const shownPw = dv.shown.get(pwKey);
  const justCopied = dv.copiedKey === pwKey;

  pane.append(h("div", { class: "rdm-detail-actions" },
    conn ? h("button", {
      class: "rdm-big-btn primary",
      "data-act": "open",
      title: t("Apri in RDM (Alt+O)"),
      onclick: () => void openInRdm(e),
    }, svg(ICONS.arrowUpRight, 13, { stroke: 1.9 }), h("span", { text: t("Apri") })) : null,
    h("button", {
      class: pinned ? "rdm-big-btn on" : "rdm-big-btn",
      title: pinned ? t("Togli dai preferiti") : t("Aggiungi ai preferiti"),
      onclick: () => { togglePinRef(dvcToRef(e)); draw(); dv.onHeaderSync?.(); },
    }, svg(ICONS.star, 13), h("span", { text: t("Preferito") })),
    e.kind !== "Group" ? h("button", {
      class: "rdm-big-btn",
      title: t("Cambia nome, dati e password di questa voce (anteprima prima di salvare)"),
      disabled: dv.editLoading ? "true" : undefined,
      onclick: () => void startEdit(e),
    }, svg(ICONS.pencil, 13), h("span", { text: dv.editLoading === e.id ? t("Leggo…") : t("Modifica") })) : null,
    e.kind !== "Group" ? h("button", {
      class: "rdm-big-btn danger",
      title: t("Elimina questa voce dal vault (prima vedi cosa succede e confermi)"),
      disabled: dv.del?.busy ? "true" : undefined,
      onclick: () => void remove(e, false),
    }, svg(ICONS.trash, 13, { stroke: 1.7 }), h("span", { text: t("Elimina") })) : null));
  const del = deletePart(e);
  if (del) pane.append(del);

  if (!d || typeof d === "string") {
    const previewKv = h("div", { class: "rdm-kv-list" });
    if (e.host) {
      previewKv.append(h("div", { class: "rdm-kv-row" },
        h("span", { class: "rdm-kv-k", text: /^https?:/i.test(e.host) ? t("Indirizzo") : t("Host") }),
        h("b", { class: "rdm-kv-v", text: e.host })));
    }
    if (e.user) {
      previewKv.append(h("div", { class: "rdm-kv-row" },
        h("span", { class: "rdm-kv-k", text: t("Utente") }),
        h("b", { class: "rdm-kv-v", text: e.user })));
    }
    if (previewKv.childElementCount) pane.append(previewKv);
    pane.append(typeof d === "string" && d !== t("Leggo…")
      ? h("div", { class: "notion-note bad", text: d })
      : rdmSkelRows(2));
    return pane;
  }

  const kv = h("div", { class: "rdm-kv-list" });
  const addKv = (label: string, value: string, opts: { act?: string; tip?: string; onAct?: () => void } = {}) => {
    if (!value) return;
    kv.append(h("div", { class: "rdm-kv-row" },
      h("span", { class: "rdm-kv-k", text: label }),
      h("b", { class: "rdm-kv-v", text: value }),
      h("button", {
        class: "rdm-kv-copy",
        "data-act": opts.act,
        title: opts.tip ?? t("Copia"),
        onclick: (ev: Event) => {
          ev.stopPropagation();
          if (opts.onAct) { opts.onAct(); return; }
          recordDvcRecent(e);
          void rdmCopyText(value, t("{l} copiato", { l: label }), dvcSay);
        },
      }, svg(opts.onAct ? ICONS.chevronRight : ICONS.copy, 12, { stroke: 1.8 }))));
  };

  const addPwRow = () => {
    if (!(d.length > 0)) return;
    const pwKey = `${e.id}|`;
    const showDrain = shownPw ? drainBar(dv.shownUntil.get(pwKey) ?? 0, SHOW_MS, { color: "#f59e0b", slim: true }) : null;
    const clipActive = dv.clipWait?.key === pwKey ? dv.clipWait : null;
    const clipDrain = clipActive ? drainBar(clipActive.until, clipActive.totalMs, { color: "#22c55e", slim: true }) : null;
    kv.append(h("div", { class: `rdm-kv-row is-pw${shownPw ? " is-revealed" : ""}${clipDrain ? " has-drain" : ""}` },
      h("span", { class: "rdm-kv-k", text: t("Password") }),
      h("div", { class: "rdm-pw-val" },
        shownPw
          ? h("div", { class: "dvc-pw-stack" }, h("code", { class: "dvc-pw shown", text: shownPw }), showDrain)
          : h("span", { class: "rdm-pw-mask", text: "••••••••" })),
      h("div", { class: "rdm-pw-acts" },
        h("button", {
          class: shownPw ? "rdm-pw-eye on" : "rdm-pw-eye",
          title: shownPw ? t("Nascondi la password") : t("Mostra la password (per 30 secondi)"),
          onclick: (ev: Event) => { ev.stopPropagation(); void toggleShown(e, null); },
        }, svg(shownPw ? ICONS.eyeOff : ICONS.eye, 13, { stroke: 1.7 })),
        h("button", {
          class: justCopied ? "rdm-pw-copy is-copied" : (conn ? "rdm-pw-copy" : "rdm-pw-copy primary"),
          "data-act": "copy-pw",
          title: t("Copia password negli appunti privati per 30s (Alt+P)"),
          onclick: (ev: Event) => { ev.stopPropagation(); void copyPassword(e, null); },
        }, svg(justCopied ? ICONS.check : ICONS.rdmKey, 12, { stroke: 1.9 }),
        h("span", { text: justCopied ? t("Copiata ✓") : t("Copia (30 s)") }))),
      clipDrain));
  };

  // The OTP code: shown as soon as the details open, asked again when it expires.
  const addOtpRow = () => {
    if (!d.otp) return;
    const o = dv.otp.get(e.id);
    const oKey = `${e.id}|otp`;
    const copied = dv.copiedKey === oKey;
    const clipActive = dv.clipWait?.key === oKey ? dv.clipWait : null;
    const clipDrain = clipActive ? drainBar(clipActive.until, clipActive.totalMs, { color: "#22c55e", slim: true }) : null;
    const code = o && typeof o !== "string" ? o.code : "";
    kv.append(h("div", { class: `rdm-kv-row is-pw is-otp${code ? " is-revealed" : ""}${clipDrain ? " has-drain" : ""}` },
      h("span", { class: "rdm-kv-k", text: t("Codice OTP") }),
      h("div", { class: "rdm-pw-val" },
        code && o && typeof o !== "string"
          ? h("div", { class: "dvc-pw-stack" },
            h("code", { class: "dvc-pw shown dvc-otp", text: code.length === 6 ? `${code.slice(0, 3)} ${code.slice(3)}` : code }),
            drainBar(o.until, o.total, { color: "#14b8a6", slim: true }))
          : h("span", { class: "rdm-pw-mask", text: typeof o === "string" ? o : t("Leggo…") })),
      h("div", { class: "rdm-pw-acts" },
        h("button", {
          class: copied ? "rdm-pw-copy is-copied" : "rdm-pw-copy primary",
          "data-act": d.length > 0 ? "copy-otp" : "copy-pw",
          title: t("Copia il codice negli appunti privati (si svuotano quando scade)"),
          onclick: (ev: Event) => { ev.stopPropagation(); void copyOtp(e); },
        }, svg(copied ? ICONS.check : ICONS.copy, 12, { stroke: 1.9 }),
        h("span", { text: copied ? t("Copiato ✓") : t("Copia") }))),
      clipDrain));
    if (!o) {
      dv.otp.set(e.id, t("Leggo…"));
      void fetchOtp(e);
    }
  };

  // A secret field of an information entry (a note, an e-mail password, a card number…): like a password.
  const addSecretRow = (label: string, field: string) => {
    const sKey = secretKey(e, null, field);
    const shown = dv.shown.get(sKey);
    const copied = dv.copiedKey === sKey;
    const showDrain = shown ? drainBar(dv.shownUntil.get(sKey) ?? 0, SHOW_MS, { color: "#f59e0b", slim: true }) : null;
    const clipActive = dv.clipWait?.key === sKey ? dv.clipWait : null;
    const clipDrain = clipActive ? drainBar(clipActive.until, clipActive.totalMs, { color: "#22c55e", slim: true }) : null;
    const isNote = field === "SecureNote";
    kv.append(h("div", { class: `rdm-kv-row is-pw${shown ? " is-revealed" : ""}${clipDrain ? " has-drain" : ""}${isNote ? " is-note" : ""}` },
      h("span", { class: "rdm-kv-k", text: label }),
      h("div", { class: "rdm-pw-val" },
        shown
          ? h("div", { class: "dvc-pw-stack" }, h("code", { class: isNote ? "dvc-pw shown dvc-note" : "dvc-pw shown", text: shown }), showDrain)
          : h("span", { class: "rdm-pw-mask", text: "••••••••" })),
      h("div", { class: "rdm-pw-acts" },
        h("button", {
          class: shown ? "rdm-pw-eye on" : "rdm-pw-eye",
          title: shown ? t("Nascondi") : t("Mostra (per 30 secondi)"),
          onclick: (ev: Event) => { ev.stopPropagation(); void toggleShown(e, null, field); },
        }, svg(shown ? ICONS.eyeOff : ICONS.eye, 13, { stroke: 1.7 })),
        h("button", {
          class: copied ? "rdm-pw-copy is-copied" : "rdm-pw-copy",
          title: t("Copia negli appunti privati per 30s"),
          onclick: (ev: Event) => { ev.stopPropagation(); void copyPassword(e, null, field); },
        }, svg(copied ? ICONS.check : ICONS.copy, 12, { stroke: 1.9 }),
        h("span", { text: copied ? t("Copiato ✓") : t("Copia (30 s)") }))),
      clipDrain));
  };

  addKv(t("Host"), d.host);
  addKv(t("Indirizzo"), d.url ?? "");
  addKv(t("Utente"), d.user, { act: "copy-user", tip: t("Copia utente (Alt+U)") });
  addPwRow();
  addOtpRow();
  for (const f of d.fields ?? []) {
    if (f.secret) addSecretRow(fieldLabel(f.key), f.key);
    else addKv(fieldLabel(f.key), f.value);
  }
  addKv(t("Dominio"), d.domain);
  addKv(t("Cartella"), d.folder, {
    tip: t("Apri cartella"),
    onAct: () => { dv.onClearSearch?.(); dvcGoTo(e.vault, d.folder); },
  });
  addKv(t("Vault"), vaultName);
  addKv(t("Credenziale"), d.linked ?? "");
  if (d.description) {
    kv.append(h("div", { class: "rdm-kv-row desc" },
      h("span", { class: "rdm-kv-k", text: t("Note") }),
      h("b", { class: "rdm-kv-v", text: d.description })));
  }
  pane.append(kv);

  if (!d.user && !d.length && !d.rows.length && d.cred !== "PasswordList" && !d.otp && !(d.fields ?? []).length && !d.description) {
    pane.append(h("div", { class: "notion-note", text: t("Nessun utente né password in questa voce.") }));
  }

  if (d.rows.length) {
    const listWrap = h("div", { class: "dvc-rows" },
      h("div", { class: "rdm-rail-kicker", text: t("Voci nella lista ({n})", { n: d.rows.length }) }));
    d.rows.forEach((r, i) => {
      const rKey = `${e.id}|${i}`;
      const rShown = dv.shown.get(rKey);
      const rCopied = dv.copiedKey === rKey;
      const fullUser = r.domain ? `${r.domain}\\${r.user}` : r.user;
      const rowEl = h("div", { class: "dvc-row" },
        h("div", { class: "dvc-row-head" },
          h("b", { text: r.name || "—" }),
          r.host ? h("span", { text: r.host }) : null));

      if (fullUser) {
        rowEl.append(h("div", { class: "dvc-sub-line" },
          h("span", { class: "dvc-sub-k", text: t("Utente") }),
          h("b", { class: "dvc-sub-v", text: fullUser }),
          h("button", {
            class: "rdm-kv-copy",
            title: t("Copia utente"),
            onclick: (ev: Event) => {
              ev.stopPropagation();
              recordDvcRecent(e);
              void rdmCopyText(fullUser, t("Utente copiato: {u}", { u: fullUser }), dvcSay);
            },
          }, svg(ICONS.copy, 12, { stroke: 1.8 }))));
      }

      if (r.length > 0) {
        const rShowDrain = rShown ? drainBar(dv.shownUntil.get(rKey) ?? 0, SHOW_MS, { color: "#f59e0b", slim: true }) : null;
        const rClipDrain = dv.clipWait?.key === rKey
          ? drainBar(dv.clipWait.until, dv.clipWait.totalMs, { color: "#22c55e", slim: true })
          : null;
        rowEl.append(h("div", { class: `dvc-sub-line is-pw${rShown ? " is-revealed" : ""}${rClipDrain ? " has-drain" : ""}` },
          h("span", { class: "dvc-sub-k", text: t("Password") }),
          rShown
            ? h("div", { class: "dvc-pw-stack dvc-sub-v" }, h("code", { class: "dvc-pw shown", text: rShown }), rShowDrain)
            : h("span", { class: "rdm-pw-mask dvc-sub-v", text: "••••••••" }),
          h("div", { class: "rdm-pw-acts" },
            h("button", {
              class: rShown ? "rdm-pw-eye on" : "rdm-pw-eye",
              title: rShown ? t("Nascondi la password") : t("Mostra la password (per 30 secondi)"),
              onclick: (ev: Event) => { ev.stopPropagation(); void toggleShown(e, i); },
            }, svg(rShown ? ICONS.eyeOff : ICONS.eye, 12, { stroke: 1.7 })),
            h("button", {
              class: rCopied ? "rdm-pw-copy is-copied" : "rdm-pw-copy primary",
              title: t("Copia password negli appunti privati per 30s"),
              onclick: (ev: Event) => { ev.stopPropagation(); void copyPassword(e, i); },
            }, svg(rCopied ? ICONS.check : ICONS.rdmKey, 11, { stroke: 1.9 }),
            h("span", { text: rCopied ? t("Copiata ✓") : t("Copia (30 s)") }))),
          rClipDrain));
      }

      listWrap.append(rowEl);
    });
    pane.append(listWrap);
  }
  return pane;
}

/** Flat Panoramica-style row: gradient icon tile, name + tag, muted host · user, max 2 hover actions. */
function flatEntryRow(e: DvcItem, opts: { showFolder?: boolean; prefix?: string } = {}): HTMLElement {
  const selected = dv.sel === e.id;
  const navKey = `${opts.prefix ?? "e"}:${e.vault}:${e.id}`;
  const isActive = dv.activeKey === navKey;
  const conn = isConnection(e);
  const cachedDetail = dv.details.get(e.id);
  const hasConfirmedPw = typeof cachedDetail === "object" && cachedDetail !== null && cachedDetail.length > 0;
  const userText = (e.user ?? "").trim();
  const folderText = opts.showFolder ? rdmFolderTail(e.folder, 2) : "";
  const subParts = [e.host, userText, folderText].filter(Boolean);
  if (!e.host && !userText) subParts.unshift(kindInfo(e.kind, e.cred, e.sub).longLabel);
  const q = dv.searchQuery.trim();

  return h("div", {
    class: `rdm-flat-row rdm-nav-item${selected ? " on" : ""}${isActive ? " is-active" : ""}`,
    role: "button",
    tabindex: "-1",
    "data-nav-key": navKey,
    title: [e.folder, e.host, userText].filter(Boolean).join(" · ") || e.name,
    onclick: () => {
      dv.activeKey = navKey;
      if (dv.sel === e.id) { hideAll(); dv.sel = ""; dv.selItem = null; draw(); }
      else void openDetails(e);
    },
    ondblclick: () => { if (conn) void openInRdm(e); },
  },
  rdmToneBox(e.kind, e.cred, "sm", e.sub),
  h("div", { class: "rdm-row-main" },
    h("div", { class: "rdm-row-title" },
      h("span", { class: "rdm-row-name" }, ...(q ? renderHighlight(e.name, q) : [e.name])),
      rdmTag(e.kind, e.cred, e.sub)),
    subParts.length ? h("div", { class: "rdm-row-sub" },
      ...(q ? renderHighlight(subParts.join(" · "), q) : [subParts.join(" · ")])) : null),
  h("div", { class: "rdm-row-acts" },
    conn ? rdmHoverBtn(t("Apri"), ICONS.arrowUpRight, t("Apri in RDM (Alt+O)"), () => void openInRdm(e), { primary: true, act: "open" }) : null,
    hasConfirmedPw ? rdmHoverBtn(t("Password"), ICONS.rdmKey, t("Copia password negli appunti privati per 30s (Alt+P)"), () => void copyPassword(e, null), { primary: !conn, act: "copy-pw" }) : null,
    typeOf(e) === "otp" ? rdmHoverBtn(t("Codice"), ICONS.history, t("Copia il codice OTP negli appunti privati (Alt+P)"), () => void copyOtp(e), { primary: true, act: hasConfirmedPw ? "copy-otp" : "copy-pw" }) : null,
    userText ? rdmHoverBtn(t("Utente"), ICONS.user, t("Copia utente (Alt+U)"), () => void copyUser(e), { act: "copy-user" }) : null));
}

function flatFolderRow(vault: string, f: { name: string; path: string; count: number }, prefix = "f"): HTMLElement {
  const navKey = `${prefix}:${vault}:${f.path}`;
  const isActive = dv.activeKey === navKey;
  const tied = tiesForPath(vault, f.path);
  const q = dv.searchQuery.trim();
  return h("div", {
    class: `rdm-flat-row folder rdm-nav-item${isActive ? " is-active" : ""}`,
    role: "button",
    tabindex: "-1",
    "data-nav-key": navKey,
    onclick: () => { dv.activeKey = navKey; dv.onClearSearch?.(); void go(f.path, { keepSel: true }); },
  },
  rdmToneBox("Group"),
  h("div", { class: "rdm-row-main" },
    h("div", { class: "rdm-row-title" },
      h("span", { class: "rdm-row-name" }, ...(q ? renderHighlight(f.name, q) : [f.name])),
      ...tied.map((n) => h("button", {
        class: "rdm-tag rdm-tag-btn",
        style: "--tag:#146ef5",
        title: t("Apri scheda cliente di «{name}»", { name: n }),
        text: n,
        onclick: (ev: Event) => { ev.stopPropagation(); openClientCard(n, { source: "rdm" }); },
      }))),
    h("div", { class: "rdm-row-sub", text: t("{n} voci", { n: f.count }) })),
  h("div", { class: "rdm-row-acts" },
    rdmHoverBtn(t("Apri"), ICONS.chevronRight, t("Apri questa cartella"), () => { dv.onClearSearch?.(); void go(f.path, { keepSel: true }); }, { primary: true })));
}

/** Left folder tree rail (3-zone on wide). */
function buildTreeRail(b: DvcBrowse): HTMLElement {
  const pins = getDvcPins();
  const recs = getDvcRecents();
  const q = dv.searchQuery.trim();

  const rail = h("aside", { class: "rdm-tree-rail" });
  if (b.vaults.length > 1) {
    rail.append(h("div", { class: "rdm-rail-kicker", text: t("Cassette") }),
      ...b.vaults.map((v) => h("button", {
        class: v.id === b.vault ? "rdm-rail-btn on" : "rdm-rail-btn",
        onclick: () => { if (v.id !== dv.vault) { dv.vault = v.id; dv.onClearSearch?.(); void go(""); } },
      }, svg(ICONS.cloud, 12, { stroke: 1.7 }), h("span", { text: v.name }))));
  }

  rail.append(h("div", { class: "rdm-rail-kicker", text: t("Vista") }),
    h("button", {
      class: !q && dv.filter === "pins" ? "rdm-rail-btn on" : "rdm-rail-btn",
      onclick: () => dvcSetFilter("pins"),
    }, svg(ICONS.star, 12), h("span", { text: t("Preferiti") }), h("em", { text: String(pins.length) })),
    h("button", {
      class: !q && dv.filter === "recents" ? "rdm-rail-btn on" : "rdm-rail-btn",
      onclick: () => dvcSetFilter("recents"),
    }, svg(ICONS.history, 12, { stroke: 1.7 }), h("span", { text: t("Recenti") }), h("em", { text: String(recs.length) })),
    h("button", {
      class: !q && dv.filter === "browse" && !dv.path ? "rdm-rail-btn on" : "rdm-rail-btn",
      onclick: () => { dv.onClearSearch?.(); void go("", { keepSel: true }); },
    }, svg(ICONS.cloud, 12, { stroke: 1.7 }), h("span", { text: t("Radice") })));

  const rootBrowse = dv.browseCache.get(cacheKey(b.vault, "")) ?? (b.path === "" ? b : null);
  if (rootBrowse?.folders.length) {
    rail.append(h("div", { class: "rdm-rail-kicker", text: t("Cartelle") }));
    const renderNodes = (folders: DvcBrowse["folders"], depth: number) => {
      for (const f of folders) {
        const fk = cacheKey(b.vault, f.path);
        const isOpen = dv.treeOpen.has(fk);
        const isHere = !q && dv.filter === "browse" && dv.path.toLowerCase() === f.path.toLowerCase();
        const sub = dv.browseCache.get(fk);
        const row = h("div", {
          class: isHere ? "rdm-tree-item on" : "rdm-tree-item",
          style: `--depth:${depth}`,
          onclick: () => { dv.onClearSearch?.(); void go(f.path, { keepSel: true }); },
        },
        h("button", {
          class: "rdm-tree-exp",
          title: f.name,
          onclick: (ev: Event) => { ev.stopPropagation(); void toggleTreeFolder(b.vault, f.path); },
        }, svg(isOpen ? ICONS.chevronDown : ICONS.chevronRight, 10, { stroke: 2 })),
        h("button", {
          class: "rdm-tree-lbl",
          title: f.path,
          onclick: (ev: Event) => { ev.stopPropagation(); dv.onClearSearch?.(); void go(f.path, { keepSel: true }); },
        }, h("span", { text: f.name }), h("em", { text: String(f.count) })));
        rail.append(row);
        if (isOpen && sub?.folders.length && depth < 4) {
          renderNodes(sub.folders, depth + 1);
        }
      }
    };
    renderNodes(rootBrowse.folders, 0);
  }
  return rail;
}

function tieInlineBar(): HTMLElement | null {
  if (!dv.path || !dv.tieOpen) return null;
  const input = h("input", {
    class: "nc-input dvc-input",
    value: dv.tie,
    spellcheck: "false",
    "data-k": "tie",
    placeholder: t("Cliente di Zammad o 3CX (es. Farmacia Falchi)"),
  }) as HTMLInputElement;
  input.addEventListener("input", () => { dv.tie = input.value; });
  const add = () => {
    if (!dv.tie.trim()) return;
    tieFolder(dv.tie, { vault: dv.vault, path: dv.path });
    dvcSay(t("«{c}» porta a questa cartella.", { c: dv.tie.trim() }));
    dv.tie = "";
    dv.tieOpen = false;
    dv.onHeaderSync?.();
  };
  input.addEventListener("keydown", (e) => {
    e.stopPropagation();
    if (e.key === "Enter") add();
    else if (e.key === "Escape") { dv.tieOpen = false; draw(); }
  });
  return h("div", { class: "dvc-tie" },
    h("span", { class: "dvc-tie-label", text: t("Cliente") }),
    input,
    btn(t("Collega"), add, t("Su un ticket Zammad o una chiamata 3CX di questo cliente, RDM apre questa cartella")),
    btn(t("Annulla"), () => { dv.tieOpen = false; draw(); }));
}

function buildNarrowStrip(b: DvcBrowse): HTMLElement | null {
  const pins = getDvcPins();
  const recs = getDvcRecents();
  if (b.vaults.length <= 1 && !pins.length && !recs.length) return null;

  const strip = h("div", { class: "rdm-narrow-strip" });
  if (b.vaults.length > 1) {
    for (const v of b.vaults) {
      strip.append(h("button", {
        class: v.id === b.vault ? "rdm-pill on" : "rdm-pill",
        onclick: () => { if (v.id !== dv.vault) { dv.vault = v.id; void go(""); } },
      }, svg(ICONS.cloud, 11, { stroke: 1.7 }), h("span", { text: v.name })));
    }
  }
  strip.append(h("button", {
    class: dv.filter === "browse" ? "rdm-pill on" : "rdm-pill",
    onclick: () => dvcSetFilter("browse"),
  }, svg(ICONS.rdmFolder, 10, { stroke: 1.8 }), h("span", { text: t("Cartelle") })));
  if (pins.length) {
    strip.append(h("button", {
      class: dv.filter === "pins" ? "rdm-pill on" : "rdm-pill",
      onclick: () => dvcSetFilter("pins"),
    }, svg(ICONS.star, 10), h("span", { text: `${t("Preferiti")} · ${pins.length}` })));
  }
  if (recs.length) {
    strip.append(h("button", {
      class: dv.filter === "recents" ? "rdm-pill on" : "rdm-pill",
      onclick: () => dvcSetFilter("recents"),
    }, svg(ICONS.history, 10, { stroke: 1.8 }), h("span", { text: `${t("Recenti")} · ${recs.length}` })));
  }
  return strip;
}

function buildCenterList(b: DvcBrowse): HTMLElement {
  const center = h("div", { class: "rdm-center" });
  const q = dv.searchQuery.trim();

  const narrowStrip = !q ? buildNarrowStrip(b) : null;
  if (narrowStrip) center.append(narrowStrip);

  const tieBar = tieInlineBar();
  if (tieBar) center.append(tieBar);

  const listEl = h("div", { class: "rdm-flat-list" });

  if (q) {
    center.append(h("div", { class: "rdm-zone-head" },
      h("span", { class: "rdm-kicker", text: dv.searchLoading ? t("Cerco nel cloud…") : t("Risultati · {n}", { n: dv.searchFound.length }) })));
    if (dv.searchLoading && !dv.searchFound.length) {
      listEl.append(rdmSkelRows(5));
    } else {
      const folders = dv.typeFilter ? [] : dv.searchFound.filter((x) => x.kind === "Group");
      const allEntries = dv.searchFound.filter((x) => x.kind !== "Group");
      const chips = typeChips(allEntries);
      if (chips) center.append(chips);
      const entries = byType(allEntries);
      if (!folders.length && !entries.length) {
        listEl.append(h("div", { class: "rdm-empty-state" },
          svg(ICONS.search, 22, { stroke: 1.5 }),
          h("b", { text: t("Niente nel cloud con «{q}»", { q }) }),
          h("span", { text: t("Prova con il nome del cliente, un IP, un utente o il tipo di connessione.") })));
      } else {
        if (folders.length) {
          listEl.append(h("div", { class: "rdm-list-label" }, h("span", { text: t("Cartelle") }), h("em", { text: String(folders.length) })));
          for (const f of folders) {
            listEl.append(flatFolderRow(f.vault, { name: f.name, path: f.path || [f.folder, f.name].filter(Boolean).join("\\"), count: 0 }, "sf"));
          }
        }
        const groups = new Map<string, DvcItem[]>();
        for (const e of entries) {
          const key = e.folder || t("Radice");
          const arr = groups.get(key) ?? [];
          arr.push(e);
          groups.set(key, arr);
        }
        for (const [folder, items] of groups) {
          listEl.append(h("div", { class: "rdm-list-label" },
            h("span", { text: rdmFolderTail(folder, 2) || folder }),
            h("em", { text: String(items.length) })));
          for (const e of items) listEl.append(flatEntryRow(e, { showFolder: false, prefix: "srch" }));
        }
      }
    }
    center.append(listEl);
    return center;
  }

  if (dv.filter === "pins") {
    const pins = getDvcPins().map((p) => findEntryById(p.id) ?? p);
    center.append(h("div", { class: "rdm-zone-head" },
      h("span", { class: "rdm-kicker", text: t("Preferiti") }),
      h("span", { class: "rdm-kicker", text: String(pins.length) })));
    if (pins.length) for (const p of pins) listEl.append(flatEntryRow(p, { showFolder: true, prefix: "pin" }));
    else listEl.append(h("div", { class: "rdm-empty-state" }, svg(ICONS.star, 22), h("b", { text: t("Nessun preferito") })));
    center.append(listEl);
    return center;
  }

  if (dv.filter === "recents") {
    const recs = getDvcRecents();
    center.append(h("div", { class: "rdm-zone-head" },
      h("span", { class: "rdm-kicker", text: t("Recenti") }),
      h("span", { class: "rdm-kicker", text: String(recs.length) })));
    if (recs.length) for (const r of recs) listEl.append(flatEntryRow(r, { showFolder: true, prefix: "rec" }));
    else listEl.append(h("div", { class: "rdm-empty-state" }, svg(ICONS.history, 22, { stroke: 1.5 }), h("b", { text: t("Nessuna voce recente") })));
    center.append(listEl);
    return center;
  }

  // Folder browse mode: subtle breadcrumbs + create links
  const parts = b.path ? b.path.split("\\") : [];
  const headTrail = h("div", { class: "rdm-zone-head" },
    h("div", { class: "rdm-trail" },
      h("button", { class: "rdm-trail-btn", onclick: () => void go("", { keepSel: true }) },
        h("span", { text: b.vaults.find((v) => v.id === b.vault)?.name ?? "Cloud" })),
      ...parts.flatMap((p, i) => {
        const to = parts.slice(0, i + 1).join("\\");
        return [
          h("span", { class: "dvc-sep", text: "›" }),
          i === parts.length - 1
            ? h("b", { class: "rdm-trail-cur", text: p })
            : h("button", { class: "rdm-trail-btn", onclick: () => void go(to, { keepSel: true }) }, h("span", { text: p })),
        ];
      })),
    b.path && !dv.form
      ? h("div", { class: "rdm-zone-acts" },
        h("button", { class: "dvc-new-btn", type: "button", title: t("Crea una voce di qualsiasi tipo in questa cartella"),
          onclick: (ev: Event) => { ev.stopPropagation(); dv.form = { kind: "pick" }; dv.result = null; dv.preview = null; dv.error = ""; draw(); State.notify(); } },
          h("span", { class: "dvc-new-plus", text: "+" }), h("span", { text: t("Nuova voce") })))
      : null);
  center.append(headTrail);

  if (dv.loadingBrowse) {
    listEl.append(rdmSkelRows(5));
  } else {
    const res = resultPart();
    if (res) listEl.append(res);
    const form = formPart();
    if (form) {
      listEl.append(form);
    } else {
      if (!b.path) {
        const pins = getDvcPins().map((p) => findEntryById(p.id) ?? p);
        const recs = getDvcRecents().filter((r) => !pins.some((p) => p.id === r.id));
        if (pins.length) {
          listEl.append(h("div", { class: "rdm-list-label" }, h("span", { text: t("Preferiti") }), h("em", { text: String(pins.length) })));
          for (const p of pins) listEl.append(flatEntryRow(p, { showFolder: true, prefix: "pin" }));
        }
        if (recs.length) {
          listEl.append(h("div", { class: "rdm-list-label" }, h("span", { text: t("Recenti") }), h("em", { text: String(recs.length) })));
          for (const r of recs.slice(0, 4)) listEl.append(flatEntryRow(r, { showFolder: true, prefix: "rec" }));
        }
      }

      if (b.folders.length) {
        listEl.append(h("div", { class: "rdm-list-label" }, h("span", { text: t("Cartelle") }), h("em", { text: String(b.folders.length) })));
        for (const f of b.folders) listEl.append(flatFolderRow(b.vault, f));
      }
      if (b.entries.length) {
        const chips = typeChips(b.entries);
        const shown = byType(b.entries);
        if (b.folders.length) {
          listEl.append(h("div", { class: "rdm-list-label" }, h("span", { text: t("Voci") }), h("em", { text: String(shown.length) })));
        }
        if (chips) listEl.append(chips);
        for (const e of shown) listEl.append(flatEntryRow(e));
      }
      if (!b.folders.length && !b.entries.length && (b.path || (!getDvcPins().length && !getDvcRecents().length))) {
        listEl.append(h("div", { class: "rdm-empty-state compact" },
          svg(ICONS.rdmFolder, 20, { stroke: 1.5 }),
          h("b", { text: t("Cartella vuota.") })));
      }
    }
  }

  center.append(listEl);
  return center;
}

function draw() {
  const ws = dv.ws;
  if (!ws) return;
  const focused = ws.ownerDocument.activeElement;
  const keep = focused instanceof HTMLInputElement && ws.contains(focused) ? focused.dataset.k ?? "" : "";
  const listScrolled = ws.querySelector(".rdm-flat-list")?.scrollTop ?? 0;
  const railScrolled = ws.querySelector(".rdm-tree-rail")?.scrollTop ?? 0;
  const detailScrolled = ws.querySelector(".rdm-detail-pane")?.scrollTop ?? 0;
  clear(ws);

  const b = dv.browse;
  if (!b || !b.vaults.length) {
    ws.classList.remove("has-detail");
    if (dv.loadingBrowse) {
      ws.append(h("div", { class: "rdm-center" }, rdmSkelRows(5)));
    } else {
      ws.append(h("div", { class: "rdm-center" },
        h("div", { class: "rdm-empty-state" },
          svg(ICONS.cloud, 24, { stroke: 1.5 }),
          h("b", { text: t("Devolutions Cloud non sincronizzato") }),
          h("span", { text: t("Nessun vault letto: premi Sincronizza (in alto) dopo aver messo indirizzo, Key e Secret in Impostazioni → Remote Desktop Manager.") }))));
    }
    return;
  }

  ws.classList.toggle("has-detail", !!dv.sel);
  // A form open: the details step aside and the form gets their room (wide card).
  ws.classList.toggle("has-form", !!dv.form);
  ws.append(buildTreeRail(b), buildCenterList(b), detailPane());

  const toastHost = ws.parentElement?.querySelector<HTMLElement>(".rdm-toast");
  if (toastHost) {
    const activeClip = dv.clipWait && dv.clipWait.until > Date.now() ? dv.clipWait : null;
    const text = dv.note || activeClip?.note || "";
    const toastDrain = activeClip ? drainBar(activeClip.until, activeClip.totalMs, { color: "#22c55e" }) : null;
    toastHost.replaceChildren(h("span", { text }), toastDrain ?? "");
    toastHost.classList.toggle("has-drain", !!toastDrain);
    toastHost.style.display = text ? "" : "none";
  }

  const listEl = ws.querySelector(".rdm-flat-list");
  if (listEl) listEl.scrollTop = listScrolled;
  const railEl = ws.querySelector(".rdm-tree-rail");
  if (railEl) railEl.scrollTop = railScrolled;
  const detailEl = ws.querySelector(".rdm-detail-pane");
  if (detailEl) detailEl.scrollTop = detailScrolled;

  if (keep) {
    const again = Array.from(ws.querySelectorAll("input")).find((i) => i.dataset.k === keep);
    again?.focus();
  }
}

export function dvcHandleEscape(): boolean {
  if (dv.tieOpen) {
    dv.tieOpen = false;
    draw();
    return true;
  }
  if (dv.form) {
    dv.form = null;
    dv.preview = null;
    dv.error = "";
    draw();
    return true;
  }
  if (dv.del && !dv.del.busy) {
    dv.del = null;
    draw();
    return true;
  }
  if (dv.sel) {
    hideAll();
    dv.sel = "";
    dv.selItem = null;
    draw();
    return true;
  }
  return false;
}

export function dvcSetActiveKey(key: string) {
  dv.activeKey = key;
}

/** Mounts Devolutions Cloud inside `ws` and warms the live PowerShell connection. */
export function dvcMount(ws: HTMLElement, onHeaderSync: () => void) {
  const firstMount = dv.ws !== ws;
  dv.ws = ws;
  dv.onHeaderSync = onHeaderSync;
  warmOnce();
  if (firstMount || !dv.browse) {
    void go(dv.path);
  } else {
    draw();
  }
}
