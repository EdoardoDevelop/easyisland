// Thin wrapper over the Tauri commands/events. Every call is a no-op when the
// page is opened in a plain browser, so the island can be iterated on with
// `npm run dev` alone.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import type { AppMenuLine, ChatAlt, Settings, WidgetStatus, PickedWindow, AgentTaskItem, Skill, Custom, CustomRecord, IslandLayout, NewsItem, NewsProposal } from "./state";
import type { RecapHistory } from "../island/recap";

export const IS_TAURI =
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

/** meaning_local.rs Status: the model for «Ricerca per significato» on this PC. */
export interface MeaningLocalStatus {
  ready: boolean;
  busy: boolean;
  percent: number;
  error: string;
  download_mb: number;
  disk_mb: number;
}

export interface WorkEntry {
  name: string;
  rel: string;
  dir: boolean;
  size: number;
  at: number;
}

export interface WorkListing {
  root: string;
  rel: string;
  entries: WorkEntry[];
  more: boolean;
}

/** A supplier's portal taught to EasyIsland (portals.rs `Portal`). */
export interface PortalRecipe {
  id: string;
  name: string;
  site: string;
  searchUrl: string;
  json: boolean;
  login: boolean;
  dvcEntry: string;
  vatIncluded: boolean | null;
  notes: string;
  lastOk: string;
  lastError: string;
  uses: number;
}

export interface TelegramInfo {
  token: boolean;
  running: boolean;
  bot: string;
  linked: boolean;
  name: string;
  error: string | null;
}

/** Impostazioni → Condivisione: the link to easymemory (easymemory.rs `Info`). */
export interface EasymemoryInfo {
  /** The address as typed. */
  url: string;
  token: boolean;
  connected: boolean;
  error: string | null;
  group: string;
  person: { id: string; name: string };
  link: { id: string; pc: string };
  people: { id: string; name: string; left?: unknown }[];
  myLinks: { id?: string; pc?: string; [k: string]: unknown }[];
  pcDefault: string;
}

/** A file sent to or by this person (easymemory `src/file.rs`). */
export interface EasymemoryFile {
  id: string;
  nome: string;
  dimensione: number;
  nota: string;
  creato: string;
  scade: string;
  da: { id: string; nome: string };
  a: { id: string; nome: string }[];
  /** Sent from this PC. */
  mio: boolean;
  preso_qui: boolean;
  presi: { persona: string; pc: string; quando: string }[];
}

export interface EasymemoryFiles { file: EasymemoryFile[]; usati: number; limite_file: number; limite_gruppo: number; giorni: number }

export interface EasymemoryInvite {
  id?: string;
  codice?: string;
  tipo?: string;
  nome?: string;
  scade?: string;
}

export interface EasymemoryPreview {
  id: string;
  tipo: "pagina" | "nota";
  fonte: string;
  titolo: string;
  alias: string[];
  riassunto: string;
  testo: string;
  /** Lines taken out (1-based): they look like passwords or keys. */
  tolte: number[];
  condivisa: boolean;
  /** Shared already: lines added since it was last sent (they wait for a look). */
  nuove?: string[];
}

/** One entry of the share window (easymemory_condivisa::PlanItem). */
export interface EasymemoryPlanItem extends EasymemoryPreview {
  suggerita: boolean;
  motivo: string;
  /** Shared with a text written by hand: it does not follow the page. */
  aMano: boolean;
}

export interface EasymemoryPlan {
  principale: EasymemoryPlanItem;
  collegate: EasymemoryPlanItem[];
  mancanti: string[];
}

/** A row of the memory window's «Condivisione» view (easymemory_condivisa::ViewRow). */
export interface ShareRow {
  id: string;
  tipo: "pagina" | "nota";
  chiave: string;
  titolo: string;
  data: string;
  stato: "mia" | "auto" | "attesa" | "mano" | "gruppo";
  autore: string;
  bloccata: boolean;
  /** The row with the same title on the other side, or "". */
  anche: string;
  /** The shared entry's id, "" when not shared. */
  voce: string;
  /** Open to the group's changes. */
  aperta?: boolean;
}

/** The same page from more people (easymemory_condivisa::Clash). */
export interface ShareClash {
  chiave: string;
  titolo: string;
  stato: "contenuta" | "diverse";
  versioni: { id: string; autore: string; testo: string }[];
  proposta: string;
  impronta: string;
}

export interface ShareOverview {
  collegato: boolean;
  righe: ShareRow[];
  suggerimenti: { tipo: "collegate" | "uguali"; testo: string; voci: string[] }[];
}

export interface EasymemoryShared {
  mine: { id: string; tipo: string; fonte: string; titolo: string; versione: number }[];
  others: { id: string; autore: { id: string; name: string }; autore_uscito: boolean; tipo: string; titolo: string; riassunto: string; versione: number; aggiornata: string }[];
}

export interface EasymemoryNote {
  id: string;
  voce: string;
  da: { id: string; nome: string };
  testo: string;
  creata: string;
}

export interface CatalogCard {
  id: string;
  tipo: "abilita" | "integrazione" | "ricetta" | "mcp";
  nome: string;
  descrizione: string;
  versione: number;
  file: { nome: string; hash: string; dimensione: number }[];
  esegue: { comandi: string[]; script: string[] };
  /** As the author declares them. */
  server: string[];
  /** Names only: the values are asked when installing. */
  chiavi: string[];
  cartelle: string[];
  note_versione: string;
  autore?: { id: string; nome: string };
}

export interface CatalogMcp {
  nome: string;
  descrizione: string;
  comando: string;
  argomenti: string[];
  chiavi: string[];
  server: string[];
}

export interface CatalogLocal { id: string; tipo: string; locale: string; versione: number; mio: boolean }

export interface CatalogOwn { tipo: string; locale: string; nome: string; descrizione: string; pubblicata: CatalogLocal | null }

export interface CatalogItem {
  id: string;
  tipo: string;
  nome: string;
  descrizione: string;
  autore: { id: string; nome: string } | string;
  autore_uscito?: boolean;
  versione: number;
  aggiornata?: string;
  installazioni?: number;
  installata: number | null;
  mia: boolean;
}

/** A file that would become a skill (skillimport.rs `Candidate`). */
export interface SkillCandidate {
  path: string;
  id: string;
  name: string;
  description: string;
  /** The folder it sits in, "" at the top. */
  group: string;
  kind: "agent" | "skill" | "markdown";
  body: string;
  dropped: string[];
  exists: boolean;
  tooLong: boolean;
}

export interface SkillScan {
  root: string;
  items: SkillCandidate[];
  ignored: number;
  truncated: boolean;
  existing: number;
  max: number;
}

/** What gets saved (skillimport.rs `Pick`). */
export interface SkillPick {
  name: string;
  description: string;
  body: string;
  replace?: boolean;
}

/** In the browser (npm run dev, ?foto): a drawn stand-in for a photo, its colour from the name. */
function demoPicture(path: string): string | null {
  if (/mancante/i.test(path)) return null;
  let hue = 0;
  for (const ch of path) hue = (hue * 31 + ch.charCodeAt(0)) % 360;
  const wide = /panorama|schermata/i.test(path);
  const [w, hh] = wide ? [480, 270] : [360, 480];
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${hh}"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="hsl(${hue},55%,55%)"/><stop offset="1" stop-color="hsl(${(hue + 60) % 360},45%,25%)"/></linearGradient></defs><rect width="100%" height="100%" fill="url(#g)"/><circle cx="${w * 0.7}" cy="${hh * 0.3}" r="${hh * 0.12}" fill="rgba(255,255,255,.55)"/><path d="M0 ${hh} L${w * 0.35} ${hh * 0.55} L${w * 0.6} ${hh * 0.8} L${w * 0.8} ${hh * 0.6} L${w} ${hh} Z" fill="rgba(0,0,0,.35)"/></svg>`;
  return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
}

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T | null> {
  if (!IS_TAURI) return null;
  try {
    return await invoke<T>(cmd, args);
  } catch (err) {
    console.error(`[easyisland] ${cmd} failed`, err);
    return null;
  }
}

export interface NetAdapter {
  index: number;
  name: string;
  up: boolean;
  wireless: boolean;
  virtualHost: boolean;
  dhcp: boolean;
  dnsAuto: boolean;
  addresses: { ip: string; prefix: number }[];
  gateway: string;
  dns: string[];
  main: boolean;
}

export interface NetConfigInput {
  index: number;
  dhcp: boolean;
  ip: string;
  mask: string;
  gateway: string;
  dnsAuto: boolean;
  dns: string[];
  /** A new VLAN ID (0 = none) with the driver's keyword; absent = unchanged. */
  vlan?: number;
  vlanKeyword?: string;
}

/** An adapter's VLAN ID as its driver exposes it (netconfig.rs network_vlan). */
export interface NetVlan {
  keyword: string;
  value: number;
  min: number;
  max: number;
}

export interface BootInfo {
  settings: Settings;
  /** Logical screen rect of the monitor the island lives on. */
  screen: { x: number; y: number; width: number; height: number; scale: number };
  version: string;
  hookPath: string;
  openSearch?: boolean;
  /** `--do <what>` of the first start (a Start menu shortcut): handled like a second start's. */
  launch?: string | null;
  /** Started by Windows at sign-in: the Launcher stays closed. */
  autostarted?: boolean;
  /** The Launcher as Rust made the island's window for this run (island::launcher()): the page follows it, not the settings. */
  launcher?: boolean;
  /** The Launcher opens as EasyIsland starts («Apri la finestra all'avvio»). */
  openLauncher?: boolean;
}

/** A newer EasyIsland on GitHub. */
export interface UpdateInfo {
  version: string;
  current: string;
  notes: string;
}

export interface ClaudeCliStatus {
  found: boolean;
  path: string;
  loggedIn: boolean;
  /** "cli" (installed on its own), "vscode" (the VS Code extension's copy), "desktop" (the Claude app's). */
  source?: string;
}

/** A model of a chat engine, with its price when the engine says it (openai.rs, opencode.rs). */
export interface ModelOption {
  id: string;
  price?: "free" | "paid" | "local";
  /** Dollars per million tokens, input / output. */
  cost?: string;
}

/** A tool of EasyIsland that changed something (permits.rs «Cosa ho fatto»). */
export interface DoneItem {
  id: string;
  /** Milliseconds since 1970. */
  at: number;
  tool: string;
  what: string;
  /** "" = the chat; else the task's title. */
  task: string;
  /** Ran without a click. */
  alone: boolean;
  /** Present when it can be taken back. */
  undo?: { kind: string };
  undone: boolean;
}

/** The summary of the day written by an engine (giornata.rs). */
export interface DayText {
  which: string;
  day: string;
  text: string;
  error: string;
  busy: boolean;
}

/**
 * An event or element of the island's own page (not of a popped-out window).
 * No `instanceof`: a popped-out window is another realm, its elements are not
 * this page's Node (tried 17 Nov 2026: they passed as the island's).
 */
export function inIslandPage(from: Event | Node): boolean {
  const node = ("type" in from && "target" in from ? from.target : from) as Node | null;
  if (!node || typeof node.nodeType !== "number") return true;
  return node === document || node.ownerDocument === document;
}

/** A file found by the search field (pcfind.rs). */
export interface PcFile { name: string; path: string; folder: string; dir: boolean; recent: boolean }
/** An open window of another program (pcfind.rs). */
export interface PcWindow { id: number; appName: string; title: string }

/**
 * The docked Anteprima is a browser laid over this window (preview.rs pane):
 * nothing of the page can be drawn above it. While something must be (a
 * diagram at full size, diagram.ts), it is hidden and comes back where the
 * page last placed it.
 */
const paneLast = { x: 0, y: 0, w: 0, h: 0 };
let paneCovers = 0;
const paneSend = () => (paneCovers > 0
  ? call<void>("preview_pane", { x: 0, y: 0, w: 0, h: 0 })
  : call<void>("preview_pane", { ...paneLast }));

export const Bridge = {
  boot: () => call<BootInfo>("boot"),

  saveSettings: (settings: Settings) => call<void>("save_settings", { settings }),

  /** Shrink the window down to the invisible wake strip (hidden) or back to full. */
  /** Open or closed: closing takes a dragged open island back to the character's place. */
  /** `place`: this opening goes there instead of `islandPlace` (the launch greeting). */
  /** Answers how far the window could not follow the bar's element of a "pop:<x>" place (logical px). */
  setExpanded: (expanded: boolean, place: string | null = null) => call<number>("set_expanded", { expanded, place }),
  setCollapsed: (collapsed: boolean, width?: number, height?: number) =>
    call<void>("set_collapsed", { collapsed, width, height }),

  /**
   * Pushes the island shape in window coordinates. Rust flips click-through from
   * its own cursor poll, so the flag is never a frame behind a click.
   */
  setIslandRect: (x: number, y: number, width: number, height: number) =>
    call<void>("set_island_rect", { x, y, width, height }),

  /** Give the window keyboard focus (chat field) and take it away again. */
  /**
   * The island's window takes (true) or leaves the keyboard. `from`: the
   * click or field asking; one in another window (a view popped out,
   * popout.ts) never brings the island forward (17 Nov 2026: a click in the
   * popped-out chat's field raised the island and took the keys).
   */
  focusWindow: (focused: boolean, from?: Event | Node | null) =>
    focused && from && !inIslandPage(from) ? Promise.resolve(null) : call<void>("focus_window", { focused }),
  /** 📌 on: the open island as an ordinary app window (taskbar, not always on top). island.rs → set_app_mode. */
  setAppMode: (on: boolean) => call<void>("set_app_mode", { on }),
  /** Click on the character: the open island behind another window comes forward (true); in front, false. island.rs → to_front. */
  islandToFront: () => call<boolean>("island_to_front"),
  minimizeIsland: () => call<void>("minimize_island"),
  /** Windows' preview of a picture (thumbs.rs); null for other files. */
  /** La Raccolta (collect.rs): the collection as JSON, "" for none. */
  collectLoad: () => call<string>("collect_load"),
  collectSave: (json: string) => call<void>("collect_save", { json }),
  /** Where the selection just read came from: app, title and, from a browser, the page. */
  collectSource: (text: string) => call<{ exe: string; title: string; url: string }>("collect_source", { text }),
  fileThumb: (path: string) => call<string | null>("file_thumb", { path }),
  chatPicture: (path: string) => IS_TAURI ? call<string | null>("chat_picture", { path }) : Promise.resolve(demoPicture(path)),
  /** A quick action's automatic icon (thumbs.rs): the program's, or the site's favicon. */
  programIcon: (target: string) => call<string | null>("program_icon", { target }),
  siteIcon: (url: string) => call<string | null>("site_icon", { url }),
  /** The user's PNG in place of the character (logo.rs): a data: URL in, a data: URL out. */
  logoSave: (data: string) => call<void>("logo_save", { data }),
  logoLoad: () => call<string | null>("logo_load"),
  logoClear: () => call<void>("logo_clear"),
  /** The pinned island behind other windows: flash its taskbar button. */
  flashIfBehind: () => call<void>("flash_if_behind"),
  /** The notification-area menu at the cursor (tray.rs `popup`). */
  showIslandMenu: () => call<void>("show_island_menu"),
  isFolder: (path: string) => call<boolean>("is_folder", { path }),

  reposition: () => call<void>("reposition"),
  /** The window the open island needs, logical px (island.rs `set_panel_size`). */
  setPanelSize: (width: number, height: number) => call<void>("set_panel_size", { width, height }),
  /** The largest the window may be on the island's screen: [width, height], logical px. */
  // `npm run dev` with `?wide`: the browser window is the work area (a big island to look at).
  panelLimits: () => (!IS_TAURI && new URLSearchParams(location.search).has("wide") ? Promise.resolve([innerWidth, innerHeight] as [number, number]) : call<[number, number]>("panel_limits")),

  /** "Copia info PC": the text it put on the clipboard. */
  copyPcInfo: () => callOrThrow<string>("copy_pc_info"),
  /** Rete: the adapters with their address and DNS settings (netconfig.rs). */
  networkAdapters: () => call<NetAdapter[]>("network_adapters"),
  /** Rete: applies an adapter's settings as administrator (Windows asks). */
  networkApply: (config: NetConfigInput) => callOrThrow<void>("network_apply", { config }),
  /** Rete: the adapter's VLAN ID, or null when its driver has none. */
  networkVlan: (index: number) => call<NetVlan>("network_vlan", { index }),
  /** Rete: a continuous ping in a new terminal; "gateway" = the main adapter's. */
  networkPing: (target: string) => callOrThrow<string>("network_ping", { target }),
  /** "Davanti al cliente" right now: why, or null. */
  presenceState: () => call<string | null>("presence_state"),
  /** The fixed bar's system elements now shown: barsys.rs reads only those. */
  barSysWatch: (kinds: string[]) => call<void>("bar_sys_watch", { kinds }),
  /** Volume, brightness, mute, a Windows panel, the power menu (barsys.rs). */
  barSysDo: (what: string, arg?: number, path?: string) => call<void>("bar_sys_do", { what, arg, path }),
  /** «Personalizza la barra»: settings ↔ fixed bar (lib.rs bar_edit_relay). */
  barEditRelay: (to: "bar" | "editor", payload: Record<string, unknown>) => call<void>("bar_edit_relay", { to, payload }),
  /** The «Personalizza la barra» window (bar_editor.rs): shown, the bar in its customize mode. */
  openBarEditor: () => call<void>("open_bar_editor"),
  closeBarEditor: () => call<void>("close_bar_editor"),
  /** The fixed bar that hides by itself: the mouse came (true) or left. */
  barReveal: (on: boolean) => call<void>("bar_reveal", { on }),
  /** «Notizie»: the subjects the memory proposes, without the excluded ones (news.rs). */
  newsProposals: (excluded: string[]) => call<NewsProposal[]>("news_proposals", { excluded }),
  /** «Scegli adesso»: the engine picks among the memory's subjects now; how many were added. */
  newsAuto: () => callOrThrow<number>("news_auto"),
  /** A news' thumbnail as a data URL (news.rs fetches and keeps it), null without one. */
  newsImage: (id: string) => call<string | null>("news_image", { id }),
  /** The news kept, newest first; `newsRefresh` checks now and says how many are new. */
  newsItems: () => call<NewsItem[]>("news_items"),
  newsRefresh: () => callOrThrow<number>("news_refresh"),
  /** «Salva»: the news goes to the memory's da-leggere. */
  newsSave: (title: string, link: string, source: string) => callOrThrow<string>("news_save", { title, link, source }),
  /** What the user said of each subject: «Di più» +1, «Non mi interessa» −1. */
  newsTaste: () => call<Record<string, number>>("news_taste"),
  /** «Non mi interessa» (`more` false) or «Di più» (which also searches the same story now). */
  newsFeedback: (id: string, more: boolean) => callOrThrow<{ topic: string; taste: number; added: number }>("news_feedback", { id, more }),
  /** «Tienilo»: the subject's taste starts again from zero. */
  newsKeep: (topic: string) => call<void>("news_keep", { topic }),
  /** A Windows menu at the bar; a line comes back as the tray's `bar:<key>`. */
  barMenu: (entries: [string, string][]) => call<void>("bar_overflow_menu", { entries }),
  /** The program in front's own menu, for the window title's card (appmenu.rs). */
  appMenuRead: () => call<{ items: AppMenuLine[] }>("app_menu_read"),
  /** A line of that menu, to the program. */
  appMenuRun: (line: number) => call<void>("app_menu_run", { line }),
  /** "Prova" for messages from scripts. */
  notifyTest: () => callOrThrow<void>("notify_test"),

  /** Moves the window while the character is dragged; `endDrag` saves where it was left. */
  dragIsland: (dx: number, dy: number) => call<void>("drag_island", { dx, dy }),
  /** The open island's offset from home; the file or folder the character was dropped on (lib.rs `end_drag`). */
  endDrag: () => call<{ offset: [number, number] | null; path: string | null }>("end_drag"),

  openUrl: (url: string) => call<void>("open_url", { url }),

  /** "Open terminal" → opens the folder in VS Code when `code` is on PATH. */
  openInVSCode: (path: string | null) => call<boolean>("open_in_vscode", { path }),
  vscodeInstalled: () => call<boolean>("vscode_installed"),
  /** `code -g file:line`, for the diff view's ↗. */
  openFileInVSCode: (file: string, line: number) => call<boolean>("open_file_in_vscode", { file, line }),
  /** The newer version on GitHub, or null (throws when the check fails). */
  updateCheck: () => callOrThrow<UpdateInfo | null>("update_check"),
  /** Downloads, verifies and runs the new installer; the app closes and restarts. */
  updateInstall: () => callOrThrow<void>("update_install"),
  /** Brings back the app a Claude Code session runs in (Claude, VS Code, a terminal). */
  /** Back to where a session runs; a task of EasyIsland (tasks.rs) opens Impostazioni → Flussi. */
  openSession: (host: string | null, path: string | null) =>
    host === "compiti" ? call<string>("open_settings_at", { page: "compiti", item: "" }) : call<string>("open_session", { host, path }),

  quit: () => call<void>("quit_app"),

  openSettingsWindow: () => call<void>("open_settings_window"),
  /** The settings on `page`, with `item` (an integration, a widget, an action) open. */
  openSettingsAt: (page: string, item = "") => call<void>("open_settings_at", { page, item }),

  /** Writes to %LOCALAPPDATA%\EasyIsland\easyisland.log, next to the Rust lines. */
  log: (message: string) => call<void>("log_line", { message }),
  /** The screens: [setting value ("monitor:<name>"), label], the main one first. */
  monitorList: () => call<[string, string][]>("monitor_list"),
  /** The resting character shown by its own window (docs/due-webview.md), or not. */
  characterRest: (on: boolean) => call<void>("character_rest", { on }),
  /** The compact character's window over the badge: [x, y, w, h] in the island window's px, or null. */
  characterSpot: (spot: [number, number, number, number] | null, open = false) => call<void>("character_spot", { spot, open }),
  /** How far the open island moves away from the character (logical px), so it opens beside it. */
  characterClearance: (dx: number, dy: number) => call<void>("character_clearance", { dx, dy }),

  // ── Claude Code hooks ─────────────────────────────────────────────────────
  /** `agent`: "codex", "cursor", "copilot", "antigravity"… for their hooks; absent = Claude Code. */
  hooksStatus: (agent?: string) => call<HookStatus>("hooks_status", { agent: agent ?? null }),
  /** Diff to show before anything is written. `install: false` previews removal. */
  hooksPreview: (install: boolean, agent?: string) =>
    callOrThrow<HookPreview>("hooks_preview", { install, agent: agent ?? null }),
  /**
   * Writes ~/.claude/settings.json — only ever after an explicit click, and only
   * when the file still matches the preview the user looked at.
   */
  hooksApply: (install: boolean, fingerprint: string, agent?: string) =>
    callOrThrow<string>("hooks_apply", { install, fingerprint, agent: agent ?? null }),

  approvalDecision: (requestId: string, decision: "allow" | "deny" | "always" | "job") =>
    call<void>("approval_decision", { requestId, decision }),
  /** "The card is up" — until this lands the relay only waits a moment. */
  approvalAck: (requestId: string) => call<void>("approval_ack", { requestId }),

  /** Answers to an AskUserQuestion: question text → chosen label(s). */
  approvalAnswers: (requestId: string, answers: Record<string, string>) =>
    call<void>("approval_answers", { requestId, answers }),
  /** "Nobody can act on this" — Claude Code asks in the terminal right away. */
  approvalDecline: (requestId: string) => call<void>("approval_decline", { requestId }),

  // ── Chat, files, secrets ──────────────────────────────────────────────────
  /**
   * One chat turn in the open conversation `sid` (lib.rs Chats). The API key and
   * any file bytes never leave Rust. `log`: its id in the history, once saved.
   */
  chatFolders: () => callOrThrow<string[]>("chat_folders"),
  chatBranch: (folder: string) => call<string>("chat_branch", { folder }),
  chatPickFolder: (start: string | null) => callOrThrow<string | null>("chat_pick_folder", { start }),
  chatSend: (sid: string, query: string, context: ChatContext | null, engine: string | null = null, auto = false, folder: string | null = null, relay = false, effort: string | null = null, mode = "", model: string | null = null, fast = false, agents = false) =>
    callOrThrow<{ text: string; log: string | null; context: [number, number] | null; mode: string; note?: string | null; plan?: string | null; usage?: import("./state").TurnUsage | null; direct?: boolean; command?: import("./state").ChatCommand | null; meaning?: [string, number][]; memory?: string[] }>("chat_send", { sid, query, context, engine, auto, folder, relay, effort, mode: mode || null, model, fast, agents }),
  /** Model ids an OpenAI-compatible engine offers (Impostazioni → Chat). */
  chatModels: (engine: string, url: string | null) => callOrThrow<ModelOption[]>("chat_models", { engine, url }),
  /** Impostazioni → Chat → Modello sul PC (local_model.rs): this PC, the catalog, the server. */
  localModelStatus: async () => IS_TAURI ? call<LocalModelStatus>("local_model_status") : PREVIEW_LOCAL_MODEL,
  /** The engine when missing, then the model ("runtime" = only the engine); progress as `local-model-progress`. */
  localModelDownload: (id: string) => callOrThrow<void>("local_model_download", { id }),
  localModelCancel: () => call<void>("local_model_cancel"),
  localModelDelete: (id: string) => callOrThrow<void>("local_model_delete", { id }),
  /** Windows' open dialog for a .gguf file; null when cancelled. */
  localModelPick: () => callOrThrow<string | null>("local_model_pick"),
  localModelStop: () => call<void>("local_model_stop"),
  /** «Prova»: how fast the model writes here, and where. */
  localModelBench: (model: string) => callOrThrow<LocalModelBench>("local_model_bench", { model }),
  /** Impostazioni → Chat → Antigravity: is its CLI (agy) on this PC (antigravity.rs). */
  antigravityStatus: () => call<{ found: boolean; path: string }>("antigravity_status"),
  /** Impostazioni → Telegram → «Vocali»: the models of a service that take audio, cheapest first (transcribe.rs). */
  voiceModels: (service: string) => callOrThrow<ModelOption[]>("voice_models", { service }),
  /** "Ferma": ends the turn of that conversation (lib.rs chat_stop); chatSend then fails with "Interrotta.". */
  chatStop: (sid: string) => call<void>("chat_stop", { sid }),
  /** The engines of a conversation, the first one first (team.rs); one alone = no panes any more. */
  chatMates: (members: { sid: string; engine: string; role: string }[]) => call<void>("chat_mates", { members }),
  /** The panes saved with a conversation: [id, engine, role]. */
  chatHistoryMates: (id: string) => call<[string, string, string][]>("chat_history_mates", { id }),
  /** A conversation leaves the sidebar's open ones: its engine's process ends (the history keeps it). */
  chatClose: (sid: string) => call<void>("chat_close", { sid }),
  /** The open conversation a permission comes from, by its engine session. */
  chatSessionOf: (session: string) => call<string | null>("chat_session_of", { session }),
  chatSecond: (sid: string, engine: string, first: string, question: string, answer: string) =>
    callOrThrow<string>("chat_second", { sid, engine, first, question, answer }),
  chatReset: (sid: string) => call<void>("chat_reset", { sid }),
  /** "Continua": the next message for a session (session_reply.rs). "sent" or "prefilled". */
  sessionReply: (mode: string, text: string, pid: number | null, session: string | null, scheme: string | null) =>
    callOrThrow<string>("session_reply", { mode, text, pid, session, scheme }),
  /** "Chiedi a questa sessione": a read-only copy answers (claude_cli.rs → ask_session). */
  sessionAsk: (session: string, fork: string | null, cwd: string, question: string) =>
    callOrThrow<{ text: string; fork: string | null }>("session_ask", { session, fork, cwd, question }),
  /** The chat history (chat_log.rs): list, reopen in place of the current conversation, delete. */
  chatHistoryList: () => call<ChatSummary[]>("chat_history_list"),
  chatHistoryOpen: (sid: string, id: string) => callOrThrow<{ engine: string; folder: string; lines: { role: "user" | "assistant"; content: string; files?: string[] }[]; context: [number, number] | null; alts?: ChatAlt[]; updated?: number }>("chat_history_open", { sid, id }),
  /** The conversations whose answer was cut when EasyIsland stopped, newest first; given once. */
  chatInterrupted: () => call<{ id: string; title: string }[]>("chat_interrupted"),
  /** Three lines on where a conversation was, by its engine (lib.rs chat_recap). */
  chatRecap: (engine: string, lines: { role: string; content: string }[]) => callOrThrow<string>("chat_recap", { engine, lines }),
  /** The versions of the questions changed with «Modifica», saved with the conversation. */
  chatAlts: (sid: string, alts: ChatAlt[]) => call<void>("chat_alts", { sid, alts }),
  /** ‹ › on such a question: the conversation becomes that version, the engine goes on from it. */
  chatSwitch: (sid: string, lines: { role: "user" | "assistant"; content: string }[], alts: ChatAlt[]) => call<void>("chat_switch", { sid, lines, alts }),
  chatHistoryDelete: (id: string) => call<void>("chat_history_delete", { id }),
  /** Claude Code's slash commands (its own, the user's, skills, plugins) for the «/» menu. */
  chatClaudeCommands: () => call<string[]>("chat_claude_commands"),
  /** Claude Code sessions started outside EasyIsland (terminal, Claude Desktop), for the history. */
  chatClaudeSessions: () => call<{ id: string; title: string; folder: string; updated: number }[]>("chat_claude_sessions"),
  /** One of them into the history: the conversation's id, to reopen. */
  chatClaudeSessionImport: (id: string) => callOrThrow<string>("chat_claude_session_import", { id }),
  /** «Terminale» in the chat: the user's PowerShell in the project folder. */
  terminalOpen: (folder: string | null, shell: string, cols: number, rows: number) => callOrThrow<number>("terminal_open", { folder, shell, cols, rows }),
  /** «Salva» under a block of code: Windows' Save dialog named `name`; the path, or null when cancelled. */
  saveCodeAs: (name: string, text: string) => callOrThrow<string | null>("save_code_as", { name, text }),
  /** The shells the terminal offers (terminal.rs shells): [id, name]. */
  terminalShells: () => call<[string, string][]>("terminal_shells"),
  terminalWrite: (id: number, data: string) => callOrThrow<void>("terminal_write", { id, data }),
  terminalResize: (id: number, cols: number, rows: number) => call<void>("terminal_resize", { id, cols, rows }),
  terminalClose: (id: number) => call<void>("terminal_close", { id }),
  /** The pull request of the project's branch and its checks, read with gh. */
  chatPullRequest: (folder: string) => call<{ number: number; title: string; url: string; state: string; passed: number; pending: number; failed: string[] } | null>("chat_pull_request", { folder }),
  /** «Manda alla chat» in the preview's «Modifiche»: the comments go to the chat on screen. */
  previewToChat: (text: string) => call<void>("preview_to_chat", { text }),
  /** Written while Claude Code answers: into the turn in progress (false: queue it). */
  /** What the user typed, told before it is sent: only a password written there may sign in (chat_login.rs). */
  chatWords: (sid: string, text: string) => call<void>("chat_words", { sid, text }),
  chatSteer: (sid: string, text: string) => call<boolean>("chat_steer", { sid, text }),
  chatSteerWaiting: async (sid: string) => (await call<number>("chat_steer_waiting", { sid })) ?? 0,
  /** What fills a conversation's context (Claude Code's parts, or an estimate); null when unknown. */
  chatContextUsage: (sid: string, engine: string) => call<ContextUsage | null>("chat_context_usage", { sid, engine }),
  /** «⟲ File»: what going back to the question after `at` lines would restore ([path, deleted]). */
  chatFilesSince: (sid: string, at: number) => call<[string, boolean][]>("chat_files_since", { sid, at }),
  chatFilesRestore: (sid: string, at: number) => callOrThrow<number>("chat_files_restore", { sid, at }),
  /** «Copia separata»: a git worktree of the project, its folder. */
  chatWorktree: (folder: string) => callOrThrow<string>("chat_worktree", { folder }),
  chatHistoryClear: () => call<void>("chat_history_clear"),
  /** Quick actions. */
  actionOpenApp: (target: string, args: string) => callOrThrow<void>("action_open_app", { target, args }),
  /** `data`: what the script reads from the JSON file named by EASYISLAND_SCHEDA (an integration's record). */
  actionRunScript: (runId: string, shell: string, script: string, data?: unknown) =>
    callOrThrow<{ code: number | null; output: string; timedOut: boolean }>(
      "action_run_script", { runId, shell, script, data: data ?? null },
    ),
  actionKill: (runId: string) => call<void>("action_kill", { runId }),
  clipboardText: () => call<string | null>("clipboard_text"),
  /** Appunti: copy an entry back (transformed: "", upper, lower, oneline, trim, json, urldecode) and paste it. */
  clipboardUse: (id: number, transform: string, paste: boolean) =>
    callOrThrow<void>("clipboard_use", { id, transform, paste }),
  clipboardPin: (id: number, pinned: boolean) => call<void>("clipboard_pin", { id, pinned }),
  /** A picture of the history saved in the inbox, to ask Claude about it. */
  clipboardAsk: (id: number) => callOrThrow<DroppedFile>("clipboard_ask", { id }),
  /** The picture on the clipboard (when there is no text) saved in the inbox. */
  clipboardPicture: () => call<DroppedFile | null>("clipboard_picture"),
  clipboardRemove: (id: number) => call<void>("clipboard_remove", { id }),
  clipboardClear: () => call<void>("clipboard_clear"),
  /** The app in front, and the text selected in it (⚡ suggestions). */
  /** "Sostituisci": the selected text rewritten as `prompt` asks, outside the chat (lib.rs rewrite_text). */
  /** `formatted`: it can be pasted with the selection's formatting; `lost`: the
   * selection had some and the rewrite could not keep it (richtext.rs). */
  rewriteText: (prompt: string, text: string) =>
    callOrThrow<{ text: string; formatted: boolean; lost: boolean }>("rewrite_text", { prompt, text }),
  /** `text` in place of the selection, if it is still `original`; else why not
   * ("changed" | "no-window" | "no-focus" | "held" | "clipboard"). `formatted`:
   * with the rewrite's formatting (when `text` is still the rewrite). */
  replaceSelection: async (original: string, text: string, formatted: boolean): Promise<string | null> => {
    if (!IS_TAURI) return null;
    try {
      await invoke<void>("replace_selection", { original, text, formatted });
      return null;
    } catch (err) {
      return String(err);
    }
  },
  /** "Copia" in the rewrite card: with the formatting, or plain text. */
  copyRewrite: async (text: string, formatted: boolean) => {
    if (!IS_TAURI) { await navigator.clipboard?.writeText(text).catch(() => undefined); return; }
    await invoke<void>("copy_rewrite", { text, formatted });
  },
  /** The native menu at the mouse; a click comes back as the "tray" event "sel:<id>". */
  selectionMenu: (entries: { id: string; label: string; enabled?: boolean }[]) =>
    call<void>("selection_menu", { entries }),
  foregroundApp: () => call<{ exe: string; title: string } | null>("foreground_app"),
  /** Is process `pid` still running `exe`? (A session's agent, hooks.ts → watchSessions.) True when unknown. */
  processAlive: async (pid: number, exe: string) => (await call<boolean>("process_alive", { pid, exe })) ?? true,
  /** The selected text, or why there is none ("no-window" | "no-focus" | "held" | "empty" | "not-text"). */
  captureSelection: async (): Promise<{ text: string } | { error: string }> => {
    if (!IS_TAURI) return { error: "empty" };
    try {
      return { text: await invoke<string>("capture_selection") };
    } catch (err) {
      return { error: String(err) };
    }
  },
  /** Teams (teams.rs): a meeting command ("mute", "video", "hand", "share", "leave", "open"). Throws with the reason. */
  teamsAction: (kind: string) => callOrThrow<void>("teams_action", { kind }),
  /** "Registra" (record.rs). Throws with why it could not start. */
  recordStart: (request: { kind: "audio" | "screen"; mic: boolean; system: boolean; fps: number; window?: number; label?: string }) =>
    callOrThrow<void>("record_start", { request }),
  /** File e schermo: the windows one can record or photograph (window_drop.rs). */
  recordWindows: async () => (await call<PickedWindow[]>("record_windows")) ?? [],
  /** The character let go on a window in File e schermo: which one (no picture). */
  windowPickDrop: () => call<PickedWindow | null>("window_pick_drop"),
  /** "Foto nel Vassoio": the window as a PNG in the inbox. */
  windowShot: (id: number) => callOrThrow<DroppedFile>("window_shot", { id }),
  recordStop: () => call<void>("record_stop"),
  /** Accesso remoto (remote.rs): throws with why it could not connect. */
  remoteConnect: (request: { kind: "winrm" | "ssh"; host: string; port: number | null; user: string; password: string; https: boolean; trust: boolean }) =>
    callOrThrow<void>("remote_connect", { request }),
  remoteDisconnect: () => callOrThrow<void>("remote_disconnect"),
  remoteLink: (on: boolean) => callOrThrow<void>("remote_link", { on }),
  /** Microsoft account (msgraph.rs). */
  msStatus: () => call<{ configured: boolean; signedIn: boolean; account: string | null; error: string | null; redirect: string; scopes: string }>("ms_status"),
  msLogin: () => callOrThrow<string>("ms_login"),
  msLogout: () => callOrThrow<void>("ms_logout"),
  msTeamsSnapshot: () => call<import("./state").MsTeams>("ms_teams_snapshot"),
  teamsJoin: (url: string) => callOrThrow<void>("teams_join", { url }),
  /** Teams: join the meeting link in the clipboard. Throws when there is none. */
  teamsJoinClipboard: () => callOrThrow<void>("teams_join_clipboard"),
  /** A "Tasti" action: the sequence to the app in front (keys.rs). Throws with the reason. */
  actionSendKeys: (keys: string) => callOrThrow<void>("action_send_keys", { keys }),
  /** All the text of the window in front (Ctrl+A, Ctrl+C), or why not (as captureSelection). */
  captureWindowText: async (): Promise<{ text: string } | { error: string }> => {
    if (!IS_TAURI) return { error: "empty" };
    try {
      return { text: await invoke<string>("capture_window_text") };
    } catch (err) {
      return { error: String(err) };
    }
  },
  /** Impostazioni → Flussi: the last runs and "Prova ora". */
  automationsLog: () => call<{ at: number; name: string; cause: string; ok: boolean; detail: string }[]>("automations_log"),
  flowsRuns: () => call<FlowRunInfo[]>("flows_runs"),
  flowRun: (id: string) => call<FlowRun>("flow_run", { id }),
  flowRerun: (id: string, node: string) => callOrThrow<void>("flow_rerun", { id, node }),
  flowTryFrom: (id: string, node: string) => callOrThrow<void>("flow_try_from", { id, node }),
  /** The flows window (src/flows/): opened on `id`, made the first time. */
  openFlowsWindow: (id = "") => call<void>("open_flows_window", { id }),
  /** Saves one flow; what it still needs to run comes back ("" = complete). */
  flowSave: (flow: import("./state").Automation) => callOrThrow<string>("flow_save", { flow }),
  flowDelete: (id: string) => callOrThrow<void>("flow_delete", { id }),
  flowAskChat: (text: string) => call<void>("flow_ask_chat", { text }),
  flowPending: () => call<string>("flow_pending"),
  automationRunNow: (id: string) => callOrThrow<void>("automation_run_now", { id }),
  /** The tray ("Vassoio"): the copies of dropped files, kept until EasyIsland restarts. */
  inboxList: () => call<{ name: string; path: string; size: number; at: number; kept?: boolean; from?: string; note?: string }[]>("inbox_list"),
  inboxDelete: (name: string) => callOrThrow<void>("inbox_delete", { name }),
  /** "Svuota": every file that is not pinned. */
  inboxClear: () => call<number>("inbox_clear"),
  /** The programs of the Start menu (shortcuts), for the search bar. Empty in the browser preview. */
  startApps: async () => (await call<{ name: string; path: string }[]>("start_apps")) ?? [],
  /** The search field: files whose name has the words, the recent ones first (pcfind.rs). */
  pcFiles: async (q: string) => (await call<PcFile[]>("pc_files", { q })) ?? [],
  pcFileOpen: (path: string, reveal: boolean) => callOrThrow<void>("pc_file_open", { path, reveal }),
  /** The open windows of the other programs, front to back. */
  pcWindows: async () => (await call<PcWindow[]>("pc_windows")) ?? [],
  pcWindowFocus: (id: number) => call<boolean>("pc_window_focus", { id }),
  /** One of Windows' own pages (pcfind.rs PAGES), by its id. */
  pcPage: (id: string) => call<boolean>("pc_page", { id }),
  /** «App» of the bar (taskwin.rs, applist.rs, barapps.rs): every open window, `{ hwnd, app, title, … }`. */
  appsWindows: async () => (await call<{ hwnd: number; app: string; title: string; minimized: boolean; active: boolean }[]>("apps_windows")) ?? [],
  /** `click`, `activate`, `minimize`, `close` (a window, or the app's), `close-all`, `launch`, `launch-new`, `open-files`. */
  appsDo: (what: string, hwnd: number | null, app: string | null, files?: string[]) => call<boolean>("apps_do", { what, hwnd, app, files }),
  /** Live previews of these windows at these places of the island's window ([] takes them away). */
  appsThumbs: (rects: { hwnd: number; x: number; y: number; w: number; h: number }[]) => call<void>("apps_thumbs", { rects }),
  appsRecentFiles: async (id: string) => (await call<string[]>("apps_recent_files", { id })) ?? [],
  appsCatalog: async () => (await call<{ id: string; name: string }[]>("apps_catalog")) ?? [],
  appsPin: (id: string, name: string | null, before: string | null) => call<void>("apps_pin", { id, name, before }),
  appsUnpin: (id: string) => call<void>("apps_unpin", { id }),
  appsMove: (id: string, before: string | null) => call<void>("apps_move", { id, before }),
  /** The Windows taskbar back now (taskbar_hide.rs); true when it is visible. */
  windowsTaskbarRestore: () => call<boolean>("windows_taskbar_restore"),
  /** Pins a file of the tray: it stays across restarts and "Svuota". */
  inboxKeep: (name: string, keep: boolean) => callOrThrow<void>("inbox_keep", { name, keep }),
  inboxOpen: (name: string, reveal: boolean) => callOrThrow<void>("inbox_open", { name, reveal }),
  /** Notion pages and databases matching `query`, most recently edited first (notion.rs). */
  notionSearch: (query: string, limit = 8, kind: "page" | "database" | null = null) =>
    callOrThrow<NotionPage[]>("notion_search", { query, limit, kind }),
  /** "Fatto" on a task of the card (the database chosen in the settings). */
  notionTaskDone: (id: string) => callOrThrow<void>("notion_task_done", { id }),
  /** "Nuova nota": into the page or database chosen in the settings; its title back. */
  notionAddNote: (text: string, stamp: string) => callOrThrow<string>("notion_add_note", { text, stamp }),
  // Remote Desktop Manager (rdm.rs): never a password, only names, folders, hosts and ids.
  rdmSearch: async (query: string, limit = 8) => (await call<RdmEntry[]>("rdm_search", { query, limit })) ?? [],
  rdmByHost: async (host: string) => (await call<RdmEntry[]>("rdm_by_host", { host })) ?? [],
  /** Devolutions Cloud (dvc.rs): on, entries, vaults, last sync, error. */
  dvcStatus: () => call<DvcStatus>("dvc_status"),
  dvcTest: () => callOrThrow<DvcVault[]>("dvc_test"),
  /** A folder of a vault, from the list saved at the last sync. */
  dvcBrowse: (vault: string, path: string) => call<DvcBrowse>("dvc_browse", { vault, path }),
  /** The search field: credentials and password lists of Devolutions Cloud (no secret). */
  dvcSearch: (query: string, limit = 5) => call<DvcItem[]>("dvc_search", { query, limit }),
  dvcDetails: (vault: string, id: string) => callOrThrow<DvcDetails>("dvc_details", { vault, id }),
  /** The password goes to the clipboard in Rust (private, emptied later): only the seconds come back. */
  dvcCopyPassword: (vault: string, id: string, row: number | null, field: string | null = null) => callOrThrow<number>("dvc_copy_password", { vault, id, row, field }),
  /** An OTP entry's code right now and its seconds left (only for the card). */
  dvcOtp: (vault: string, id: string) => callOrThrow<{ code: string; left: number }>("dvc_otp", { vault, id }),
  /** The OTP code on the clipboard in Rust, private, emptied when it expires: the seconds. */
  dvcCopyOtp: (vault: string, id: string) => callOrThrow<number>("dvc_copy_otp", { vault, id }),
  /** The eye on a password in the RDM card: the password, shown there only (dvc.rs reveal). */
  dvcReveal: (vault: string, id: string, row: number | null, field: string | null = null) => callOrThrow<string>("dvc_reveal", { vault, id, row, field }),
  dvcNewCredential: (a: { vault: string; folder: string; name: string; user: string; domain: string; password: string; description: string; confirm: boolean }) =>
    callOrThrow<DvcOutcome>("dvc_new_credential", a),
  dvcNewPasswordList: (a: { vault: string; folder: string; name: string; source: string; recurse: boolean; confirm: boolean }) =>
    callOrThrow<DvcOutcome>("dvc_new_password_list", a),
  /** OTP, access code, note, e-mail, Wi-Fi, IT asset, RDP, SSH, web (dvc.rs KINDS): preview, or written and checked. */
  dvcNewEntry: (a: { vault: string; folder: string; kind: string; name: string; fields: Record<string, string>; secret: string; description: string; confirm: boolean }) =>
    callOrThrow<DvcOutcome>("dvc_new_entry", a),
  /** The OTP QR code on the screens (EasyIsland left out) or in the copied picture. */
  dvcScanQr: () => callOrThrow<DvcQrScan>("dvc_scan_qr"),
  /** «Modifica»: an entry's values as they are now, never a secret. */
  dvcEditValues: (vault: string, id: string) =>
    callOrThrow<{ kind: string; name: string; description: string; fields: Record<string, string> }>("dvc_edit_values", { vault, id }),
  /** A change: preview, or written, read back and checked; `secret` empty = unchanged. */
  dvcEditEntry: (a: { vault: string; id: string; kind: string; name: string; fields: Record<string, string>; secret: string; description: string; confirm: boolean }) =>
    callOrThrow<DvcOutcome>("dvc_edit_entry", a),
  /** «Elimina»: the preview (its `id` is the entry's name now), or deleted and looked for again. */
  dvcDeleteEntry: (a: { vault: string; id: string; name: string; confirm: boolean }) => callOrThrow<DvcOutcome>("dvc_delete_entry", a),
  rdmOpen: (entry: RdmEntry) => callOrThrow<void>("rdm_open", { entry }),
  /** An entry used without opening it (a cloud credential copied): first in rdmRecent. */
  rdmRecentAdd: (entry: RdmEntry) => call<void>("rdm_recent_add", { entry }),
  /** The Devolutions Cloud card opened: sign in now, so details and passwords come at once (dvc_live.rs). */
  dvcWarm: () => call<void>("dvc_warm"),
  rdmEdit: (id: string) => callOrThrow<void>("rdm_edit", { id }),
  rdmFilter: (text: string) => callOrThrow<void>("rdm_filter", { text }),
  rdmQuick: (kind: "RDP" | "SSH" | "VNC", host: string) => callOrThrow<void>("rdm_quick", { kind, host }),
  rdmStatus: () => call<RdmStatus>("rdm_status"),
  /** Notion's structure kept for the chat (notion_map.rs): how many, and when (s since 1970, 0 = never). */
  notionMapStatus: () => call<NotionMapStatus>("notion_map_status"),
  notionMapSync: () => callOrThrow<NotionMapStatus>("notion_map_sync"),
  /** The chat's memory (memory.rs): counts, a note («/ricorda»), opening MEMORIA.md or its folder. */
  memoryInfo: () => call<MemoryInfo>("memory_info"),
  /** Compiti (tasks.rs). */
  tasksList: () => call<AgentTaskItem[]>("tasks_list"),
  taskNew: (title: string, goal: string, when: string, engine: string, model = "", helpers: string[] = []) =>
    callOrThrow<AgentTaskItem>("task_new", { title, goal, when, engine, model, helpers }),
  /** Battito (tasks.rs): every `minutes`, 0 = off; its list in BATTITO.md. */
  heartbeatSet: (minutes: number) => callOrThrow<void>("heartbeat_set", { minutes }),
  heartbeatOpen: () => callOrThrow<void>("heartbeat_open"),
  /** The evening digest of the memory (tasks.rs). */
  digestSet: (on: boolean) => callOrThrow<void>("digest_set", { on }),
  /** The weekly recap of the memory, Friday 17:00 (tasks.rs `set_week`). */
  weekSet: (on: boolean) => callOrThrow<void>("week_set", { on }),
  taskSetEngines: (id: string, engine: string, model: string, helpers: string[]) => callOrThrow<void>("task_set_engines", { id, engine, model, helpers }),
  /** What a task may do without asking (permits.rs). */
  taskSetMay: (id: string, may: string[]) => callOrThrow<void>("task_set_may", { id, may }),
  /** «Consenti sempre» for a reversible tool, or taken away. */
  toolsAllow: (tool: string, on: boolean) => callOrThrow<void>("tools_allow", { tool, on }),
  /** «Cosa ho fatto», the newest first. */
  didList: () => call<DoneItem[]>("did_list"),
  didUndo: (id: string) => callOrThrow<void>("did_undo", { id }),
  /** The chat's engines: [id, name, ready now]. */
  enginesReady: () => call<[string, string, boolean][]>("engines_ready"),
  /** Integrazioni personali (custom.rs). */
  customsList: () => call<Custom[]>("customs_list"),
  islandLayout: () => call<IslandLayout>("island_layout"),
  islandLayoutUndo: () => callOrThrow<string>("island_layout_undo"),
  /** Impostazioni: the user's own change (the same pieces as the chat's island_layout_set), no card. */
  islandLayoutApply: (args: Record<string, unknown>) => callOrThrow<void>("island_layout_apply", { args }),
  islandLayoutRemove: (kind: "button" | "tab" | "menu" | "header" | "overview" | "footer" | "style", id: string) => callOrThrow<void>("island_layout_remove", { kind, id }),
  islandLayoutVersions: () => call<number>("island_layout_versions"),
  /** A folder block of a tab: folders first, hidden files left out. */
  /** The files opened lately (Windows' Recent), newest first. */
  islandRecent: async () => (await call<{ name: string; path: string; dir: string }[]>("island_recent")) ?? [],
  islandFolder: (path: string) => callOrThrow<{ name: string; path: string; dir: boolean }[]>("island_folder", { path }),
  /** Icons of installed apps, sent back in `apps-icons` as they are read (applist.rs). */
  appsIcons: (ids: string[]) => call<void>("apps_icons", { ids }),
  customSave: (definition: Custom) => callOrThrow<Custom>("custom_save", { definition }),
  customDelete: (id: string) => callOrThrow<void>("custom_delete", { id }),
  customRecords: (id: string) => call<CustomRecord[]>("custom_records", { id }),
  customRecordSave: (id: string, record: string, values: Record<string, unknown>) => callOrThrow<CustomRecord>("custom_record_save", { id, record, values }),
  customRecordDelete: (id: string, record: string) => callOrThrow<void>("custom_record_delete", { id, record }),
  /** «Schede condivise con il gruppo» (easymemory_schede.rs). */
  customSetShared: (id: string, on: boolean) => callOrThrow<Custom>("custom_set_shared", { id, on }),
  /** The records of every integration about something (custom.rs `about`). */
  customAbout: (query: string) => call<[{ integration: string; name: string; icon: string; record: string; title: string; updated: string; author: string; line: string }[], number]>("custom_about", { query }),
  /** An integration in its own window, from another window. */
  customOpenWindow: (id: string) => call<void>("custom_open_window", { id }),
  customSharedStatus: (id: string) => call<{ shared: boolean; linked: boolean; at: string; error: string; pending: number; clashes: number; records: number }>("custom_shared_status", { id }),
  /** What the group already has of this integration (before switching sharing on). */
  customSharedCheck: (id: string) => callOrThrow<{ count: number; people: string[] }>("custom_shared_check", { id }),
  customSharedRemoved: (id: string) => callOrThrow<{ id: string; values: Record<string, unknown>; by: string; at: string }[]>("custom_shared_removed", { id }),
  customSharedVersions: (id: string, record: string) => callOrThrow<{ versione: number; values: Record<string, unknown>; by: string; at: string; removed: boolean }[]>("custom_shared_versions", { id, record }),
  /** A deleted record or an older version put back, for everyone. */
  customSharedRestore: (id: string, record: string, values: Record<string, unknown>) => callOrThrow<void>("custom_shared_restore", { id, record, values }),
  /** A record «da sistemare»: the value picked per field. */
  customResolveClash: (id: string, record: string, picked: Record<string, unknown>) => callOrThrow<void>("custom_resolve_clash", { id, record, picked }),
  customDocument: (name: string, ext: string, text: string, file = "", folder = "") => callOrThrow<{ name: string; path: string }>("custom_document", { name, ext, text, file, folder }),
  /** The page printed in PDF (A4, or the page's @page): into the Vassoio, and into `folder` when given. */
  customPdf: (name: string, html: string, file: string, folder: string) => callOrThrow<{ name: string; path: string }>("custom_pdf", { name, html, file, folder }),
  /** {{file:nome}}: a file of the integration's folder as a data: URI. */
  customAsset: (id: string, name: string) => callOrThrow<string>("custom_asset", { id, name }),
  customCounters: (id: string) => call<Record<string, unknown>>("custom_counters", { id }).then((r) => r ?? {}),
  customPreviewFile: (id: string, html: string) => callOrThrow<string>("custom_preview_file", { id, html }),
  customPreviewDone: (req: string, html: string, text: string) => call<void>("custom_preview_done", { req, html, text }),
  customPageRelayDone: (req: string, ok: boolean, value: unknown, error: string) =>
    call<void>("custom_page_relay_done", { req, ok, value: value === undefined ? null : value, error }),
  customCopy: (text: string) => callOrThrow<void>("custom_copy", { text }),
  /** An integration's call to a service (keys put in by Rust) and a source read now. */
  customPageAsk: (id: string, question: string, context: unknown) => callOrThrow<string>("custom_page_ask", { id, question, context: context ?? null }),
  customPageTool: (id: string, name: string, args: unknown) => callOrThrow<string>("custom_page_tool", { id, name, args: args ?? {} }),
  customPageQuery: (id: string, opts: unknown) => callOrThrow<{ total: number; items: unknown[] }>("custom_page_query", { id, opts: opts ?? {} }),
  customPageIntegrations: () => call<unknown[]>("custom_page_integrations"),
  /** Claude's artifacts made into integrations (artifacts.rs). */
  artifactScan: () => call<ArtifactFound[]>("artifact_scan"),
  artifactRead: (path: string) => callOrThrow<{ source: string; kind: "html" | "jsx"; title: string; analysis: ArtifactAnalysis }>("artifact_read", { path }),
  artifactAnalyse: (source: string, kind: string, name: string) => callOrThrow<ArtifactAnalysis>("artifact_analyse", { source, kind, name }),
  artifactPreview: (source: string, kind: string, title: string) => callOrThrow<string>("artifact_preview", { source, kind, title }),
  artifactImport: (source: string, kind: string, name: string, icon: string, from: string) => callOrThrow<Custom>("artifact_import", { source, kind, name, icon, from }),
  artifactKeep: (id: string, key: string, value: string | null) => callOrThrow<void>("artifact_keep", { id, key, value }),
  artifactPick: () => callOrThrow<string | null>("artifact_pick"),
  customPagePick: (accept: string[]) => callOrThrow<{ name: string; path: string; size: number; type: string; base64: string } | null>("custom_page_pick", { accept }),
  customPageSave: (name: string, text: string | null, bytes: number[] | null) => callOrThrow<string | null>("custom_page_save", { name, text, bytes }),
  customVersionsOf: (id: string) => call<{ stamp: string; size: number; page: number; name: string }[]>("custom_versions", { id }),
  customRestore: (id: string, stamp: string) => callOrThrow<void>("custom_restore", { id, stamp }),
  customHttp: (id: string, method: string, url: string, headers: Record<string, string>, body: string) =>
    callOrThrow<{ status: number; ok: boolean; data: unknown; file?: string }>("custom_http", { id, method, url, headers, body }),
  /** A file answered by a service kept in `folder` and/or the Vassoio: the path of the copy. */
  customKeep: (path: string, filename: string, folder: string, tray: boolean) => callOrThrow<string>("custom_keep", { path, filename, folder, tray }),
  /** The viewer of a file in a card (file-viewer.ts): bytes of pictures, audio, video, PDF; text of text and Word. */
  fileBytes: (path: string) => callOrThrow<ArrayBuffer>("file_bytes", { path }),
  fileText: (path: string) => callOrThrow<string>("file_text", { path }),
  customFetch: (id: string, source: string) => callOrThrow<{ status: number; ok: boolean; data: unknown }>("custom_fetch", { id, source }),
  /** «Compila con l'IA»: the fields read from a pasted text. */
  customFill: (id: string, text: string) => callOrThrow<Record<string, unknown>>("custom_fill", { id, text }),
  customToNotion: (database: string, properties: Record<string, unknown>) => callOrThrow<string>("custom_to_notion", { database, properties }),
  /** Abilità (skills.rs). */
  skillsList: () => call<Skill[]>("skills_list"),
  skillSave: (s: { name: string; description: string; engine: string; tools: string[]; body: string }, old: string) =>
    callOrThrow<Skill>("skill_save", { ...s, old }),
  skillDelete: (id: string) => callOrThrow<void>("skill_delete", { id }),
  skillsOpen: () => call<void>("skills_open"),
  skillPrompt: (id: string, arg: string) => callOrThrow<string>("skill_prompt", { id, arg }),
  /** Abilità → «Importa…» (skillimport.rs): null when the dialog is cancelled. */
  skillsImportScan: (from: "files" | "folder" | "claude") => callOrThrow<SkillScan | null>("skills_import_scan", { from }),
  skillsImport: (picks: SkillPick[]) => callOrThrow<{ saved: string[]; errors: [string, string][] }>("skills_import", { picks }),
  skillAdapt: (name: string, description: string, body: string, engine: string) =>
    callOrThrow<SkillPick>("skill_adapt", { name, description, body, engine }),
  taskControl: (id: string, action: "start" | "pause" | "resume" | "stop" | "delete") => callOrThrow<void>("task_control", { id, action }),
  taskAnswer: (id: string, text: string) => callOrThrow<void>("task_answer", { id, text }),
  taskLog: (id: string) => call<string>("task_log", { id }),
  memoryNote: (text: string) => callOrThrow<string>("memory_note", { text }),
  memoryOpen: (folder: boolean) => callOrThrow<void>("memory_open", { folder }),
  /** The memory window (brain.rs): the graph, its jobs, a node's file, opening it. */
  popoutFocus: (window: string) => call<void>("popout_focus", { window }),
  popoutTake: () => call<string | null>("popout_take"),
  /** The window just made for `key`: where it was last time (or at `at`), shown in front; true when it went back there (popplace.rs). */
  popoutPlace: (window: string, key: string, at: [number, number] | null, activate = true) => call<boolean>("popout_place", { window, key, at, activate }),
  /** The next window.open is a window of its own kind: "ricerca" (search_window.rs), "avvisi" (notices_window.rs). */
  popoutKind: (kind: "ricerca" | "avvisi") => call<void>("popout_kind", { kind }),
  /** The search on its own: shown `height` (logical px) tall where the mouse is, with the keyboard; false when its window is not there. */
  searchWindowShow: (height: number) => call<boolean>("search_window_show", { height }),
  searchWindowFit: (height: number) => call<void>("search_window_fit", { height }),
  searchWindowHide: () => call<void>("search_window_hide"),
  popoutTitle: (window: string, title: string) => call<void>("popout_title", { window, title }),
  popoutChat: (window: string | null) => call<void>("popout_chat", { window }),
  popoutClose: (window: string) => call<void>("popout_close", { window }),
  popoutWiden: (window: string, width: number) => call<void>("popout_widen", { window, width }),
  popoutMaximize: (window: string) => call<void>("popout_maximize", { window }),
  memoryGraph: (source: string) => call<import("../memory/data").MemGraph>("memory_graph", { source }),
  /** «Collega con l'IA» (memory_ai.rs): what the engine added. */
  memoryLink: (source = "") => callOrThrow<string>("memory_link", { source }),
  memoryJob: (kind: "inbox" | "check") => callOrThrow<void>("memory_job", { kind }),
  memoryCheckFine: (lines: string[]) => callOrThrow<string>("memory_check_fine", { lines }),
  memoryNodeOpen: (id: string) => callOrThrow<void>("memory_node_open", { id }),
  /** Which of two versions to keep: "questa" (this PC's), "quella" (the other PC's), "unisci". */
  memoryConflictResolve: (file: string, keep: "questa" | "quella" | "unisci") => callOrThrow<void>("memory_conflict_resolve", { file, keep }),
  /** The group's entry behind a node «g:…»: [id, author left]. */
  memoryGroupEntry: (id: string) => call<[string, boolean] | null>("memory_group_entry", { id }),
  memoryWindowOpen: () => call<void>("memory_window_open"),
  memoryInboxAdd: (name: string, data: number[]) => callOrThrow<string>("memory_inbox_add", { name, data }),
  /** «Ricorda questo» (brain.rs `remember`): into da-leggere; `learning`: a task reads it now. */
  memoryRemember: (capture: { text: string; about: string; app: string; title: string; url: string; from: string }) =>
    callOrThrow<{ file: string; learning: boolean }>("memory_remember", { capture }),
  memoryNoteAdd: (text: string) => callOrThrow<string>("memory_note_add", { text }),
  /** «Anteprima» (preview.rs, src/preview/): files and web pages in their window. */
  previewOpen: (target: string, newTab = false) => callOrThrow<number>("preview_open", { target, newTab }),
  previewShow: () => call<void>("preview_show"),
  previewHide: () => call<void>("preview_hide"),
  previewDock: (docked: boolean) => call<void>("preview_dock", { docked }),
  previewPane: (x: number, y: number, w: number, h: number) => {
    Object.assign(paneLast, { x, y, w, h });
    return paneSend();
  },
  /** Something of the page over the docked Anteprima: hidden while `on` (counted), then back. */
  previewCover: (on: boolean) => {
    paneCovers = Math.max(0, paneCovers + (on ? 1 : -1));
    return paneSend().catch(() => undefined);
  },
  previewState: () => call<import("../preview/types").PreviewState>("preview_state"),
  /** What the Anteprima's active tab shows, for the chat's tips (preview.rs page_kind). */
  previewPageKind: () => call<import("../views/chat-tips").PageKind>("preview_page_kind"),
  previewSelect: (id: number) => call<void>("preview_select", { id }),
  /** The conversation on screen: the Anteprima shows its tabs (as Claude Desktop). */
  previewScope: (sid: string) => call<void>("preview_scope", { sid }),
  /** The user's Chrome through Microsoft's Playwright Extension (chrome.rs). */
  chromeStatus: () => call<{ installed: boolean; connected: boolean; token: boolean }>("chrome_status"),
  chromeStore: () => callOrThrow<void>("chrome_store"),
  chromeConnect: () => callOrThrow<number>("chrome_connect"),
  chromeManage: () => callOrThrow<void>("chrome_manage"),
  previewClose: (id: number) => call<void>("preview_close", { id }),
  previewLayout: (x: number, y: number, w: number, h: number, covered: boolean) => call<void>("preview_layout", { x, y, w, h, covered }),
  previewNav: (id: number, action: string) => callOrThrow<void>("preview_nav", { id, action }),
  previewView: (preset: string, scheme: string, width?: number, height?: number, zoom?: string) => call<void>("preview_view", { preset, scheme, width, height, zoom }),
  previewFile: (path: string) => call<import("../preview/types").FileView>("preview_file", { path }),
  previewConsole: (id: number) => call<import("../preview/types").ConsoleLine[]>("preview_console", { id }),
  previewConsoleClear: (id: number) => call<void>("preview_console_clear", { id }),
  previewDevtools: (id: number) => callOrThrow<void>("preview_devtools", { id }),
  previewServers: () => call<import("../preview/types").DevServer[]>("preview_servers"),
  /** «Salvare la password?» (logins.rs): save, update, apart, never, no. */
  previewOfferAnswer: (id: number, choice: string) => callOrThrow<void>("preview_offer_answer", { id, choice }),
  loginsList: () => callOrThrow<{ logins: SavedLogin[]; never: string[] }>("logins_list"),
  /** Added (`id` empty) or changed; `password` empty = unchanged. */
  loginsSave: (l: { id: string; site: string; user: string; name: string; password: string }) => callOrThrow<void>("logins_save", l),
  loginsDelete: (id: string) => callOrThrow<void>("logins_delete", { id }),
  loginsForgive: (site: string) => callOrThrow<void>("logins_forgive", { site }),
  loginsCopy: (id: string) => callOrThrow<void>("logins_copy", { id }),
  previewExternal: (pathOrUrl: string, reveal: boolean) => callOrThrow<void>("preview_external", { pathOrUrl, reveal }),
  /** Ctrl+V in the chat: files copied in Explorer or a picture, into the inbox (null: plain text). */
  /** Ctrl+V in the chat: every file and folder copied in Explorer, or a picture. */
  chatPaste: () => callOrThrow<ChatAttachment[]>("chat_paste"),
  /** The Start menu's «EasyIsland» folder (startmenu.rs): the integrations with their icons (base64 PNG). */
  startMenuSync: (items: { id: string; name: string; png: string }[]) => call<number>("start_menu_sync", { items }),
  /** A picture marked in the chat (chat-mark.ts): a new PNG in the Vassoio. */
  chatImageSave: async (name: string, png: Uint8Array): Promise<ChatAttachment> => {
    if (!IS_TAURI) throw new Error("not running inside EasyIsland");
    return invoke<ChatAttachment>("chat_image_save", png, { headers: { "x-name": encodeURIComponent(name) } });
  },
  /** Paths dropped on the chat: files into the Vassoio, folders as they are. */
  chatAttach: (paths: string[]) => callOrThrow<ChatAttachment[]>("chat_attach", { paths }),
  /** 📎: Windows' dialog for several files, or several folders. */
  chatPick: (folders: boolean, accept: string | null = null) => callOrThrow<ChatAttachment[]>("chat_pick", { folders, accept }),
  customAcceptExtensions: (accept: string) => call<string[]>("custom_accept_extensions", { accept }),
  /** «Modifica» / «Rigenera»: the conversation goes back to these lines. */
  chatToDesktop: (sid: string) => callOrThrow<void>("chat_to_desktop", { sid }),
  chatDesktopPull: (sid: string, done: boolean) => call<{ role: "user" | "assistant"; content: string }[]>("chat_desktop_pull", { sid, done }),
  chatRewind: (sid: string, keep: { role: "user" | "assistant"; content: string }[]) => call<void>("chat_rewind", { sid, keep }),
  /** «Esporta»: the conversation as Markdown in the Vassoio. */
  chatExport: (title: string, lines: { role: "user" | "assistant"; content: string }[]) => callOrThrow<DroppedFile>("chat_export", { title, lines }),
  /** «/oggi», «/domani»: the question that gathers the day with the tools (telegram.rs day_prompt). */
  chatDayPrompt: (tomorrow: boolean) => call<string>("chat_day_prompt", { tomorrow }),
  /** «⑂ Dirama da qui»: a new conversation from these lines; the old one stays in the history. */
  chatFork: (sid: string, keep: { role: "user" | "assistant"; content: string }[]) => call<void>("chat_fork", { sid, keep }),
  /** The assistant of the conversation that starts (its instructions); null = none. */
  chatPersona: (sid: string, instructions: string | null) => call<void>("chat_persona", { sid, instructions }),
  /** 🎤: the recorded audio to text (Telegram's «Vocali» service). */
  chatTranscribe: (audio: number[], mime: string) => callOrThrow<string>("chat_transcribe", { audio, mime }),
  /** The island compact (true) or open: WebView2 keeps less memory (webview_memory.rs). */
  webviewMemoryLow: (low: boolean) => call<void>("webview_memory_low", { low }),
  /** Windows' accent colour ("#rrggbb", the shade for dark backgrounds), or null. */
  systemAccent: () => call<string | null>("system_accent"),
  systemLight: () => call<boolean>("system_light"),
  /** Aspetto → Font: the families installed in Windows (lib.rs system_fonts). */
  systemFonts: () => call<string[]>("system_fonts"),
  setWindowLight: (light: boolean) => call<void>("set_window_light", { light }),
  /** 🎤 records or stopped: the microphone in use is not a meeting (presence.rs). */
  chatDictation: (on: boolean) => call<void>("chat_dictation", { on }),
  /** 🎤 with no service: Windows' dictation (Win+H) in the focused field. */
  chatDictateWindows: () => callOrThrow<void>("chat_dictate_windows"),
  chatHistorySearch: (query: string) => call<ChatSummary[]>("chat_history_search", { query }),
  /** The field at the top: the nodes of the map (brain.rs find_nodes). */
  memoryFind: (query: string) => call<MemoryHit[]>("memory_find", { query }),
  quickAnswer: (question: string) => call<QuickAnswer | null>("quick_answer", { question }),
  /** «Chiedi alla memoria» (memory_chat.rs): an answer only from the memory. */
  memoryChat: (question: string, history: { q: string; a: string }[], facts = "") => call<MemoryChatReply | null>("memory_chat", { question, history, facts }),
  /** «Apri in chat» under an answer: the island's chat with the question and the answer (memory-chat-open). */
  memoryChatOpen: (question: string, answer: string) => call<void>("memory_chat_open", { question, answer }),
  /** The notices' window (notices_window.rs): `height` of toasts, placed by `place`; or hidden. */
  noticesShow: (height: number, place: string) => call<void>("notices_show", { height, place }),
  noticesHide: () => call<void>("notices_hide"),
  /** A node's name and card, for a new chat (brain.rs node_brief). */
  memoryNodeBrief: (id: string) => call<[string, string] | null>("memory_node_brief", { id }),
  /** A page found there: the memory window with it selected. */
  memoryWindowSelect: (id: string) => call<void>("memory_window_select", { id }),
  /** The field at the top: Zammad's tickets (zammad.rs search). */
  zammadSearch: (query: string) => call<TicketHit[]>("zammad_search", { query }),
  /** «Prepara» on a ticket: the customer's page, similar tickets, the question (zammad.rs `prepare`). */
  zammadPrepare: (id: number) => callOrThrow<{ label: string; context: string; question: string }>("zammad_prepare", { id }),
  /** «Consiglio IA» of a ticket (ticket_advice.rs): checked for news, rewritten in the background if any. */
  ticketAdviceGet: (id: number) => call<TicketAdvice | null>("ticket_advice_get", { id }),
  ticketAdviceQuestion: () => callOrThrow<string>("ticket_advice_question"),
  ticketAdviceSave: (id: number, text: string) => callOrThrow<TicketAdvice>("ticket_advice_save", { id, text }),
  ticketAdviceRefresh: (id: number) => call<boolean>("ticket_advice_refresh", { id }),
  /** The Zammad card: the overviews and the tickets of `view` (zammad.rs `tickets`). */
  zammadTickets: (view: string | null) => callOrThrow<ZammadList>("zammad_tickets", { view }),
  zammadTicket: (id: number) => callOrThrow<ZammadTicket>("zammad_ticket", { id }),
  /** The card's search: number, title, customer (zammad.rs `find`). */
  zammadFind: (query: string) => callOrThrow<ZammadRow[]>("zammad_find", { query }),
  /** A tag added or removed; the ticket's tags after. */
  zammadTag: (id: number, tag: string, remove: boolean) => callOrThrow<string[]>("zammad_tag", { id, tag, remove }),
  /** «Unisci…»: into the ticket with that number; the id where it went. */
  zammadMerge: (id: number, into: string) => callOrThrow<number | null>("zammad_merge", { id, into }),
  zammadHistory: (id: number) => callOrThrow<ZammadHistoryLine[]>("zammad_history", { id }),
  zammadTextModules: () => callOrThrow<ZammadTextModule[]>("zammad_text_modules"),
  zammadForm: () => callOrThrow<{ groups: ZammadOpt[]; priorities: ZammadOpt[] }>("zammad_form"),
  zammadCreate: (ticket: ZammadNewTicket) => callOrThrow<{ id: number; number: string }>("zammad_create", { ticket }),
  zammadContacts: (query: string) => callOrThrow<ZammadContact[]>("zammad_contacts", { query }),
  zammadCustomerCreate: (customer: { firstname: string; lastname: string; email: string; phone: string; organization: string }) =>
    callOrThrow<ZammadContact>("zammad_customer_create", { customer }),
  /** The customer's page of the memory as a card (clients.rs), by a name from Zammad, 3CX or the search; null = no page. */
  clientCard: (name: string) => call<ClientCard | null>("client_card", { name }),
  /** «Crea la pagina cliente» / «Rendila pagina cliente»: sections added, nothing removed; contacts and access lines go in their sections. */
  clientPageMake: (name: string, extra: { aliases?: string[]; contacts?: string[]; access?: string[] } = {}) =>
    callOrThrow<ClientCard>("client_page_make", { name, aliases: extra.aliases ?? [], contacts: extra.contacts ?? [], access: extra.access ?? [] }),
  /** The titles of the customers' pages. */
  clientList: () => call<string[]>("client_list"),
  /** «Salva», «Prendilo tu», «Chiudi», the title: what changed, in one go (missing = unchanged). */
  zammadSave: (id: number, patch: ZammadPatch) => callOrThrow<ZammadTicket>("zammad_save", { id, patch }),
  /** An image of a message as a data: address (raster images only). */
  zammadImage: (ticket: number, article: number, id: number) => callOrThrow<string>("zammad_image", { ticket, article, id }),
  /** «Scarica» on a file: copied into Downloads and shown in Explorer; returns where. */
  zammadAttachmentSave: (ticket: number, article: number, id: number, name: string) =>
    callOrThrow<string>("zammad_attachment_save", { ticket, article, id, name }),
  /** A message: internal note, phone call, or email to the customer (after the card's confirmation). */
  /** The signatures for a ticket (0 = a new one) of a group; the fields filled in. */
  zammadSignatures: (ticket: number, group: number) => callOrThrow<ZammadSignatures>("zammad_signatures", { ticket, group }),
  /** The user's own signature as written in the settings. */
  zammadOwnSignature: () => call<string>("zammad_own_signature"),
  zammadOwnSignatureSave: (html: string) => callOrThrow<void>("zammad_own_signature_save", { html }),
  zammadArticle: (id: number, article: ZammadNewArticle) => callOrThrow<ZammadTicket>("zammad_article", { id, article }),
  /** «Parla» (talk.rs): starts listening or ends the question; true = listening now. */
  talkToggle: () => callOrThrow<boolean>("talk_toggle"),
  talkCancel: () => call<void>("talk_cancel"),
  /** A reply read aloud: base64 audio and its type. */
  talkSpeak: (text: string) => callOrThrow<{ data: string; mime: string }>("talk_speak", { text }),
  chatHistoryPin: (id: string, pinned: boolean) => call<void>("chat_history_pin", { id, pinned }),
  /** ✎ in the history list; an empty title goes back to the first question. */
  chatHistoryRename: (id: string, title: string) => call<void>("chat_history_rename", { id, title }),
  /** What the chat learnt by use (recipes.rs): how many, and forgetting them. */
  recipesCount: () => call<number>("recipes_count"),
  recipesForget: () => call<void>("recipes_forget"),
  /** Impostazioni → Chat → «Smistatore»: the turn log's numbers (router.rs). */
  /** «Puoi chiedere:» from the memory (memory_tips.rs): questions it answers by itself. */
  chatMemoryTips: (text: string, asked: string[]) => call<{ label: string; prompt: string }[]>("chat_memory_tips", { text, asked }),
  /** 👍 (1), 👎 (-1) or taken back (0) under an answer (votes.rs): what EasyIsland learnt. */
  chatVote: (question: string, answer: string, engine: string, direct: boolean, lines: string[], vote: number) =>
    call<string>("chat_vote", { question, answer, engine, direct, lines, vote }),
  votesStats: () => call<{ votes: number; memoryUp: number; memoryDown: number; engineUp: number; engineDown: number; directUp: number; directDown: number; learnt: number }>("votes_stats"),
  /** The voted questions asked again of today's memory, no engine. */
  votesCheck: () => call<{ tried: number; changed: { question: string; up: boolean; now: string[] }[] }>("votes_check"),
  votesForget: () => call<void>("votes_forget"),
  routerStats: () => call<{ turns: number; direct: number; refused: number; prepared: number; again: number; saved: number }>("router_stats"),
  routerForget: () => call<void>("router_forget"),
  /** «Ricerca per significato» on this PC (meaning_local.rs): the model's state, download, removal. */
  meaningLocalStatus: () => call<MeaningLocalStatus>("meaning_local_status"),
  meaningLocalDownload: () => callOrThrow<void>("meaning_local_download"),
  meaningLocalRemove: () => callOrThrow<void>("meaning_local_remove"),
  /** «Esegui» under a command the chat offered (commands.rs). */
  chatCommandRun: (tool: string, args: unknown) => callOrThrow<string>("chat_command_run", { tool, args }),
  /** Suppliers' portals the user taught (portals.rs): list, delete, export and import as JSON. */
  portalsList: () => call<PortalRecipe[]>("portals_list"),
  portalsDelete: (id: string) => call<void>("portals_delete", { id }),
  portalsExport: () => call<string>("portals_export"),
  portalsImport: (text: string) => call<number>("portals_import", { text }),
  /** Telegram (telegram.rs): the bot, the linked chat, the last error. */
  telegramInfo: () => call<TelegramInfo>("telegram_info"),
  telegramLinkCode: () => callOrThrow<string>("telegram_link_code"),
  telegramUnlink: () => callOrThrow<void>("telegram_unlink"),
  telegramRestart: () => call<void>("telegram_restart"),
  easymemoryInfo: () => call<EasymemoryInfo>("easymemory_info"),
  /** Files to collaborators (easymemory_file.rs). */
  easymemoryFiles: () => callOrThrow<EasymemoryFiles>("easymemory_files"),
  easymemoryFileSend: (paths: string[], to: string[], note: string) => callOrThrow<void>("easymemory_file_send", { paths, to, note }),
  easymemoryFileTake: (id: string) => callOrThrow<string>("easymemory_file_take", { id }),
  easymemoryFileRemove: (id: string) => callOrThrow<void>("easymemory_file_remove", { id }),
  easymemoryFilePick: () => callOrThrow<string[]>("easymemory_file_pick"),
  /** «EasyIsland» in Explorer's right-click menu (shell_menu.rs). */
  shellMenuStatus: () => call<{ available: boolean; on: boolean; current: boolean }>("shell_menu_status"),
  shellMenuSet: (on: boolean) => callOrThrow<{ available: boolean; on: boolean; current: boolean }>("shell_menu_set", { on }),
  shellMenuTake: () => call<[string, string[]]>("shell_menu_take"),
  easymemoryCreate: (url: string, code: string, group: string, person: string, pc: string) => callOrThrow<void>("easymemory_create", { url, code, group, person, pc }),
  easymemoryJoin: (url: string, code: string, name: string, pc: string) => callOrThrow<void>("easymemory_join", { url, code, name, pc }),
  easymemoryInvite: (kind: "persona" | "pc", name: string) => callOrThrow<EasymemoryInvite>("easymemory_invite", { kind, name }),
  easymemoryInvites: () => callOrThrow<EasymemoryInvite[] | { inviti?: EasymemoryInvite[] }>("easymemory_invites"),
  easymemoryInviteCancel: (id: string) => callOrThrow<void>("easymemory_invite_cancel", { id }),
  /** An empty id = this PC. */
  easymemoryUnlink: (id: string) => callOrThrow<void>("easymemory_unlink", { id }),
  easymemoryRemovePerson: (id: string) => callOrThrow<void>("easymemory_remove_person", { id }),
  easymemoryPanel: () => callOrThrow<void>("easymemory_panel"),
  /** The panel of easymemory on a conversation of its Agente. */
  easymemoryPanelAt: (conv: string) => callOrThrow<void>("easymemory_panel_at", { conv }),
  /** «Continua sul server»: the conversation goes on on easymemory's agent (server_agent.rs import). */
  chatToServer: (sid: string) => callOrThrow<{ id: string; conv: string }>("chat_to_server", { sid }),
  easymemorySharePreview: (kind: "pagina" | "nota", key: string) => callOrThrow<EasymemoryPreview>("easymemory_share_preview", { kind, key }),
  easymemoryShare: (kind: "pagina" | "nota", key: string) => callOrThrow<EasymemoryPreview>("easymemory_share", { kind, key }),
  easymemorySharePlan: (kind: "pagina" | "nota", key: string) => callOrThrow<EasymemoryPlan>("easymemory_share_plan", { kind, key }),
  easymemoryShareEdited: (kind: "pagina" | "nota", key: string, testo: string | null) => callOrThrow<EasymemoryPreview>("easymemory_share_edited", { kind, key, testo }),
  openShareWindow: (items: ["pagina" | "nota", string][]) => callOrThrow<void>("open_share_window", { items }),
  closeShareWindow: () => call<void>("close_share_window"),
  shareWindowPending: async () => (await call<[string, string][]>("share_window_pending")) ?? [],
  easymemoryShareOverview: () => callOrThrow<ShareOverview>("easymemory_share_overview"),
  easymemoryEntryText: (id: string, tipo: "pagina" | "nota", chiave: string) => callOrThrow<{ testo: string; solaLettura: boolean }>("easymemory_entry_text", { id, tipo, chiave }),
  easymemorySyncNow: () => call<void>("easymemory_sync_now"),
  /** The author opens or closes a shared page to the group's changes. */
  easymemorySetOpen: (id: string, open: boolean) => callOrThrow<void>("easymemory_set_open", { id, open }),
  /** A collaborator's open page saved from the memory window. */
  easymemoryGroupSave: (row: string, testo: string) => callOrThrow<void>("easymemory_group_save", { row, testo }),
  /** The last sync round: [when it went well, error after it]. */
  easymemoryLastRound: () => call<[string, string]>("easymemory_last_round"),
  easymemoryClashes: () => callOrThrow<ShareClash[]>("easymemory_clashes"),
  easymemoryClashSave: (chiave: string, testo: string) => callOrThrow<void>("easymemory_clash_save", { chiave, testo }),
  easymemoryClashApart: (impronta: string) => callOrThrow<void>("easymemory_clash_apart", { impronta }),
  easymemoryEntrySave: (tipo: "pagina" | "nota", chiave: string, testo: string) => callOrThrow<string>("easymemory_entry_save", { tipo, chiave, testo }),
  easymemoryUnshare: (id: string, force = false) => callOrThrow<void>("easymemory_unshare", { id, force }),
  easymemoryShared: () => call<EasymemoryShared>("easymemory_shared"),
  easymemoryNotes: () => callOrThrow<EasymemoryNote[] | { note?: EasymemoryNote[] }>("easymemory_notes"),
  easymemoryNoteSend: (id: string, text: string) => callOrThrow<void>("easymemory_note_send", { id, text }),
  catalogOwn: () => call<CatalogOwn[]>("easymemory_catalog_own"),
  catalogPublishPreview: (kind: string, key: string, mcp?: CatalogMcp) => callOrThrow<{ scheda: CatalogCard }>("easymemory_catalog_publish_preview", { kind, key, mcp: mcp ?? null }),
  catalogPublish: (kind: string, key: string, note: string, mcp?: CatalogMcp) => callOrThrow<CatalogLocal>("easymemory_catalog_publish", { kind, key, note, mcp: mcp ?? null }),
  catalogWithdraw: (id: string, force = false) => callOrThrow<void>("easymemory_catalog_withdraw", { id, force }),
  catalogList: () => callOrThrow<CatalogItem[]>("easymemory_catalog_list"),
  catalogPreview: (id: string) => callOrThrow<{ scheda: CatalogCard; installata: number | null; differenze: unknown; conflitto: string | null }>("easymemory_catalog_preview", { id }),
  catalogInstall: (id: string, version: number, keys: Record<string, string>) => callOrThrow<string>("easymemory_catalog_install", { id, version, keys }),
  catalogUninstall: (id: string) => callOrThrow<void>("easymemory_catalog_uninstall", { id }),
  easymemoryNoteDone: (noteId: string, entry: string, text: string, merge: boolean) => callOrThrow<void>("easymemory_note_done", { noteId, entry, text, merge }),
  rdmDataSources: () => callOrThrow<{ id: string; name: string; kind: string }[]>("rdm_data_sources"),
  /** "+ Attività" in the Notion card (due: "YYYY-MM-DD" or null). */
  notionAddTask: (title: string, due: string | null) => callOrThrow<void>("notion_add_task", { title, due }),
  /** "Rimanda" on a task: its new due date. */
  notionPostpone: (id: string, date: string) => callOrThrow<void>("notion_postpone", { id, date }),
  /** Impostazioni → Notion: the databases that look like tasks (score 2 = also by name) or notes. */
  notionSuggest: () => callOrThrow<(NotionPage & { tasks: boolean; notes: boolean; score: number })[]>("notion_suggest"),
  /** Impostazioni → Notion → Viste: what the tasks can be filtered by. */
  notionProperties: (id: string) => callOrThrow<{ name: string; kind: string; options: [string, string][] }[]>("notion_properties", { id }),
  /** Another tasks database chosen: its properties are read again. */
  notionForgetSchemas: () => call<void>("notion_forget_schemas"),
  /** A Notion page's title and text, for the chat. */
  notionPageText: (id: string) => callOrThrow<[string, string]>("notion_page_text", { id }),
  /** The mini Notion of the card (notion_page.rs, views/notionpage.ts): a page or a database to draw. */
  notionOpenPage: (id: string) => callOrThrow<unknown>("notion_open_page", { id }),
  /** `prop`/`page`: only the rows whose relation `prop` contains `page`. */
  notionOpenDatabase: (id: string, prop?: string, page?: string) => callOrThrow<unknown>("notion_open_database", { id, prop, page }),
  notionBlockText: (id: string, kind: string, spans: unknown[]) => callOrThrow<void>("notion_block_text", { id, kind, spans }),
  notionBlockCheck: (id: string, checked: boolean) => callOrThrow<void>("notion_block_check", { id, checked }),
  notionBlockAdd: (parent: string, after: string | null, kind: string, spans: unknown[]) =>
    callOrThrow<unknown>("notion_block_add", { parent, after, kind, spans }),
  notionBlockRetype: (parent: string, id: string, kind: string, spans: unknown[]) =>
    callOrThrow<unknown>("notion_block_retype", { parent, id, kind, spans }),
  /** To Notion's trash. */
  notionBlockDelete: (id: string) => callOrThrow<void>("notion_block_delete", { id }),
  notionPageTitle: (id: string, title: string) => callOrThrow<void>("notion_page_title", { id, title }),
  notionRowSet: (page: string, name: string, kind: string, value: unknown) => callOrThrow<unknown>("notion_row_set", { page, name, kind, value }),
  notionRowAdd: (db: string, title: string, name?: string, kind?: string, value?: unknown) =>
    callOrThrow<unknown>("notion_row_add", { db, title, name, kind, value }),
  /** A row (a page) to Notion's trash. */
  notionPageDelete: (id: string) => callOrThrow<void>("notion_page_delete", { id }),
  /** A picture of a page from Notion's own files, as a data URL. */
  notionImage: (url: string) => callOrThrow<string>("notion_image", { url }),
  /** A picture of the tray on the clipboard. */
  inboxCopy: (name: string) => callOrThrow<void>("inbox_copy", { name }),
  /** A file anywhere (a finished download): open it as Explorer would, or select it there. */
  fileOpen: (path: string, reveal: boolean) => callOrThrow<void>("file_open", { path, reveal }),
  /** Paths named in a chat reply: which exist, resolved (chatpaths.rs). */
  pathsInfo: (paths: string[], base: string | null = null) => callOrThrow<PathInfo[]>("paths_info", { paths, base }),
  /** A path of a reply: open it, show it in Explorer, or copy it into Downloads. */
  pathAction: (path: string, action: "open" | "reveal" | "download") => callOrThrow<string>("path_action", { path, action }),
  /** Drags a file of the tray out of the island into another app (Windows' own drag); resolves when it is over. */
  inboxDrag: (name: string) => callOrThrow<void>("inbox_drag", { name }),
  /** «Sposta nella cartella di lavoro»: into `dest` (relative), moved or copied. */
  inboxToWork: (name: string, dest: string, copy: boolean) => callOrThrow<string>("inbox_to_work", { name, dest, copy }),
  /** The work folder (workdir.rs): `rel` is relative to it, with "/". */
  workList: (rel: string) => callOrThrow<WorkListing>("work_list", { rel }),
  workOpen: (rel: string, reveal: boolean) => callOrThrow<void>("work_open", { rel, reveal }),
  workRename: (rel: string, name: string) => callOrThrow<string>("work_rename", { rel, name }),
  workMkdir: (parent: string, name: string) => callOrThrow<string>("work_mkdir", { parent, name }),
  workMove: (rel: string, dest: string) => callOrThrow<string>("work_move", { rel, dest }),
  workTrash: (rel: string) => callOrThrow<void>("work_trash", { rel }),
  workToInbox: (rel: string) => callOrThrow<{ name: string; path: string; size: number }>("work_to_inbox", { rel }),
  workDrag: (rel: string) => callOrThrow<void>("work_drag", { rel }),
  /** Windows' folder dialog; the folder chosen becomes the work folder (null: cancelled). */
  workPick: () => callOrThrow<string | null>("work_pick"),
  /** Is the left mouse button held (anywhere on the screen)? */
  mouseButtonDown: () => call<boolean>("mouse_button_down"),
  /** "Estrai…" on a dropped ZIP. `place`: "beside" | "downloads" | "desktop". */
  zipList: (path: string) => callOrThrow<{ count: number; size: number; names: string[] }>("zip_list", { path }),
  zipExtract: (path: string, name: string, place: string, source: string | null) =>
    callOrThrow<string>("zip_extract", { path, name, place, source }),
  /** Musica: "toggle", "prev", "next". */
  mediaCommand: (command: string) => call<void>("media_command", { command }),
  hotkeyFailures: () => call<string[]>("hotkey_failures"),
  /** Settings: a shortcut field is listening, so no shortcut may fire meanwhile. */
  hotkeysSuspend: (on: boolean) => call<void>("hotkeys_suspend", { on }),
  /** Widgets. */
  widgetTest: (widget: unknown) =>
    callOrThrow<{ id: string; level: string; summary: string; fields: { label: string; value: string }[]; at: number }>(
      "widget_test", { widget },
    ),
  widgetRefresh: (id: string) => call<void>("widget_refresh", { id }),
  /** The checks' last results (the first round runs before the island listens). */
  widgetResults: async () => (await call<WidgetStatus[]>("widget_results")) ?? [],
  /** Weekly recap (recap.rs): turns and decisions from `since` (Unix seconds). */
  recapHistory: (since: number) => call<RecapHistory>("recap_history", { since }),
  recapMarkShown: (week: string) => call<void>("recap_mark_shown", { week }),
  /** The morning ("morning") or end-of-day ("evening") recap was shown on `day` (YYYY-MM-DD). */
  recapMarkDay: (which: "morning" | "evening", day: string) => call<void>("recap_mark_day", { which, day }),
  /** The engine's summary for the recap card, when there is one for today (giornata.rs). */
  dailyAiText: (which: "morning" | "evening") => call<DayText | null>("daily_ai_text", { which }),
  /** «Chiedi il riassunto» on the recap card. */
  dailyAiWrite: (which: "morning" | "evening") => callOrThrow<void>("daily_ai_write", { which }),
  /** Repositories with changes not committed, pull requests waiting (daily.rs). */
  dailyDigest: () => call<DailyDigest>("daily_digest"),
  /** A card from Claude Code: the button clicked, or why there is none ("closed", "hidden", "replaced"). */
  momentCardAnswer: (id: string, choice: string | null, reason: string | null) =>
    call<void>("moment_card_answer", { id, choice, reason }),
  /** EasyIsland's tools in Claude Code's user configuration (mcp_setup.rs). */
  mcpClaudeStatus: () => call<{ cli: boolean; installed: boolean; current: boolean; entry: string }>("mcp_claude_status"),
  mcpClaudeApply: (install: boolean) => callOrThrow<string>("mcp_claude_apply", { install }),
  /** Claude Desktop's own chat (claude_desktop_config.json, mcp_setup.rs). */
  mcpDesktopStatus: () => call<{ cli: boolean; installed: boolean; current: boolean; entry: string }>("mcp_desktop_status"),
  mcpDesktopApply: (install: boolean) => callOrThrow<string>("mcp_desktop_apply", { install }),
  mcpAgyStatus: () => call<{ cli: boolean; installed: boolean; current: boolean; entry: string }>("mcp_agy_status"),
  mcpAgyApply: (install: boolean) => callOrThrow<string>("mcp_agy_apply", { install }),
  recapClear: () => call<void>("recap_clear"),
  /** From the settings window: the island opens the recap. */
  recapShow: () => call<void>("recap_show"),
  dailyShow: () => call<void>("daily_show"),
  /** Lingua: the windows are rebuilt in the new language. */
  restartApp: () => call<void>("restart_app"),
  /** Backup. */
  settingsExport: () => callOrThrow<string>("settings_export"),
  settingsImport: (text: string) => callOrThrow<{ settings: Settings; note: string }>("settings_import", { text }),
  /** Settings window: MCP servers configured in Claude Code (names only). */
  mcpServersConfigured: () => call<string[]>("mcp_servers_configured"),
  /** Settings window: is Claude Code installed and signed in? */
  claudeCliStatus: () => call<ClaudeCliStatus>("claude_cli_status"),
  /** Copies a dropped file into the inbox. */
  ingestFile: (path: string) => callOrThrow<DroppedFile>("ingest_file", { path }),
  /** "Riquadra e chiedi" (screenshot.rs): freezes the screen under the mouse; where it is, in physical px. */
  captureBegin: () => callOrThrow<CaptureScreen>("capture_begin"),
  /** The frozen screen's pixels, RGBA, raw. */
  captureFrame: () => callOrThrow<ArrayBuffer>("capture_frame"),
  /** The island's window covers the frozen screen and takes mouse and keys. */
  captureShow: () => callOrThrow<void>("capture_show"),
  /** Back to the island; the frozen screen is dropped. */
  captureEnd: () => call<void>("capture_end"),
  /** A zone of the frozen screen (physical px) as a PNG in the inbox. */
  captureSave: (z: CaptureZone) => callOrThrow<DroppedFile>("capture_save", { ...z }),
  /** A zone on the clipboard, as a picture. */
  captureCopy: (z: CaptureZone) => callOrThrow<void>("capture_copy", { ...z }),
  /** A zone's text (Windows' OCR), also copied. */
  captureText: (z: CaptureZone) => callOrThrow<string>("capture_text", { ...z }),
  /** The carried character's face, drawn under the pointer in a window of its own (carry.rs). */
  carryFrame: (width: number, height: number, rgba: number[]) => call<void>("carry_frame", { width, height, rgba }),
  /** The character of the chat tab carried over other windows: the island keeps the mouse meanwhile. */
  windowPick: (active: boolean) => call<void>("window_pick", { active }),
  /** The window under the cursor while the character is carried. */
  windowUnderCursor: () => call<WindowInfo | null>("window_under_cursor"),
  /** The character let go: the window under the cursor, captured. */
  windowDrop: () => callOrThrow<WindowShot | null>("window_drop"),
  /** Only ever tells you whether a key exists — never its value. */
  secretPresent: (key: string) => call<boolean>("secret_present", { key }),
  secretSet: (key: string, value: string) => callOrThrow<void>("secret_set", { key, value }),
  secretClear: (key: string) => callOrThrow<void>("secret_clear", { key }),

  // ── Integrations ──────────────────────────────────────────────────────────
  refreshIntegration: (id: string) => call<void>("refresh_integration", { id }),
  /** Opens the configured n8n instance in the browser. */
  openN8n: () => call<void>("open_n8n"),
  openZammad: () => call<void>("open_zammad"),
  /** "Apri" for the integrations that are a Windows tool or a server (lib.rs, open_integration). */
  openIntegration: (id: string) => call<boolean>("open_integration", { id }),

  // ── 3CX ───────────────────────────────────────────────────────────────────
  threecxCall: (number: string, device: string | null) => callOrThrow<void>("threecx_call", { number, device }),
  /** "answer" | "hangup" | "decline" */
  threecxAction: (id: string, action: string) => callOrThrow<void>("threecx_action", { id, action }),
  threecxContacts: (query: string) => callOrThrow<ThreecxContact[]>("threecx_contacts", { query }),
  threecxHistory: (missed: boolean) => callOrThrow<ThreecxHistoryItem[]>("threecx_history", { missed }),
  threecxStatus: (profile: string) => callOrThrow<void>("threecx_status", { profile }),
  threecxResetMissed: () => call<void>("threecx_reset_missed"),
  /** Our connected call handed to a colleague or a number. */
  threecxTransfer: (id: string, number: string) => callOrThrow<void>("threecx_transfer", { id, number }),
  /** A call ringing for us sent to a number, or to our voicemail (""). */
  threecxDivert: (id: string, number: string) => callOrThrow<void>("threecx_divert", { id, number }),
  /** A colleague's ringing call answered here. */
  threecxPickup: (id: string, device: string | null) => callOrThrow<void>("threecx_pickup", { id, device }),
  /** "Questo PC": one step of a WebRTC call; the PBX's id of the call. */
  threecxWebrtc: (id: number, sdpType: number, transaction: number | null, sdp: string, destination: string, replace: number | null) =>
    callOrThrow<number>("threecx_webrtc", { id, sdpType, transaction, sdp, destination, replace }),
  /** The user's ringtone as a data URL; null = the built-in one. */
  threecxRingtone: () => call<string | null>("threecx_ringtone"),
  /** A picked ringtone file (empty = back to the built-in one). */
  threecxSetRingtone: async (name: string, data: Uint8Array) => {
    if (!IS_TAURI) return;
    await invoke<void>("threecx_set_ringtone", data, { headers: { "x-name": encodeURIComponent(name) } });
  },
  threecxQueue: (loggedIn: boolean) => callOrThrow<void>("threecx_queue", { loggedIn }),
  threecxChats: () => callOrThrow<ThreecxChat[]>("threecx_chats"),
  threecxMessages: (conversation: number, before: number | null = null) =>
    callOrThrow<ThreecxMessage[]>("threecx_messages", { conversation, before }),
  threecxChatWith: (numbers: string[]) => callOrThrow<ThreecxChat>("threecx_chat_with", { numbers }),
  threecxSend: (conversation: number, text: string) => callOrThrow<void>("threecx_send", { conversation, text }),
  threecxRead: (conversation: number, ids: number[]) => call<void>("threecx_read", { conversation, ids }),
  threecxTyping: (conversation: number) => call<void>("threecx_typing", { conversation }),
  threecxVoicemails: () => callOrThrow<ThreecxVoicemail[]>("threecx_voicemails"),
  /** The PBX calls our phone and plays it. */
  threecxPlayVoicemail: (id: number) => callOrThrow<void>("threecx_play_voicemail", { id }),
  threecxVoicemailHeard: (id: number) => call<void>("threecx_voicemail_heard", { id }),

  /** Tray → Pause. Stops the integration pollers, not just the island. */
  setPaused: (paused: boolean) => call<void>("set_paused", { paused }),
};

export interface IntegrationUpdate {
  id: string;
  data: Record<string, unknown>;
  error: string | null;
  event: { success: boolean; label: string; detail: string | null } | null;
}

/** Impostazioni → Chat → Memoria (memory.rs `Info`). */
export interface MemoryInfo {
  notes: number;
  days: number;
  pages: number;
  inbox: number;
  folder: string;
}

/** One conversation in the chat history (chat_log.rs `Summary`); `updated` in ms. */
/** A memory page found from the field at the top (brain.rs PageHit). */
/** «Chiedi alla memoria» (memory_chat.rs): the answer, who wrote it, the nodes it comes from. */
export interface MemoryChatReply {
  text: string;
  by: string;
  nodes: { id: string; title: string }[];
}

/** An answer from the memory to a question typed in the search (quick_answer.rs). */
export interface QuickAnswer {
  /** Written by a model, or the memory's lines themselves. */
  text: string;
  /** The lines it comes from, as shown. */
  lines: string[];
  /** Where each line is from: a page's title or «nota». */
  sources: string[];
  /** «Potion» or the model that wrote it. */
  by: string;
  /** A procedure: the page of the Mappa it is a section of («p:proxmox»). */
  node?: string;
  /** The user's ability it is: its «/command». */
  skill?: string;
}

export interface MemoryHit {
  /** The memory window's node, "p:<slug>" or "lavoro|p:<slug>". */
  id: string;
  title: string;
  gist: string;
  kind: "page" | "note" | "source" | "old";
  /** The other PC it comes from. */
  origin: string;
}

/** Devolutions Cloud (dvc.rs). */
export interface DvcVault { id: string; name: string }
export interface DvcStatus { on: boolean; count?: number; vaults?: DvcVault[]; at?: number; error?: string | null }
/** An entry of a vault, never a secret: kind Group = a folder; cred PasswordList = a list. */
export interface DvcItem {
  id: string; name: string; kind: string; folder: string; path: string; host: string; user: string; cred: string; vault: string;
  /** RDM's subtype: OTP, AccessCode, SecureNote, EmailAccount, ITAsset, Image… (dvc.rs Item.sub). */
  sub?: string;
}
export interface DvcBrowse { vault: string; path: string; vaults: DvcVault[]; folders: { name: string; path: string; count: number }[]; entries: DvcItem[] }
export interface DvcDetails {
  name: string; kind: string; cred: string; folder: string; host: string; user: string; domain: string;
  /** A web entry's address; the credential entry a connection uses. */
  url?: string; linked?: string;
  /** The password's length: never the password. */
  length: number; description: string;
  rows: { name: string; host: string; user: string; domain: string; length: number; description: string }[];
  sub?: string;
  /** A code can be asked with dvcOtp (an OTP entry, or a credential with an OTP). */
  otp?: boolean;
  /** What an information entry, an OTP or a document keeps; a secret one only as its length. */
  fields?: { key: string; value: string; secret: boolean; length: number }[];
}
/** «Leggi il QR»: the otpauth:// link (holds the secret) and what it says in clear. */
export interface DvcQrScan { link: string; account: string; service: string; from: "screen" | "clipboard" }
export interface DvcOutcome { preview: string[]; id: string; rows: { row: string; userOk: boolean; passwordOk: boolean }[] }

/** A Zammad ticket found from the field at the top (zammad.rs TicketHit). */
export interface TicketHit {
  title: string;
  url: string;
}

/** A choice of the Zammad card's selects (zammad.rs Opt); `kind` for a state: new, open, pending, closed. */
export interface ZammadOpt {
  id: number;
  name: string;
  kind?: string;
}

/** The Zammad card's list (zammad.rs TicketList). */
export interface ZammadList {
  overviews: { link: string; name: string; count: number }[];
  view: string;
  me: number;
  tickets: ZammadRow[];
}

/** A ticket of a list or of the search (zammad.rs TicketRow). */
export interface ZammadRow {
  id: number; number: string; title: string; who: string; customer: string; group: string; state: string; kind: string;
  priority: string; priority_id: number; owner: string; owner_id: number; created: string; updated: string;
  /** When the SLA runs out ("" = none): past it, new and open tickets are «In ritardo». */
  escalation_at: string;
  articles: number; url: string;
}

export interface ZammadPatch { title?: string; state_id?: number; priority_id?: number; owner_id?: number; group_id?: number; pending?: string }
export interface ZammadNewFile { name: string; mime: string; data: string }
export interface ZammadNewArticle { kind: "note" | "email" | "phone"; text: string; /** With its formatting (mailhtml.ts). */ html?: string; to?: string; cc?: string; subject?: string; in_reply_to?: string; time_unit?: number | null; files?: ZammadNewFile[] }
export interface ZammadNewTicket { title: string; group_id: number; customer_id: number; kind: "note" | "email" | "phone"; text: string; html?: string; priority_id: number | null; assign_me: boolean; files: ZammadNewFile[] }
export interface ZammadContact { id: number; name: string; email: string; org_name: string }
export interface ZammadHistoryLine { at: string; who: string; what: string }
export interface ZammadTextModule { id: number; name: string; keywords: string; text: string; html?: string }
/** The signatures of an email (zammad.rs Signatures): the group's in Zammad and the user's own ("" = none). */
export interface ZammadSignatures { zammad: string; zammad_id: number; mine: string }

/** A message of a Zammad ticket (zammad.rs Article). */
export interface ZammadArticle {
  id: number;
  from: string;
  to: string;
  sender: string;
  kind: string;
  internal: boolean;
  at: string;
  subject: string;
  /** Plain text; an image inside it is a line of its own `[[img:ID]]` (an attachment with `inline`). */
  text: string;
  cc: string;
  /** Every file; `inline` ones are the images of the text. Show one with zammadImage, save with zammadAttachmentSave. */
  attachments: ZammadAttachment[];
  /** Names of the files that are not inline images (older field). */
  files: string[];
  /** Minutes accounted with this message. */
  time_unit?: number | null;
}

/** A customer's page of the memory as a card (clients.rs ClientCard). Sections: Contatti, Rete, Server e VM, Accessi, Procedure, Note, then any other. */
export interface ClientCard {
  title: string;
  summary: string;
  aliases: string[];
  /** "tipo: cliente" in the page; false = a page about the customer written before (offer «Rendila pagina cliente»). */
  client: boolean;
  intro: string;
  sections: { name: string; text: string }[];
  links: string[];
  cited_by: string[];
  updated: string;
}

/** A file of a Zammad message (zammad.rs Attachment). */
export interface ZammadAttachment {
  id: number;
  name: string;
  size: number;
  mime: string;
  inline: boolean;
}

/** A Zammad ticket opened in the card (zammad.rs TicketDetail). */
/** A path named in a chat reply (chatpaths.rs). */
export interface PathInfo {
  path: string;
  resolved: string;
  kind: "file" | "dir" | "missing";
  line: number | null;
}

/** One version of a ticket's advice (ticket_advice.rs). */
export interface TicketAdviceVersion {
  at: string;
  text: string;
  articles: number;
  /** "chat", "news", "manual". */
  why: string;
}

export interface TicketAdvice {
  id: number;
  title: string;
  current: TicketAdviceVersion | null;
  history: TicketAdviceVersion[];
  closed: boolean;
  error: string;
  updating: boolean;
}

export interface ZammadTicket {
  id: number; number: string; title: string; url: string;
  customer: string; customer_id: number; customer_email: string; customer_phone: string; org: string; group: string;
  /** Zammad's tags of the ticket. */
  tags: string[];
  group_id: number; groups: ZammadOpt[];
  /** new, open, pending, closed, hidden. */
  kind: string;
  /** When the SLA runs out ("" = none). */
  escalation_at: string;
  /** Minutes accounted in all. */
  time_unit: number;
  state_id: number; priority_id: number; owner_id: number;
  created: string; updated: string; pending: string;
  states: ZammadOpt[]; priorities: ZammadOpt[]; owners: ZammadOpt[];
  articles: ZammadArticle[];
  me: number;
  reply_to: string;
  /** «Rispondi a tutti»: the other addresses of the customer's last email. */
  reply_all: string[];
  /** The Message-ID of the customer's last email. */
  in_reply_to: string;
}

export interface ChatSummary {
  id: string;
  title: string;
  engine: string;
  updated: number;
  turns: number;
  /** 📌: on top, never dropped. */
  pinned?: boolean;
  /** The folder picked for it (Progetto…): the sidebar groups by it. */
  folder?: string;
}

/** Something attached to the chat's question (files.rs → ChatAttachment). */
export interface ChatAttachment {
  name: string;
  path: string;
  folder: boolean;
}

export type ChatContext =
  | { kind: "file"; name: string; path: string }
  | { kind: "files"; files: ChatAttachment[] }
  | { kind: "text"; label: string; text: string }
  | { kind: "window"; appName: string; title: string; url?: string; image?: string };

/** The window the character of the chat tab is carried over (window_drop.rs). */
export interface WindowInfo {
  appName: string;
  title: string;
}

/** The window the character was dropped on: its picture in the inbox, a small copy for the chip. */
export interface WindowShot extends WindowInfo {
  name: string;
  path: string;
  thumb: string;
}

export interface ThreecxContact {
  name: string;
  company: string;
  numbers: string[];
  colleague: boolean;
}

export interface ThreecxHistoryItem {
  name: string;
  number: string;
  kind: "missed" | "received" | "outgoing" | "other";
  at: number;
  answered: boolean;
}

/** A colleague on the PBX (3CX team). */
export interface ThreecxColleague {
  number: string;
  name: string;
  presence: "available" | "away" | "dnd" | "busy" | "ringing" | "offline";
  status: string;
  /** The call ringing for them, which can be answered here. */
  ringingCall: string | null;
  mobile: string;
}

/** A 3CX chat conversation. */
export interface ThreecxChat {
  id: number;
  name: string;
  external: boolean;
  group: boolean;
  /** The colleague's extension in a one-to-one chat, else "". */
  number: string;
  last: string;
  lastAt: number;
  lastMine: boolean;
  unread: number;
}

export interface ThreecxMessage {
  id: number;
  conversation: number;
  mine: boolean;
  from: string;
  text: string;
  file: string | null;
  at: number;
  isNew: boolean;
  system: boolean;
}

export interface ThreecxVoicemail {
  id: number;
  name: string;
  number: string;
  at: number;
  seconds: number;
  isNew: boolean;
  transcription: string;
}

/** A call of the extension, as the 3CX integration reports it. */
/** A connection of Remote Desktop Manager (rdm.rs Entry). */
export interface RdmEntry {
  id: string;
  name: string;
  /** Folder path in RDM ("Clienti\\Rossi Srl"). */
  group: string;
  host: string;
  /** RDM's connection type ("RDPConfigured", "SSHShell"…). */
  kind: string;
  /** A Devolutions Cloud entry: its vault (absent = RDM's own list). */
  vault?: string;
  user?: string;
  cred?: string;
}

/** Impostazioni → Remote Desktop Manager: what is installed (rdm.rs Status). */
export interface RdmStatus {
  exe: string | null;
  protocol: boolean;
  pwsh: string | null;
  module: string | null;
  count: number;
  dataSource: string | null;
  listError: string | null;
  running: boolean;
  at: number;
}

export interface ThreecxCall {
  id: string;
  state: "ringing" | "dialing" | "connected" | "other";
  incoming: boolean;
  name: string;
  number: string;
  since: number;
  canAnswer: boolean;
  /** SIP dialog: links the call to one of "Questo PC" (softphone.ts). */
  dialog: string;
}

export interface DroppedFile {
  name: string;
  path: string;
  size: number;
}

export interface HookStatus {
  installed: boolean;
  /** settings.json still runs the relay of the old version (Coucou). */
  legacy: boolean;
  /** Installed, but an event added by a newer version is missing: install again. */
  outdated?: boolean;
  settingsPath: string;
  hookPath: string;
  hookReady: boolean;
}

/** A login saved for the Anteprima's pages (logins.rs): never its password. */
export interface SavedLogin { id: string; site: string; user: string; name: string; used: number }

export interface HookPreview {
  diff: string;
  backup: string;
  settingsPath: string;
  /** Hand back to hooksApply so only the reviewed diff is ever written. */
  fingerprint: string;
}

/** Same as `call`, but surfaces the error so the UI can show what went wrong. */
async function callOrThrow<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!IS_TAURI) throw new Error("not running inside EasyIsland");
  return invoke<T>(cmd, args);
}

export type BridgeEvent =
  | { name: "cursor"; payload: { x: number; y: number } }
  | { name: "tray"; payload: string }
  | { name: "hook"; payload: Record<string, unknown> }
  | { name: "screen-changed"; payload: null }
  | { name: "click-away"; payload: null };

export interface DragDropPayload {
  type: "enter" | "over" | "drop" | "leave";
  paths?: string[];
}

/**
 * Files dragged onto the island. Only reaches us when the window takes the mouse,
 * and only a drop near the island itself counts (`accepts`; the window takes a
 * held mouse near the island only, see DROP_MARGIN in src-tauri/src/island.rs).
 *
 * The page takes the drop itself (HTML5): Tauri's native drop target is never
 * reached on current WebView2 runtimes. A `File` has no path in the page, so
 * the files go back to Rust with postMessageWithAdditionalObjects, and Rust
 * answers with `file-drop` and their real paths (src-tauri/src/drop.rs).
 */
export async function onDragDrop(handler: (e: DragDropPayload) => void, accepts: (x: number, y: number) => boolean) {
  if (!IS_TAURI) return () => {};
  const hasFiles = (e: DragEvent) => Array.from(e.dataTransfer?.types ?? []).includes("Files");
  // dragenter/dragleave fire for every element crossed: count them.
  let depth = 0;
  // Over the island (its shape plus a margin, `accepts`) or not. The window is
  // much larger than the island: a file anywhere else is refused, never taken.
  let inZone = false;
  const track = (e: DragEvent) => {
    // Always cancelled, or WebView2 would open the file in place of the island;
    // "none" outside the island refuses the drop (the file stays where it was).
    e.preventDefault();
    const ok = accepts(e.clientX, e.clientY);
    if (e.dataTransfer) e.dataTransfer.dropEffect = ok ? "copy" : "none";
    if (ok && !inZone) {
      inZone = true;
      handler({ type: "enter" });
    } else if (!ok && inZone) {
      inZone = false;
      handler({ type: "leave" });
    }
    if (ok) handler({ type: "over" });
  };
  window.addEventListener("dragenter", (e) => {
    if (!hasFiles(e)) return;
    depth++;
    track(e);
  });
  window.addEventListener("dragover", (e) => {
    if (!hasFiles(e)) return;
    track(e);
  });
  window.addEventListener("dragleave", (e) => {
    if (!hasFiles(e)) return;
    if (--depth <= 0) {
      depth = 0;
      if (inZone) {
        inZone = false;
        handler({ type: "leave" });
      }
    }
  });
  window.addEventListener("drop", (e) => {
    e.preventDefault();
    depth = 0;
    const wasInZone = inZone;
    inZone = false;
    // Dropped away from the island: refused, whatever reached the page. (The
    // last dragover, just before the drop, decided; the drop's own coordinates
    // are not trusted.)
    if (!wasInZone) {
      handler({ type: "drop", paths: [] });
      return;
    }
    const files = Array.from(e.dataTransfer?.files ?? []);
    const webview = (window as unknown as {
      chrome?: { webview?: { postMessageWithAdditionalObjects?: (m: unknown, o: File[]) => void } };
    }).chrome?.webview;
    if (!files.length || !webview?.postMessageWithAdditionalObjects) {
      handler({ type: "drop", paths: [] });
      return;
    }
    // A string: Tauri's own handler sees every message first and, on anything
    // else, fails in a way that stops WebView2 from calling ours.
    try {
      webview.postMessageWithAdditionalObjects("easyisland-drop", files);
    } catch (err) {
      void Bridge.log(`drop: could not hand the files over: ${err}`);
      handler({ type: "drop", paths: [] });
    }
  });
  // This page's own drops only: the global listen also hears the fixed bar's (drop.rs emit_to).
  return getCurrentWebview().listen<string[]>("file-drop", (ev) => handler({ type: "drop", paths: ev.payload }));
}

/** What the morning and end-of-day card shows (daily.rs). */
export interface DailyDigest {
  repos: { name: string; path: string; branch: string; changed: number; ahead: number }[];
  /** null when neither `gh` nor a GitHub token is there. */
  prs: { title: string; repo: string; url: string; number: number; review: boolean }[] | null;
}

/** A Notion page or database (integrations.rs parse_notion_page). */
export interface NotionPage {
  id: string;
  title: string;
  emoji: string | null;
  database?: boolean;
  lastEditedAt: string;
  url: string;
}

/** The frozen screen of "Riquadra e chiedi", physical px. */
export interface CaptureScreen {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** A zone of the frozen screen, physical px from its top-left corner. */
export interface CaptureZone {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** Impostazioni → Chat → Modello sul PC (local_model.rs Status). */
export interface LocalModelStatus {
  runtime: boolean;
  runtimeSize: number;
  models: { id: string; name: string; size: number; installed: boolean; partial: number; fit: "ok" | "tight" | "no"; npu?: boolean }[];
  /** The model the server has loaded now (catalog id or path), null when off. */
  running: string | null;
  runningGpu: boolean;
  downloading: string | null;
  modelsDir: string;
  hardware: { gpus: { name: string; vendor: string; dedicatedMb: number; sharedMb: number; discrete: boolean }[]; ramMb: number; vulkan: boolean; npu?: boolean };
  /** Where a model runs here: "gpu" (a card of its own), "igpu" (integrated), "cpu". */
  place: "gpu" | "igpu" | "cpu";
  recommended: string;
  /** What llama.cpp sees («Vulkan0: …»); null before the engine is downloaded. */
  devices: string[] | null;
}

export interface LocalModelBench {
  writeTps: number;
  readTps: number;
  ms: number;
  gpu: boolean;
  sample: string;
}

/** The browser preview of Impostazioni → Chat → Modello sul PC. */
const PREVIEW_LOCAL_MODEL: LocalModelStatus = {
  runtime: true,
  runtimeSize: 37_155_235,
  models: [
    { id: "qwen3.5-0.8b", name: "Qwen 3.5 0.8B", size: 833_592_096, installed: false, partial: 0, fit: "ok" },
    { id: "gemma-4-e2b", name: "Gemma 4 E2B", size: 2_841_481_184, installed: false, partial: 0, fit: "ok" },
    { id: "qwen3.5-4b", name: "Qwen 3.5 4B", size: 2_740_937_888, installed: true, partial: 0, fit: "ok" },
    { id: "gemma-4-e4b", name: "Gemma 4 E4B", size: 4_590_807_392, installed: false, partial: 1_200_000_000, fit: "ok" },
    { id: "qwen3.5-9b", name: "Qwen 3.5 9B", size: 5_680_522_464, installed: false, partial: 0, fit: "ok" },
  ],
  running: "qwen3.5-4b",
  runningGpu: true,
  downloading: null,
  modelsDir: "C:\\Users\\…\\AppData\\Local\\EasyIsland\\models",
  hardware: { gpus: [{ name: "NVIDIA GeForce RTX 3070", vendor: "nvidia", dedicatedMb: 8192, sharedMb: 16300, discrete: true }], ramMb: 32768, vulkan: true },
  place: "gpu",
  recommended: "qwen3.5-9b",
  devices: ["Vulkan0: NVIDIA GeForce RTX 3070 (8192 MiB, 7187 MiB free)"],
};

export async function onEvent<T>(name: string, handler: (payload: T) => void) {
  if (!IS_TAURI) return () => {};
  return listen<T>(name, (e) => handler(e.payload));
}

export interface NotionMapStatus {
  databases: number;
  pages: number;
  at: number;
}

/** A run of a flow (flows.rs), as Impostazioni → Esecuzioni lists it. */
export interface FlowRunInfo {
  id: string;
  flowId: string;
  name: string;
  cause: string;
  status: "running" | "done" | "failed" | "stopped";
  started: number;
  ended: number;
  steps: number;
}

export interface FlowRun {
  id: string;
  flow: import("./state").Automation;
  cause: string;
  status: FlowRunInfo["status"];
  started: number;
  ended: number;
  trace: { node: string; kind: string; what: string; ok: boolean; out: string; at: number }[];
}

/** An artifact found on the PC (artifacts.rs `scan`). */
export interface ArtifactFound { path: string; name: string; place: string; kind: "html" | "jsx"; title: string; size: number; modified: number }
/** What an artifact loads and what EasyIsland adapts (artifacts.rs `analyse`). */
export interface ArtifactAnalysis { kind: "html" | "jsx"; title: string; size: number; libraries: string[]; network: string[]; adapted: string[]; missing: string[] }

/** The chat's context panel: the parts with their tokens (claude_cli::context_usage, engine_usage::parts). */
export interface ContextUsage {
  parts: { id: string; name: string; tokens: number; kind: string }[];
  used: number;
  /** The model's window; 0 when unknown. */
  window: number;
  /** Where Claude Code compacts by itself; 0 when unknown. */
  compactAt: number;
  /** Counted by EasyIsland from the characters it sent. */
  estimated?: boolean;
}
