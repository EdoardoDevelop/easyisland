// Chat view — DOM port of PromptView / ChatBubble / TypingDotsView from
// IslandViewContent.swift.

import { h, svg, clear, clipMark, tip } from "./dom";
import { ICONS } from "./icons";
import { ICON_PLAY_MS, clipIcon, lensIcon, planeIcon, playIcon } from "./anim-icons";
import { Bridge, onEvent, type ChatContext, type ChatSummary, type ContextUsage, type PathInfo } from "../core/bridge";
import { Sound } from "../core/sound";
import { CHAT_ENGINES, MAX_OPEN_CHATS, State, engineLabel, newChatSession, type AskQuestion, type ChatAssistant, type ChatEngine, type ChatMessage, type ChatSessionState, type QuickAction, type Skill, type BgTask, type TurnUsage, type ChatCommand, type ChatAlt, type MemorySaved , USUAL_MATES } from "../core/state";
import { shareButton } from "../memory/share";
import { calculate, formatResult, plainResult } from "../core/calc";
import { renderMarkdown } from "../core/markdown";
import { editCard } from "../core/md-diff";
import type { ViewHost } from "./views";
import { remoteData, toggleRemoteLink } from "./remote";
import { isPopped } from "../island/popout";
import { TypeLine, splitStatus, stepStart } from "./typeline";
import { ChatEmpty, emptyArt } from "./chat-empty";
import { ChatTerm } from "./chat-terminal";
import { docsPanel } from "./chat-docs";
import { ReplyBlocks } from "./chat-live";
import { chatFind } from "./chat-find";
import { FreshText, Glide, keepPlace } from "./chat-flow";
import { chatMap } from "./chat-map";
import { quoteButton, quoted } from "./chat-quote";
import { ChatPanes, MAX_MATES, panesOf, leadOf, engineName, mateMenu, paneName } from "./chat-panes";
import { markable, markImage, type Attached } from "./chat-mark";
import { recapCard, recapFor } from "./chat-recap";
import * as Notices from "../notices/notices";
import { withFuzzy } from "../core/fuzzy";
import { contextTips, helpGroups, memoryTips, pageKind, tipsKey, tipsText, type Tip } from "./chat-tips";
import { locale, t, tn } from "../core/i18n";
import { frameFor, winOf } from "../core/motion";
import { answerChatCard, chatCard } from "../island/moments";

let nextId = 1;

/** Set by the chat view: sends a message as if typed (used by quick actions). */
let externalSend: ((query: string) => void) | null = null;

/** The browser preview has no backend: a scene fills the history list here (dev/scenes.ts). */
let historyDemo: ChatSummary[] = [];

/** Tokens of context past which the chat suggests compacting (12 Nov 2026: on the laptop 2/3 of a week's tokens were steps over this). */
const HEAVY_CONTEXT = 100_000;
export function setHistoryDemo(list: ChatSummary[]) {
  historyDemo = list;
}

/**
 * `text` without the part `cut` already shown above a message taken into the
 * turn. The reply grows at its end; where it changed before (the task list),
 * it goes back to the last paragraph they share; nothing shared: all of it.
 */
/** An Antigravity slug as model and effort: `gemini-4-hydrogen-high` → [`gemini-4-hydrogen`, `high`]. */
export function splitAgy(id: string): [string, string] {
  const at = id.lastIndexOf("-");
  const last = at > 0 ? id.slice(at + 1) : "";
  return ["low", "medium", "high", "xhigh", "max"].includes(last) ? [id.slice(0, at), last] : [id, ""];
}

/** A readable name for a slug without the effort: `claude-opus-5-5` → «Claude Opus 5.5». */
export function agyLabel(base: string): string {
  const out: string[] = [];
  for (const w of base.split("-").filter(Boolean)) {
    const prev = out.length ? out[out.length - 1] : "";
    if (/^\d+$/.test(w) && /^[\d.]+$/.test(prev)) out[out.length - 1] = `${prev}.${w}`;
    else out.push(/^[a-z]{1,3}$/.test(w) && !["pro"].includes(w) ? w.toUpperCase() : w.charAt(0).toUpperCase() + w.slice(1));
  }
  return out.join(" ");
}

function afterCut(text: string, cut: string): string {
  if (!cut) return text;
  text = text.trimStart();
  cut = cut.trimStart();
  if (text.startsWith(cut)) return text.slice(cut.length).replace(/^\s+/, "");
  let n = 0;
  while (n < text.length && n < cut.length && text[n] === cut[n]) n++;
  const at = text.lastIndexOf("\n\n", n);
  return at > 0 ? text.slice(at).replace(/^\s+/, "") : text;
}

/**
 * A conversation's title as shown: its first line, a file path reduced to the
 * file's name, at most ~70 characters cut on a word. The full one goes in title=.
 */
function shortTitle(text: string): string {
  const line = (text.split("\n").find((l) => l.trim()) ?? "").trim();
  const named = line.replace(/(?:[A-Za-z]:\\|\\\\|~?\/)[^\s"'«»<>|]*[\\/]([^\s\\/"'«»<>|]+)/g, "$1");
  if (named.length <= 70) return named;
  const cut = named.slice(0, 70);
  const space = cut.lastIndexOf(" ");
  return `${(space > 40 ? cut.slice(0, space) : cut).replace(/[\s,.;:–-]+$/, "")}…`;
}

/** Starts a question from outside the chat (a quick action, a shortcut). */
export function sendToChat(query: string) {
  externalSend?.(query);
}

/** Set by the chat view: text put in the field, not sent (a button of the island, island-layout.ts). */
let externalFill: ((text: string) => void) | null = null;
export function fillChat(text: string) {
  externalFill?.(text);
}

/** Called once with the next reply's text («Parla» reads it aloud), or with null if it fails. */
let replyHook: ((text: string | null) => void) | null = null;
export function onNextReply(fn: ((text: string | null) => void) | null) {
  replyHook = fn;
}
function takeReplyHook() {
  const fn = replyHook;
  replyHook = null;
  return fn;
}

/** Set by the chat view: brings back a past conversation (the field at the top). */
let externalReopen: ((id: string) => void) | null = null;
export function reopenChat(id: string) {
  externalReopen?.(id);
}

/** Set by the chat view: brings a conversation back and sends `query` in it, never in another one. */
let externalResume: ((id: string, query: string) => void) | null = null;
export function resumeChat(id: string, query: string) {
  externalResume?.(id, query);
}

/** Set by the chat view: a new conversation, the one on screen stays open in the sidebar. */
let externalFresh: (() => void) | null = null;
/**
 * The chat starts over for something new (a dropped file, a window, a quick
 * action): an empty conversation is reused, one with messages stays open and
 * a new one takes the screen.
 */
export function freshChat() {
  if (externalFresh) return externalFresh();
  State.chatHistory = [];
  void Bridge.chatReset(State.chatSid);
}

/** The engine a conversation uses: the one picked for it, else the default. */
function engineOf(c: ChatSessionState): ChatEngine {
  return c.engineOverride ?? State.settings.chatEngine;
}

/** Where the sidebar is (open or closed), on this PC. */
const SIDE_KEY = "easyisland.chatSidebar";
const SIDE_W_KEY = "easyisland.chatSideWidth";
/** The sidebar's width, dragged by its edge (between these). */
const SIDE_MIN_W = 180;
const SIDE_MAX_W = 480;
export const SIDE_DEFAULT_W = 236;
let sideWidth = loadSideWidth();

/** How wide the chat's sidebar is: the island grows by this (island.ts chatSideRoom). */
export function chatSideWidth(): number {
  return sideWidth;
}

function loadSideWidth(): number {
  try {
    const v = Number(localStorage.getItem(SIDE_W_KEY));
    return v >= SIDE_MIN_W && v <= SIDE_MAX_W ? v : SIDE_DEFAULT_W;
  } catch {
    return SIDE_DEFAULT_W;
  }
}
function loadSide(): boolean {
  try {
    return localStorage.getItem(SIDE_KEY) !== "0";
  } catch {
    return true;
  }
}
/** Projects closed in the sidebar (lower-case folders): a convenience of this PC. */
const PROJECTS_KEY = "chat.projects.closed";
function readClosedProjects(): Set<string> {
  try {
    return new Set(JSON.parse(localStorage.getItem(PROJECTS_KEY) ?? "[]") as string[]);
  } catch {
    return new Set();
  }
}
function saveClosedProjects(closed: Set<string>) {
  try {
    localStorage.setItem(PROJECTS_KEY, JSON.stringify([...closed]));
  } catch {
    /* storage off: they open again next time */
  }
}

function saveSide(open: boolean) {
  try {
    localStorage.setItem(SIDE_KEY, open ? "1" : "0");
  } catch {
    /* storage off: the sidebar opens again next time */
  }
}

/** The text being written survives a restart of EasyIsland (only this one, on this PC). */
const DRAFT_KEY = "easyisland.chatDraft";
/** The messages still in line when EasyIsland closed: back in the field at the next start, never lost. */
const QUEUE_KEY = "easyisland.chatQueue";
function loadDraft(): string {
  try {
    const draft = localStorage.getItem(DRAFT_KEY) ?? "";
    const queued: unknown = JSON.parse(localStorage.getItem(QUEUE_KEY) ?? "[]");
    localStorage.removeItem(QUEUE_KEY);
    const waiting = Array.isArray(queued) ? queued.filter((q): q is string => typeof q === "string" && q.trim() !== "") : [];
    return [draft, ...waiting].filter((x) => x.trim()).join("\n\n");
  } catch {
    return "";
  }
}
/** Every open conversation's queue, as it is now (renderQueue). */
function saveQueues(all: string[]) {
  try {
    if (all.length) localStorage.setItem(QUEUE_KEY, JSON.stringify(all));
    else localStorage.removeItem(QUEUE_KEY);
  } catch {
    /* storage off: the queue just does not survive */
  }
}
/** The drafts of the conversations in the history, by id: back when one is reopened, after a restart too. */
const DRAFTS_KEY = "easyisland.chatDrafts";
/** An answer longer than this, ended out of sight, says so (doneNotice). */
const LONG_TURN = 30_000;
const DRAFTS_KEPT = 60;
function draftsAll(): Record<string, string> {
  try {
    const all: unknown = JSON.parse(localStorage.getItem(DRAFTS_KEY) ?? "{}");
    return all && typeof all === "object" ? (all as Record<string, string>) : {};
  } catch {
    return {};
  }
}
/** What is written in `c`'s field, kept under its id in the history (none yet: only the field's own draft). */
function keepDraft(c: ChatSessionState, text: string) {
  if (!c.logId) return;
  try {
    const all = draftsAll();
    delete all[c.logId];
    if (text.trim()) all[c.logId] = text;
    const keys = Object.keys(all);
    for (const old of keys.slice(0, Math.max(0, keys.length - DRAFTS_KEPT))) delete all[old];
    localStorage.setItem(DRAFTS_KEY, JSON.stringify(all));
  } catch {
    /* storage off: the draft lasts as long as the conversation stays open */
  }
}
function saveDraft(text: string) {
  try {
    if (text.trim()) localStorage.setItem(DRAFT_KEY, text);
    else localStorage.removeItem(DRAFT_KEY);
  } catch {
    /* storage off: the draft just does not survive */
  }
}

/** "🧠 2 per significato" under an answer: the memory lines the meaning found (memory_meaning.rs), on hover. */
function meaningMark(found: [string, number][]): HTMLElement {
  const lines = [t("Note trovate nella memoria per significato (con la vicinanza, da 0 a 1):")];
  for (const [line, score] of found) {
    const text = line.length > 140 ? `${line.slice(0, 140)}…` : line;
    lines.push(`• ${text} (${score.toFixed(2).replace(".", ",")})`);
  }
  return h("span", { class: "msg-usage", title: lines.join("\n"), text: `🧠 ${t("{n} per significato", { n: found.length })}` });
}

/** "5 passi · 120k letti" under an answer of Claude Code; the tools and the light start on hover. */
function usageMark(u: TurnUsage): HTMLElement {
  const k = (n: number) => (n >= 1000 ? `${Math.round(n / 1000)}k` : String(n));
  const tools = u.tools.map(([n, c]) => (c > 1 ? `${n} ×${c}` : n)).join(", ");
  const lines = [
    t("{s} passi: ogni passo rilegge la conversazione", { s: u.steps }),
    t("Token letti {r}, scritti {o}; contesto più grande {p}", { r: k(u.read), o: k(u.out), p: k(u.peak) }),
  ];
  if (tools) lines.push(t("Strumenti: {t}", { t: tools }));
  if (u.light) lines.push(t("Ripresa leggera: la conversazione pesava {n} token, EasyIsland l'ha ripresa in una sessione nuova con domande e risposte", { n: k(u.light) }));
  const text = `${u.light ? "⤓ " : ""}${t("{s} passi · {r} letti", { s: u.steps, r: k(u.read) })}`;
  return h("span", { class: "msg-usage", title: lines.join("\n"), text });
}

const PICTURE_EXT = /\.(png|jpe?g|gif|bmp|webp|tiff?|heic|jfif)$/i;
function isPicture(path: string): boolean {
  return PICTURE_EXT.test(path);
}
function fileName(path: string): string {
  return path.replace(/[\\/]+$/, "").split(/[\\/]/).pop() ?? path;
}
/** Photos already loaded, by path: a bubble drawn again does not ask Windows again. */
const pictureCache = new Map<string, string | null>();

/** The photos of a question: clic = in the Anteprima (or their program). A photo no longer there shows its name. */
function pictureStrip(paths: string[]): HTMLElement {
  const strip = h("div", { class: `bubble-pics${paths.length === 1 ? " one" : ""}` });
  for (const p of paths) {
    const name = fileName(p);
    const cell = h("button", { class: "bubble-pic", title: `${name}\n${t("Clic: apri la foto")}`, "aria-label": name }) as HTMLButtonElement;
    cell.addEventListener("click", (e) => {
      e.stopPropagation();
      chatPathAction(p, canPreview(p) && State.settings.chatPreview !== false ? "preview" : "open");
    });
    const show = (src: string | null) => {
      if (src) cell.replaceChildren(h("img", { src, alt: name, draggable: "false" }));
      else {
        cell.classList.add("gone");
        cell.disabled = true;
        cell.title = t("La foto non c'è più: {name}", { name: p });
        cell.replaceChildren(h("span", { text: name }));
      }
    };
    const known = pictureCache.get(p);
    if (known !== undefined) show(known);
    else {
      void Bridge.chatPicture(p).then((src) => {
        pictureCache.set(p, src);
        if (pictureCache.size > 200) pictureCache.delete(pictureCache.keys().next().value as string);
        show(src);
      }).catch(() => show(null));
    }
    strip.append(cell);
  }
  return strip;
}

/** Messages just sent: their row comes in once with a short rise (chat-flow). */
const entering = new WeakSet<ChatMessage>();

function bubble(message: ChatMessage, live = false, blocks = replyBlocks): HTMLElement {
  if (message.role === "user") {
    // «Chiedi su questo» (chat-quote.ts): the quoted lines on top, apart from the question.
    const lead = /^(?:>[^\n]*\n)+\n?/.exec(message.content);
    const b = lead
      ? h("div", { class: "bubble" },
        h("div", { class: "bubble-quote", text: lead[0].trim().split("\n").map((l) => l.replace(/^>\s?/, "")).join("\n") }),
        message.content.slice(lead[0].length))
      : h("div", { class: "bubble", text: message.content });
    const pics = (message.files ?? []).filter(isPicture);
    // Photos as photos; the other files by name (from the paths, for a reopened conversation).
    const others = message.file
      ? message.file.split(", ").filter((n) => !pics.some((p) => fileName(p) === n))
      : (message.files ?? []).filter((p) => !isPicture(p)).map(fileName);
    if (others.length) b.prepend(h("div", { class: "bubble-file" }, clipMark(), others.join(", ")));
    if (pics.length) b.prepend(pictureStrip(pics));
    // Asked by another engine of the conversation (chat-panes.ts), not by the user.
    if (message.from) b.prepend(h("div", { class: "bubble-from", text: t("da {who}", { who: message.from }) }));
    return h("div", { class: `chat-row user${message.from ? " relayed" : ""}` }, b);
  }
  // Claude answers in markdown: rendered as DOM, never as HTML (core/markdown.ts).
  if (message.reviewer) {
    return h("div", { class: "chat-row" },
      h("div", { class: "reply md second" },
        h("div", { class: "second-head", text: `⇄ ${t("Seconda opinione · {e}", { e: message.reviewer })}` }),
        ...renderMarkdown(message.content, MD_HOOKS)));
  }
  const reply = h("div", { class: "reply md" }, ...(live ? blocks.live(message.content) : blocks.done(message)));
  // While it streams this runs many times a second: the finished reply checks them.
  if (!live) void checkPaths(reply);
  return h("div", { class: "chat-row" }, reply);
}

/** The replies' blocks, read as little as possible (chat-live.ts). */
const replyBlocks = new ReplyBlocks(() => MD_HOOKS);

// Links and file paths of a reply open in the preview (src/preview/), or in
// the browser with Ctrl+clic or with Impostazioni → Chat → Anteprima off.
const MD_HOOKS = {
  openUrl: (url: string, e?: MouseEvent) => {
    if (State.settings.chatPreview === false || e?.ctrlKey) void Bridge.openUrl(url);
    else void Bridge.previewOpen(url).catch(() => void Bridge.openUrl(url));
  },
  openPath: (path: string, e?: MouseEvent) => openChatPath(path, e?.currentTarget instanceof HTMLElement ? e.currentTarget : null, e?.ctrlKey),
  // Under a block of code (22 Nov 2026): into the chat's terminal, or into a file.
  canRun: (lang: string) => codeShell(lang) !== null,
  runCode: (code: string, lang: string) => codeHooks.run(code, lang),
  saveCode: (code: string, lang: string) => codeHooks.save(code, lang),
  ask: (text: string) => codeHooks.ask(text),
  reply: (text: string) => codeHooks.reply(text),
};

/** What the chat's view does with a block of code (set by buildPrompt, which has the terminal). */
const codeHooks: { run(code: string, lang: string): void; save(code: string, lang: string): void; ask(text: string): void; reply(text: string): void; wsl: boolean } = {
  run: () => {},
  save: () => {},
  ask: () => {},
  reply: () => {},
  wsl: false,
};

/** The terminal's shell for a block's language (terminal.rs shells); null: not a shell's code. */
function codeShell(lang: string): string | null {
  const l = lang.trim().toLowerCase();
  if (["powershell", "ps1", "ps", "pwsh", "posh"].includes(l)) return "powershell";
  if (["cmd", "bat", "batch", "dos"].includes(l)) return "cmd";
  if (["bash", "sh", "shell", "zsh", "console"].includes(l)) return codeHooks.wsl ? "wsl" : null;
  return null;
}

/** A file name for a block of code: «codice» with its language's extension. */
function codeFileName(lang: string): string {
  const l = lang.trim().toLowerCase();
  const ext: Record<string, string> = {
    powershell: "ps1", ps1: "ps1", ps: "ps1", pwsh: "ps1", cmd: "bat", bat: "bat", batch: "bat", dos: "bat",
    bash: "sh", sh: "sh", shell: "sh", zsh: "sh", javascript: "js", js: "js", typescript: "ts", ts: "ts",
    json: "json", jsonc: "json", python: "py", py: "py", rust: "rs", rs: "rs", sql: "sql", html: "html", xml: "xml", mermaid: "mmd", mmd: "mmd", chart: "json", grafico: "json",
    svg: "svg", css: "css", yaml: "yml", yml: "yml", ini: "ini", toml: "toml", csharp: "cs", cs: "cs", go: "go",
    java: "java", php: "php", cpp: "cpp", c: "c", markdown: "md", md: "md", diff: "diff", nginx: "conf", env: "env",
  };
  if (l === "dockerfile") return "Dockerfile";
  return `${t("codice")}.${ext[l] ?? "txt"}`;
}

// ── Files and folders in a reply (src-tauri/src/chatpaths.rs) ────────────────
// Only those that exist stay links: Rust resolves them (absolute, "~\…", or
// relative to the chat's folder, with ":line"); a missing one is greyed.

/** What Rust said about a path, and when (a missing one is asked again later). */
const pathSeen = new Map<string, { info: PathInfo; at: number }>();

async function checkPaths(root: HTMLElement) {
  // Rendered first, checked right after (the bubble is in the page by then).
  await Promise.resolve();
  const els = Array.from(root.querySelectorAll<HTMLElement>(".md-path[data-path]"));
  if (!els.length) return;
  const now = Date.now();
  // A relative path means something else in another conversation's folder.
  const base = State.chat.folder;
  const key = (p: string) => `${base ?? ""}|${p}`;
  const want = [...new Set(els.map((e) => e.dataset.path ?? ""))].filter((p) => {
    const seen = pathSeen.get(key(p));
    return p && (!seen || (seen.info.kind === "missing" && now - seen.at > 10_000));
  });
  if (want.length) {
    const infos = await Bridge.pathsInfo(want, base).catch(() => null);
    for (const i of infos ?? []) pathSeen.set(key(i.path), { info: i, at: now });
  }
  for (const e of els) {
    const info = pathSeen.get(key(e.dataset.path ?? ""))?.info;
    if (!info) continue;
    // A bare relative path that is not there: back to plain text (markdown.ts).
    // So is a missing one with spaces: words of the sentence taken for its names.
    if (info.kind === "missing" && (e.dataset.bare || (/\s/.test(e.dataset.path ?? "") && e.tagName !== "CODE"))) {
      e.classList.remove("md-path");
      delete e.dataset.path;
      e.removeAttribute("title");
      continue;
    }
    e.dataset.kind = info.kind;
    e.dataset.resolved = info.resolved;
    e.classList.toggle("md-missing", info.kind === "missing");
    e.classList.toggle("md-dir", info.kind === "dir");
    e.title = info.kind === "missing" ? t("Non c'è più: {p}", { p: info.resolved })
      : info.kind === "dir" ? t("Cartella: {p} · clic per aprirla, tasto destro per altro", { p: info.resolved })
      : t("{p} · clic per vederlo, tasto destro per altro", { p: info.resolved });
  }
}

/** Files the Anteprima beside the chat draws (preview.rs). */
const PREVIEWABLE = /\.(md|txt|ts|tsx|js|jsx|mjs|json|html?|css|csv|pdf|png|jpe?g|gif|webp|svg|toml|ya?ml|xml|log|ps1|bat|cmd|sh|cs|java|go|c|h|cpp|hpp|sql|ini|cfg|vue|svelte|php|rb|rs|py|lock|env)$/i;

export function canPreview(path: string): boolean {
  return PREVIEWABLE.test(path.replace(/(:\d+){1,2}$/, ""));
}

const pathFail = (e: unknown) => console.warn(String(e));

/** A path's action from the right-click menu (island.ts contextItems). */
export function chatPathAction(path: string, action: "open" | "reveal" | "download" | "preview") {
  if (action === "preview") {
    void Bridge.previewOpen(path.replace(/(:\d+){1,2}$/, "")).catch(() => void Bridge.pathAction(path, "open").catch(pathFail));
    return;
  }
  void Bridge.pathAction(path, action).catch(pathFail);
}

/**
 * Clic on a path: a folder opens in Explorer; a file in the Anteprima when it
 * can draw it (and the Anteprima is on), else in its program. Ctrl+clic: its program.
 */
export function openChatPath(path: string, el: HTMLElement | null, direct = false) {
  if (el?.classList.contains("md-missing")) return;
  const target = el?.dataset.resolved || path;
  if (el?.dataset.kind === "dir" || direct || State.settings.chatPreview === false || !canPreview(target)) {
    // The path as found (a relative one, in the chat's folders: chatpaths.rs).
    chatPathAction(target, "open");
    return;
  }
  chatPathAction(target, "preview");
}

/**
 * The coloured chip showing what the question is about (a dropped file, a
 * window: then a small picture of it, and ✕ takes it away).
 */
function contextChip(label: string, thumb?: string, remove?: () => void, removeTitle = t("Togli la finestra")): HTMLElement {
  const lead = thumb ? h("img", { class: "chip-thumb", src: thumb, alt: "" }) : h("i", { class: "chip-dot" });
  const chip = h("div", { class: "chip" }, lead, h("span", { text: label }));
  if (remove) chip.append(h("button", { class: "chip-del", title: removeTitle, text: "✕", onclick: remove }));
  frameFor(chip, () => chip.classList.add("settled"));
  return chip;
}

/** An attachment in the field: its icon and name (the path on hover), ✕ takes it away. */
function attachChip(icon: string, label: string, title: string, removeTitle: string, remove: () => void): HTMLElement {
  return h("span", { class: "attach-chip", title },
    h("span", { class: "attach-icon", text: icon }),
    h("span", { class: "attach-name", text: label }),
    h("button", { class: "attach-del", title: removeTitle, text: "✕", onclick: remove }));
}

/** "Google Chrome — Titolo della pagina", shortened: the chip has one line. */
export function windowLabel(w: { appName: string; title: string }): string {
  const title = w.title.length > 60 ? `${w.title.slice(0, 59)}…` : w.title;
  if (!w.appName) return title || t("Finestra");
  return title && title !== w.appName ? `${w.appName} — ${title}` : w.appName;
}

/** The user's skills (skills.rs), for the «/commands»; read again at most every 5 s. */
let skillCache: Skill[] = [];
let skillsRead = 0;
/** Claude Code's slash commands (its `init` line), for the «/» menu with Claude Code. */
let claudeCommands: string[] = [];
let claudeRead = 0;

/** A command typed after "/" in the field (the menu over it lists them). */
interface Slash {
  name: string;
  hint: string;
  /** Takes the words after it («/ricorda il cliente Rossi paga a 60 giorni»). */
  arg?: boolean;
  run(arg: string): void;
}

/** "{{cliente}}" in a saved prompt: a field to fill, Tab goes to the next one. */
const PLACEHOLDER = /\{\{[^{}\n]{1,40}\}\}/;

/** Selects the next {{…}} after the cursor (or the first). False when there is none. */
function selectPlaceholder(input: HTMLTextAreaElement, from = input.selectionEnd): boolean {
  const re = new RegExp(PLACEHOLDER.source, "g");
  const all = [...input.value.matchAll(re)];
  if (!all.length) return false;
  const next = all.find((m) => (m.index ?? 0) >= from) ?? all[0];
  const start = next.index ?? 0;
  input.focus();
  input.setSelectionRange(start, start + next[0].length);
  return true;
}

/** "Backup giornaliero" → "backup-giornaliero": a quick action as a command. */
function slug(name: string): string {
  return name.toLowerCase().normalize("NFD").replace(/[̀-ͯ]/g, "").replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
}

export function buildPrompt(
  onHeightChange: () => void,
  actions: {
    /** The island on a view (opens it if shut). */
    setView(v: "prompt"): void;
    runAction(a: QuickAction): void;
    decide(d: "allow" | "deny" | "always" | "job"): void;
    answerQuestions(answers: Record<string, string>): void;
    popOut(key: string): void;
    dockBack(key: string): void;
  },
): ViewHost {
  const chipRow = h("div", { class: "chip-row" });
  // The engine and model, under the field: a click picks another one.
  const engineBtn = h("button", { class: "engine-pick", title: t("Cambia motore della chat") }) as HTMLButtonElement;
  const folderBtn = h("button", { class: "engine-pick folder-pick" }) as HTMLButtonElement;
  /** Each project's git branch, as last read, and what that read was for. */
  const branches = new Map<string, string>();
  let branchRead = "";
  /** The project's open pull request and its checks (gh), as Claude Desktop shows them; read at most every 60 s. */
  type PullRequest = { number: number; title: string; url: string; state: string; passed: number; pending: number; failed: string[] };
  const prs = new Map<string, { pr: PullRequest | null; at: number }>();
  const prBtn = h("button", { class: "engine-pick pr-pick" }) as HTMLButtonElement;
  prBtn.style.display = "none";
  prBtn.addEventListener("click", () => {
    const folder = State.chat.folder;
    const pr = folder ? prs.get(folder)?.pr : null;
    if (!pr) return;
    if (engineMenu.style.display !== "none") {
      engineMenu.style.display = "none";
      return;
    }
    clear(engineMenu);
    engineMenu.append(h("div", { class: "engine-head", text: `#${pr.number} ${pr.title}` }));
    engineMenu.append(h("button", { class: "engine-item", text: t("Apri la pull request"), onclick: () => { engineMenu.style.display = "none"; void Bridge.openUrl(pr.url); } }));
    if (pr.failed.length) {
      engineMenu.append(h("button", {
        class: "engine-item", text: t("Correggi i controlli che non passano"),
        onclick: () => {
          engineMenu.style.display = "none";
          const ask = t("I controlli della pull request #{n} non passano: {names}. Leggi i log con `gh pr checks {n}` e `gh run view --log-failed`, trova la causa e correggi.", { n: pr.number, names: pr.failed.join(", ") });
          if (State.chat.sending) State.chat.queue.push(ask);
          else void submit(ask, State.chat);
          State.notify();
        },
      }));
    }
    engineMenu.append(h("div", { class: "engine-note", text: t("Controlli: {ok} riusciti, {ko} non riusciti, {wait} in corso. Letti con gh ogni minuto al massimo.", { ok: pr.passed, ko: pr.failed.length, wait: pr.pending }) }));
    engineMenu.style.display = "";
  });
  const engineMenu = h("div", { class: "engine-menu" });
  engineMenu.style.display = "none";
  // Open, the tips over the field go (they would cover it); closed, they come back.
  new MutationObserver(() => refreshTips(true)).observe(engineMenu, { attributes: true, attributeFilter: ["style"] });
  // The sidebar's button (as in the desktop chat apps): the conversations on the left, shown or hidden.
  const sideBtn = h("button", { class: "history-btn side-btn", title: t("Mostra o nascondi le conversazioni (Ctrl+B)") }, svg(ICONS.sidebar, 14, { stroke: 1.8 })) as HTMLButtonElement;
  // The conversation's title, as the history knows it (its first question until then).
  const titleEl = h("span", { class: "chat-title" });
  const headCrumb = h("button", { class: "chat-crumb", title: t("Scegli la cartella del progetto per questa chat"), onclick: () => void toggleFolderMenu() }) as HTMLButtonElement;
  headCrumb.style.display = "none";
  // Overflow menu for secondary chat actions (keeps .chat-head uncluttered).
  const moreMenu = h("div", { class: "chat-more-menu" });
  moreMenu.style.display = "none";
  const closeMoreMenu = () => {
    moreMenu.style.display = "none";
    moreBtn.classList.remove("menu-open");
  };
  const moreBtn = h("button", { class: "history-btn chat-more-btn", title: t("Altre azioni") }, svg(ICONS.ellipsis, 14)) as HTMLButtonElement;
  moreBtn.addEventListener("click", (e) => {
    e.stopPropagation();
    const open = moreMenu.style.display === "none";
    moreMenu.style.display = open ? "" : "none";
    moreBtn.classList.toggle("menu-open", open);
  });
  // «Esporta»: the conversation as a Markdown file in the Vassoio.
  const exportBtn = h("button", { class: "chat-more-item", title: t("Esporta la conversazione in Markdown (nel Vassoio)") }, svg(ICONS.lineExport, 13, { stroke: 1.8 }), h("span", { text: t("Esporta Markdown") })) as HTMLButtonElement;
  // "Automatica" (Modalità terminale): this conversation goes on without
  // Consenti / Nega — Claude Code's auto mode, everything for opencode.
  const autoBtn = h("button", { class: "auto-btn" }, svg(ICONS.bolt, 12), h("span", { text: t("Automatica") })) as HTMLButtonElement;
  const teamBtn = h("button", { class: "auto-btn team-btn" }, svg(ICONS.team, 12), h("span", { text: t("+ Motore") })) as HTMLButtonElement;
  // With more engines: what is written goes to the one on screen, or to all of them.
  const allBtn = h("button", { class: "auto-btn all-btn", text: t("A tutti") }) as HTMLButtonElement;
  allBtn.style.display = "none";
  let toAll = false;
  // Accesso remoto (remote.ts): with a connection open, 🔌 links this chat to that PC.
  const remoteBtn = h("button", { class: "auto-btn remote-btn" }, h("span", { text: "🔌" }), h("span", { class: "remote-name" })) as HTMLButtonElement;
  tip(remoteBtn, t("Accesso remoto"));
  // «Anteprima» (src/preview/): files and pages of the chat's work, in their window.
  const previewBtn = h("button", { class: "history-btn head-end", title: t("Anteprima: file e pagine web accanto alla chat") }, svg(ICONS.preview, 13, { stroke: 1.8 })) as HTMLButtonElement;
  // Opens the Anteprima, and closes it when it is open in the island.
  previewBtn.addEventListener("click", () => void (State.previewOpen ? Bridge.previewHide() : Bridge.previewShow()));
  // «Continua in Claude Desktop» (desktop.rs): the Claude Code session goes on in the app.
  const desktopBtn = h("button", { class: "chat-more-item desktop-btn" }, svg(ICONS.lineOut, 13, { stroke: 1.8 }), h("span", { text: t("Continua in Claude Desktop") })) as HTMLButtonElement;
  // «Apri in una finestra» / «Rimetti nell'isola» (popout.ts): the chat as a window of its own and back.
  const popBtn = h("button", { class: "chat-more-item pop-btn" }) as HTMLButtonElement;
  // Named from the start: sync() renames them, but only while the chat is on screen.
  tip(desktopBtn, t("Continua in Claude Desktop, con tutta la conversazione"));
  tip(popBtn, t("Apri la chat in una finestra"));
  tip(folderBtn, t("Scegli la cartella del progetto per questa chat"));
  let popShown: boolean | null = null;
  popBtn.addEventListener("click", () => {
    closeMoreMenu();
    if (isPopped("chat")) actions.dockBack("chat");
    else actions.popOut("chat");
  });
  // «Terminale» (terminal.rs): the user's own PowerShell in the project, as Claude Desktop has one beside the chat.
  const termBtn = h("button", { class: "history-btn", title: t("Terminale: un PowerShell tuo nella cartella del progetto") }, svg(ICONS.lineTerminal, 13, { stroke: 1.8 })) as HTMLButtonElement;
  // xterm.js draws the conversation's terminal here (chat-terminal.ts).
  const termBox = h("div", { class: "chat-term-box" });
  // More terminals in the same panel, each a tab (22 Nov 2026): PowerShell, Command Prompt, WSL.
  const termTabs = h("div", { class: "chat-term-tabs" });
  const termAdd = h("button", { class: "chat-term-add", title: t("Nuovo terminale"), text: "+" }) as HTMLButtonElement;
  const termMenu = h("div", { class: "chat-term-menu" });
  termMenu.style.display = "none";
  // Ctrl+F in the terminal (or 🔍): a field that looks through what it printed.
  const termFind = h("input", { class: "chat-term-find", placeholder: t("Cerca nel terminale") }) as HTMLInputElement;
  termFind.style.display = "none";
  const termFindBtn = h("button", { class: "chat-queued-btn chat-term-find-btn", title: t("Cerca nel terminale (Ctrl+F)") }, svg(ICONS.search, 11)) as HTMLButtonElement;
  const termRow = h("div", { class: "chat-term" },
    h("div", { class: "chat-term-head" }, termTabs, termAdd, h("span", { class: "chat-term-gap" }), termFind, termFindBtn,
      h("button", { class: "chat-queued-btn", text: t("Riavvia"), title: t("Chiude questo terminale (anche un comando bloccato) e ne apre un altro uguale"), onclick: () => void restartTerminal() }),
      h("button", { class: "chat-queued-btn", text: "✕", title: t("Chiudi tutti i terminali"), onclick: () => closeAllTerminals() })),
    termMenu,
    termBox);
  termRow.style.display = "none";
  // Out of the view (in the Anteprima's panel): taken home before its window goes (popout.ts rescue).
  termRow.dataset.followsView = "";
  /** The terminals of each conversation (chat-terminal.ts), with what they printed, and the one in front. */
  // The Anteprima shows the tabs of the conversation on screen (preview.rs set_scope).
  void Bridge.previewScope(State.chatSid);
  const terms = new Map<string, { list: ChatTerm[]; on: number }>();
  /** The terminal in front in the conversation `sid`. */
  const activeTerm = (sid = State.chat.sid): ChatTerm | undefined => {
    const set = terms.get(sid);
    return set?.list[set.on];
  };
  /** The shells offered (terminal.rs shells), asked once. */
  let shells: [string, string][] = [];
  /** Output of a terminal that arrived before its id came back from terminal_open. */
  const early = new Map<number, string>();
  // «Cosa so fare»: the panel of what the chat can do (also /aiuto).
  const helpBtn = h("button", { class: "chat-more-item" }, h("span", { class: "chat-more-glyph", text: "?" }), h("span", { text: t("Cosa so fare") })) as HTMLButtonElement;
  tip(helpBtn, t("Cosa so fare: esempi da mettere nel campo (anche /aiuto)"));
  helpBtn.addEventListener("click", () => {
    closeMoreMenu();
    toggleHelp();
  });
  moreMenu.append(desktopBtn, exportBtn, popBtn, helpBtn);
  // The open conversations as tabs over the chat (Edoardo, 24 Nov 2026: «aprire le chat come
  // schede/tab invece di singola»): drawn by renderTabs, the same ones as «Aperte» in the sidebar.
  const tabsRow = h("div", { class: "chat-tabs", role: "tablist" });
  // In the chat panel's tab (island/dock.ts) only the chat's icon moves the panel (Edoardo,
  // 24 Nov 2026: «le tab non me lo devono permettere di trascinare»): a press on the tabs
  // never reaches the panel's tab, which starts its drag on it.
  for (const ev of ["pointerdown", "mousedown", "touchstart", "dragstart"]) {
    tabsRow.addEventListener(ev, (e) => {
      if (!tabsRow.classList.contains("in-dock")) return;
      e.stopPropagation();
      if (ev === "dragstart") e.preventDefault();
    });
  }
  // The wheel over the tabs scrolls them sideways (the row has no bar).
  tabsRow.addEventListener("wheel", (e) => {
    if (!e.deltaY || tabsRow.scrollWidth <= tabsRow.clientWidth) return;
    e.preventDefault();
    tabsRow.scrollLeft += e.deltaY;
  }, { passive: false });
  // «Documenti»: the files this conversation made or named, in a panel beside it (chat-docs.ts).
  const docsBtn = h("button", { class: "history-btn", title: t("Documenti: i file creati o nominati in questa conversazione") }, svg(ICONS.doc, 13, { stroke: 1.8 })) as HTMLButtonElement;
  const docs = docsPanel();
  // Their panel has gone (island/dock.ts): back where they belong, hidden if closed.
  termRow.addEventListener("dock-left", () => placeTerminal());
  docs.el.addEventListener("dock-left", () => placeDocs());
  const head = h("div", { class: "chat-head" }, sideBtn, titleEl, headCrumb, chipRow, previewBtn, termBtn, docsBtn, moreBtn, moreMenu);
  const log = h("div", { class: "chat-log" });
  // The reply flowing in: its new words fade in, the log glides to them (chat-flow.ts).
  const flowIn = new FreshText();
  const glide = new Glide(log);
  // The map of a long conversation, on the right of the messages (chat-map.ts).
  const convMap = chatMap(log);
  // Ctrl+F: a field over the messages (chat-find.ts).
  const finder = chatFind(log);
  // A permission this chat asks for (hooks.ts handleChatPermission): right in the
  // conversation, under its last step, instead of a card taking the island away
  // from the chat (asked by Edoardo on 27 Oct 2026).
  const askWhat = h("code", { class: "chat-ask-what" });
  const askRisk = h("div", { class: "risk-hint" });
  const askAlways = h("div", { class: "chat-ask-always" });
  const askRow = h("div", { class: "chat-ask-row" });
  const askTitle = h("div", { class: "chat-ask-title" });
  // Claude Code's questions (AskUserQuestion): the question, its options, «Altro…».
  const askQ = h("div", { class: "chat-ask-q" });
  const askOpts = h("div", { class: "chat-ask-options" });
  // Its plan (ExitPlanMode), to read before «Procedi».
  const askPlan = h("div", { class: "chat-ask-plan" });
  // A change to a file asked about: its lines removed and added (core/md-diff.ts).
  const askDiff = h("div", { class: "chat-ask-diff" });
  const askEl = h("div", { class: "chat-ask" }, askTitle, askQ, askOpts, askPlan, askWhat, askDiff, askRisk, askAlways, askRow);
  let askKey = "";
  // Which question of the request is on screen, and the answers so far.
  let qFor = "";
  let qIndex = 0;
  let qAnswers: Record<string, string> = {};
  function showOnly(...shown: HTMLElement[]) {
    for (const el of [askQ, askOpts, askPlan, askWhat, askDiff, askRisk, askAlways]) el.style.display = shown.includes(el) ? "" : "none";
  }
  /** One question at a time, as Claude Desktop shows them: a click answers, several with «Avanti». */
  function fillQuestion(req: NonNullable<typeof State.pendingApproval>, all: AskQuestion[]) {
    if (qFor !== req.requestId) {
      qFor = req.requestId;
      qIndex = 0;
      qAnswers = {};
    }
    const q = all[qIndex];
    if (!q) return;
    askEl.classList.add("is-question");
    showOnly(askQ, askOpts);
    askTitle.textContent = all.length > 1
      ? t("La chat ha {n} domande · {i} di {n}", { n: all.length, i: qIndex + 1 })
      : t("La chat ha una domanda");
    askQ.textContent = q.question;
    const last = qIndex + 1 >= all.length;
    const next = (value: string) => {
      qAnswers[q.question] = value;
      if (!last) {
        qIndex += 1;
        fillQuestion(req, all);
        toBottom();
        return;
      }
      actions.answerQuestions(qAnswers);
    };
    const picked = new Set<string>();
    const go = h("button", { class: "btn primary", text: last ? t("Invia") : t("Avanti") }) as HTMLButtonElement;
    go.disabled = true;
    go.addEventListener("click", () => {
      if (picked.size) next(q.options.map((o) => o.label).filter((l) => picked.has(l)).join(", "));
    });
    askOpts.replaceChildren(...q.options.map((o) => {
      const b = h("button", { class: "chat-ask-opt" },
        h("span", { class: "chat-ask-opt-label", text: o.label }),
        o.description ? h("span", { class: "chat-ask-opt-desc", text: o.description }) : "") as HTMLButtonElement;
      b.addEventListener("click", () => {
        if (!q.multiSelect) return next(o.label);
        if (picked.has(o.label)) picked.delete(o.label);
        else picked.add(o.label);
        b.classList.toggle("on", picked.has(o.label));
        go.disabled = picked.size === 0;
      });
      return b;
    }));
    // Anything the options cannot say: written here, sent as the answer.
    const other = h("input", { class: "ask-other", type: "text", placeholder: t("Altro… scrivi la risposta e premi Invio") }) as HTMLInputElement;
    other.addEventListener("keydown", (e) => {
      e.stopPropagation();
      if (e.key !== "Enter") return;
      e.preventDefault();
      const text = other.value.trim();
      if (text) next(text);
    });
    askOpts.append(other);
    const skip = h("button", { class: "btn secondary", title: t("Claude continua senza queste scelte e, se serve, chiede nel testo") },
      h("span", { text: t("Non ora") }));
    skip.addEventListener("click", () => actions.decide("deny"));
    askRow.replaceChildren(skip);
    if (q.multiSelect) askRow.append(go);
  }
  function fillAsk(req: NonNullable<typeof State.pendingApproval>) {
    const all = req.questions ?? [];
    if (all.length) return fillQuestion(req, all);
    askEl.classList.remove("is-question");
    askTitle.textContent = req.plan ? t("Il piano è pronto") : t("La chat chiede il permesso");
    askPlan.textContent = req.plan ?? "";
    showOnly(...(req.plan ? [askPlan] : [askWhat]), askRisk, askAlways);
    if (req.plan) {
      const keep = h("button", { class: "btn secondary", onclick: () => actions.decide("deny") }, h("span", { text: t("Continua a pianificare") }));
      const go = h("button", { class: "btn primary", onclick: () => actions.decide("allow") }, h("span", { text: t("Procedi") }));
      askRisk.style.display = "none";
      askAlways.style.display = "none";
      askRow.replaceChildren(keep, go);
      return;
    }
    askWhat.textContent = req.command || req.tool || "…";
    const change = req.change ? editCard(req.change, MD_HOOKS.openPath) : null;
    askDiff.replaceChildren(...(change ? [change] : []));
    askDiff.style.display = change ? "" : "none";
    const risks = req.risks ?? [];
    askRisk.textContent = risks.map((r) => `⚠ ${r}`).join("\n");
    askRisk.style.display = risks.length ? "" : "none";
    askAlways.textContent = req.always ? t("Sempre: {rule}", { rule: req.always }) : "";
    askAlways.style.display = req.always ? "" : "none";
    const b = (label: string, kind: string, d: "allow" | "deny" | "always" | "job") =>
      h("button", { class: `btn ${kind}`, onclick: () => actions.decide(d) }, h("span", { text: label }));
    askRow.replaceChildren(b(t("Nega"), "secondary", "deny"));
    if (req.always) {
      const always = b(t("Sempre"), "secondary", "always");
      always.title = t("Consenti e non chiedere più per quanto scritto sopra");
      askRow.append(always);
    }
    // «Per tutto il lavoro» (permits.rs JOBS, 1 Dec 2026): this request of the chat goes on by itself until it is done.
    // Never for a password or files into a page: those ask every time (permits.rs job_excluded).
    if (req.source === "chat" && req.sessionId && !/preview_(login|upload)$/.test(req.tool ?? "")) {
      const job = b(t("Per tutto il lavoro"), "secondary", "job");
      job.title = t("Consenti questa e le prossime richieste finché la chat non ha finito questo lavoro (mai acquisti, invii o eliminazioni nei programmi, password)");
      askRow.append(job);
    }
    askRow.append(b(t("Consenti"), "primary", "allow"));
  }
  /** A question of a site in the Anteprima (or another card with buttons) while the chat is open. */
  function fillCard(m: NonNullable<ReturnType<typeof chatCard>>) {
    askEl.classList.remove("is-question");
    askTitle.textContent = m.title;
    askPlan.textContent = m.text;
    showOnly(askPlan);
    const [first, ...rest] = m.buttons;
    const b = (label: string, kind: string) =>
      h("button", { class: `btn ${kind}`, onclick: () => answerChatCard(m.id, label) }, h("span", { text: label }));
    askRow.replaceChildren(...rest.map((x) => b(x, "secondary")), ...(first ? [b(first, "primary")] : []));
  }
  /** Antigravity's plan (a turn in «Piano»): «Procedi» leaves the mode and asks it to carry it out. */
  function fillAgyPlan(c: ChatSessionState) {
    askEl.classList.remove("is-question");
    askTitle.textContent = t("Il piano è pronto");
    askPlan.textContent = c.plan ?? "";
    showOnly(askPlan);
    const keep = h("button", { class: "btn secondary", onclick: () => {
      c.plan = null;
      Sound.play("blip");
      State.notify();
      input.focus();
    } }, h("span", { text: t("Continua a pianificare") }));
    const go = h("button", { class: "btn primary", onclick: () => {
      c.plan = null;
      c.mode = "";
      Sound.play("blip");
      void submit(t("Procedi con il piano."), c);
    } }, h("span", { text: t("Procedi") }));
    askRow.replaceChildren(keep, go);
  }
  // Scrolled up to read: new text does not pull the view down; ↓ goes back.
  let stick = true;
  // Where the log was at its last scroll, to tell going up from growing.
  let lastTop = 0;
  // The conversation the log shows: redrawn, it keeps its place (keepPlace).
  let drawnSid = "";
  const jumpBtn = h("button", { class: "chat-jump", title: t("Vai in fondo") }, svg(ICONS.lineDown, 13, { stroke: 1.8 })) as HTMLButtonElement;
  jumpBtn.style.display = "none";
  // A reply arriving (OpenAI-compatible engines stream it, openai.rs).
  let streamEl: HTMLElement | null = null;
  // Grows with the text up to a few lines, then scrolls (fit()).
  // Enter sends, Shift+Enter starts a new line.
  const input = h("textarea", {
    class: "chat-input",
    rows: "1",
    placeholder: t("Chiedimi qualsiasi cosa…"),
    spellcheck: "false",
  }) as HTMLTextAreaElement;
  input.value = loadDraft();
  function fit() {
    input.style.height = "auto";
    input.style.height = `${Math.min(input.scrollHeight, 160)}px`;
  }
  const send = h("button", { class: "send-btn", title: t("Invia") }, planeIcon(14));
  const fresh = h("button", { class: "new-chat-btn", title: t("Nuova chat (Ctrl+N)") }, svg(ICONS.plus, 12), h("span", { text: t("Nuova chat") }));
  // 🎤: dictation — the service of Telegram's «Vocali» if one is chosen, else Windows' own (Win+H).
  const micIcon = () => svg(ICONS.mic, 15, { stroke: 1.8 });
  const mic = h("button", { class: "mic-btn", title: t("Detta (clic per iniziare e per finire)") }, micIcon()) as HTMLButtonElement;
  // What goes with the next question (📎, Ctrl+V, a drop, @): in the field, over the text.
  const attachRow = h("div", { class: "chat-attach" });
  const field = h("div", { class: "chat-field" }, attachRow, input);
  // 📎: files or folders, from Windows' dialog.
  const clip = h("button", { class: "mic-btn clip-btn", title: t("Allega file o cartelle") }, clipIcon(15)) as HTMLButtonElement;
  // Two rows: the text on the whole width, under it what goes with the message.
  const contextPct = h("span", { class: "ctx-pct" });
  const contextMeter = h("span", { class: "ctx-meter" }, h("span", { class: "ctx-ring" }), contextPct);
  // The conversation so far: time at work; tokens on hover.
  const convTotals = h("span", { class: "ctx-totals" });
  // A click on the ring: what fills the context, part by part (Claude Code's own
  // count, an estimate for the engines EasyIsland talks to), and «Compatta ora».
  const ctxPanel = h("div", { class: "ctx-panel" });
  ctxPanel.style.display = "none";
  let ctxUsage: ContextUsage | null = null;
  let ctxLoading = false;
  let ctxAsked = 0;
  let ctxWasSending = false;
  let ctxSid = "";
  const CTX_NAMES: Record<string, string> = {
    messages: t("Messaggi"),
    system_tools: t("Strumenti di sistema"),
    mcp_tools: t("Strumenti MCP"),
    system_prompt: t("Prompt di sistema"),
    skills: t("Skill"),
    mcp_instructions: t("Istruzioni dei server MCP"),
    memory_files: t("File di memoria"),
    custom_agents: t("Agenti"),
  };
  const CTX_COLORS = ["#4f8ff7", "#e8743b", "#19a979", "#e0a526", "#9c6ade", "#d95f9a", "#8a8f98", "#5fb3c4"];
  const kTok = (n: number) => n >= 1_000_000 ? `${(n / 1_000_000).toLocaleString(locale(), { maximumFractionDigits: 1 })}M` : n >= 1000 ? `${(n / 1000).toLocaleString(locale(), { maximumFractionDigits: 1 })}k` : String(n);
  function closeCtxPanel(): void {
    ctxPanel.style.display = "none";
  }
  function loadCtxUsage(): void {
    const c = State.chat;
    const ask = ++ctxAsked;
    ctxLoading = true;
    drawCtxPanel();
    void Promise.resolve(Bridge.chatContextUsage(c.sid, engineOf(c))).catch(() => null).then((u) => {
      if (ask !== ctxAsked) return;
      ctxUsage = u ?? null;
      ctxLoading = false;
      drawCtxPanel();
    });
  }
  /** As tall as the room above the field, inside what clips the chat (the small island). */
  function fitCtxPanel(): void {
    let box: HTMLElement | null = composer.parentElement;
    while (box && getComputedStyle(box).overflow === "visible") box = box.parentElement;
    const top = box ? box.getBoundingClientRect().top : 0;
    const room = composer.getBoundingClientRect().top - top - 12;
    ctxPanel.style.maxHeight = `${Math.max(140, Math.min(420, room))}px`;
  }
  function drawCtxPanel(): void {
    if (ctxPanel.style.display === "none") return;
    const c = State.chat;
    const [ringUsed, ringSize] = c.context ?? [0, 0];
    const u = ctxUsage;
    const used = u?.used || ringUsed;
    const win = u && !u.estimated ? u.window : ringSize;
    // As Claude Desktop: the share of where it compacts by itself, when that comes first.
    const of = u?.compactAt && (!win || u.compactAt < win) ? u.compactAt : win;
    const share = of ? Math.min(100, (used / of) * 100) : 0;
    const pct = (n: number) => `${(of ? (n / of) * 100 : 0).toLocaleString(locale(), { maximumFractionDigits: 1 })}%`;
    const parts = (u?.parts ?? []).filter((p) => p.kind === "used" && p.tokens > 0).sort((a, b) => b.tokens - a.tokens);
    const deferred = (u?.parts ?? []).filter((p) => p.kind === "deferred").reduce((a, p) => a + p.tokens, 0);
    const color = (i: number) => CTX_COLORS[i % CTX_COLORS.length];
    const bar = h("div", { class: "ctx-panel-bar" });
    if (parts.length && of) {
      parts.forEach((p, i) => bar.append(h("span", { style: `width:${Math.max(0.6, (p.tokens / of) * 100)}%;background:${color(i)}` })));
    } else if (of) {
      bar.append(h("span", { style: `width:${share}%;background:${CTX_COLORS[0]}` }));
    }
    const rows = parts.map((p, i) => h(
      "div",
      { class: "ctx-panel-row" },
      h("span", { class: "ctx-panel-dot", style: `background:${color(i)}` }),
      h("span", { class: "ctx-panel-name", text: CTX_NAMES[p.id] ?? p.name ?? p.id }),
      h("span", { class: "ctx-panel-num ctx-panel-tok", text: kTok(p.tokens) }),
      ...(of ? [h("span", { class: "ctx-panel-num ctx-panel-pct", text: pct(p.tokens) })] : []),
    ));
    const notes: string[] = [];
    if (ctxLoading && !u) notes.push(t("Chiedo al motore cosa occupa il contesto…"));
    else if (!u && engineOf(c) === "subscription") notes.push(t("La suddivisione arriva con il prossimo messaggio: Claude Code non è aperto per questa conversazione."));
    else if (!u) notes.push(t("Questo motore dice solo il totale, non come si divide."));
    if (u?.estimated) notes.push(t("Stima di EasyIsland dai caratteri dell'ultima richiesta: il servizio non dice come si divide il conto."));
    if (u?.compactAt && !u.estimated) notes.push(t("Si compatta da solo a {n} token (finestra del modello: {w}).", { n: kTok(u.compactAt), w: kTok(u.window) }));
    if (deferred) notes.push(t("Strumenti caricati solo quando servono: {n} token, fuori dal conto finché non li usa.", { n: kTok(deferred) }));
    const compact = h("button", { class: "ctx-panel-act", text: t("Compatta ora"), title: t("Riassume la conversazione per alleggerire il contesto (come /compatta)") }) as HTMLButtonElement;
    compact.disabled = !c.history.length;
    compact.addEventListener("click", () => {
      closeCtxPanel();
      flash("");
      if (c.sending) c.queue.push("/compatta");
      else void submit("/compatta", c);
    });
    ctxPanel.replaceChildren(
      h("div", { class: "ctx-panel-title", text: t("Contesto") }),
      h(
        "div",
        { class: "ctx-panel-head" },
        h("b", { text: of ? t("Utilizzo pari a {p}%", { p: Math.round(share) }) : t("Circa {n} token", { n: kTok(used) }) }),
        ...(of ? [h("span", { class: "ctx-panel-num", text: `${kTok(used)} / ${kTok(of)}` })] : []),
      ),
      ...(of ? [bar] : []),
      ...(rows.length ? [h("div", { class: "ctx-panel-rows" }, ...rows)] : []),
      ...notes.map((n) => h("p", { class: "ctx-panel-note", text: n })),
      h("div", { class: "ctx-panel-foot" }, compact),
    );
    fitCtxPanel();
  }
  contextMeter.addEventListener("click", (e) => {
    e.stopPropagation();
    if (ctxPanel.style.display !== "none") {
      closeCtxPanel();
      return;
    }
    engineMenu.style.display = "none";
    ctxPanel.style.display = "";
    ctxSid = State.chat.sid;
    ctxUsage = null;
    loadCtxUsage();
  });
  function drawTotals(): void {
    const answers = State.chat.history.filter((m) => m.role === "assistant" && (m.usage || m.ms));
    convTotals.style.display = answers.length ? "" : "none";
    if (!answers.length) return;
    const sum = (f: (m: ChatMessage) => number) => answers.reduce((a, m) => a + f(m), 0);
    const read = sum((m) => m.usage?.read ?? 0);
    const out = sum((m) => m.usage?.out ?? 0);
    const ms = sum((m) => m.ms ?? 0);
    const mins = ms / 60_000;
    const time = mins >= 1 ? t("{n} min", { n: Math.round(mins) }) : t("{n} s", { n: Math.max(1, Math.round(ms / 1000)) });
    const text = time;
    if (convTotals.textContent !== text) convTotals.textContent = text;
    const big = (n: number) => n.toLocaleString(locale());
    const lines = [
      t("Risposte in questa conversazione: {n}", { n: answers.length }),
      t("Tempo di lavoro del motore: {t}", { t: time }),
    ];
    if (read || out) lines.push(t("Token letti {r}, scritti {o}", { r: big(read), o: big(out) }));
    convTotals.title = lines.join("\n");
  }
  const slashQuickBtn = h("button", { class: "auto-btn tool-quick", text: "/", title: t("Comandi (/)") }) as HTMLButtonElement;
  slashQuickBtn.addEventListener("click", () => {
    // What is already written waits aside: it comes back after the command
    // (or with Esc), never glued behind a «/» (review of 16 Nov 2026).
    if (!input.value.startsWith("/")) {
      slashStash = input.value.trim() ? input.value : null;
      setInput("/");
    }
    slashSel = 0;
    updateSlash();
    input.focus();
  });
  const atQuickBtn = h("button", { class: "auto-btn tool-quick", text: "@", title: t("Allega contesto (@)") }) as HTMLButtonElement;
  atQuickBtn.addEventListener("click", () => {
    const cur = input.value;
    if (!/(?:^|\s)@\S*$/.test(cur)) setInput(`${cur}${cur && !/\s$/.test(cur) ? " " : ""}@`);
    slashSel = 0;
    updateSlash();
    input.focus();
  });
  const ctxBar = h(
    "div",
    { class: "chat-ctx-bar" },
    h("div", { class: "chat-ctx-left" }, folderBtn, prBtn, engineBtn, autoBtn, teamBtn),
    h("div", { class: "chat-ctx-right" }, convTotals, contextMeter),
  );
  const tools = h("div", { class: "chat-tools" }, slashQuickBtn, atQuickBtn, fresh, remoteBtn, allBtn, clip, mic, send);
  const bar = h("div", { class: "chat-bar" }, h("div", { class: "chat-glow" }), field, tools);
  const composer = h("div", { class: "chat-composer" }, ctxBar, bar, engineMenu, ctxPanel);
  // "/" in the field: the commands, over the field.
  const slashMenu = h("div", { class: "slash-menu" });
  slashMenu.style.display = "none";
  let slashItems: Slash[] = [];
  let slashSel = 0;
  /** The text the «/» button set aside, back after the command or with Esc. */
  let slashStash: string | null = null;
  // What can be done with what is on screen (chat-tips.ts): chips that write the request in the field.
  const tipsRow = h("div", { class: "chat-tips" });
  tipsRow.style.display = "none";
  // «Cosa so fare» (chat-tips.ts helpGroups): the abilities by group, examples for the field.
  const helpPanel = h("div", { class: "slash-menu chat-help" });
  helpPanel.style.display = "none";
  // A short line over the field: «Modifica…», «Salvato in memoria», an error.
  const hintRow = h("div", { class: "chat-hint" });
  hintRow.style.display = "none";
  let hintTimer = 0;
  // The calculator: a calculation typed in the field shows its result here.
  const calcValue = h("b", { class: "calc-value" });
  const calcHint = h("span", { class: "calc-hint", text: t("Invio copia · Ctrl+Invio chiede alla chat") });
  const calcRow = h("div", { class: "calc-row" }, h("span", { class: "calc-eq", text: "=" }), calcValue, calcHint);
  calcRow.style.display = "none";
  let calcResult: number | null = null;
  function updateCalc() {
    calcResult = input.value.startsWith("/") ? null : calculate(input.value);
    calcRow.style.display = calcResult == null ? "none" : "";
    if (calcResult != null) {
      calcValue.textContent = formatResult(calcResult);
      calcHint.textContent = t("Invio copia · Ctrl+Invio chiede alla chat");
      calcRow.classList.remove("copied");
    }
  }
  async function copyCalc() {
    if (calcResult == null) return;
    const text = plainResult(calcResult);
    try {
      await navigator.clipboard.writeText(text);
      calcHint.textContent = t("Copiato negli appunti ✓");
      calcRow.classList.add("copied");
      Sound.play("finish");
    } catch {
      calcHint.textContent = t("Copia non riuscita");
    }
  }

  // The sidebar: «Nuovo» and «Cerca» side by side, the search field, quick filter tabs, and the conversations.
  const sideNew = h("button", { class: "side-new", title: t("Nuova chat (Ctrl+N)") }, svg(ICONS.plus, 12), h("span", { text: t("Nuovo") }));
  const sideFind = h("button", { class: "side-new", title: t("Cerca nelle conversazioni…") }, lensIcon(12), h("span", { text: t("Cerca") }));
  const historySearch = h("input", { class: "history-search", type: "text", placeholder: t("Cerca nelle conversazioni…"), spellcheck: "false" }) as HTMLInputElement;
  historySearch.style.display = "none";
  let sideTab: "all" | "active" | "pinned" = "all";
  const tabBtns: Record<"all" | "active" | "pinned", HTMLButtonElement> = {
    all: h("button", { class: "side-tab on", text: t("Tutte") }) as HTMLButtonElement,
    active: h("button", { class: "side-tab", text: t("Attive") }) as HTMLButtonElement,
    pinned: h("button", { class: "side-tab", text: t("Fissate") }) as HTMLButtonElement,
  };
  const sideTabs = h("div", { class: "side-tabs" }, tabBtns.all, tabBtns.active, tabBtns.pinned);
  const historyRows = h("div", { class: "history-rows" });
  // Its right edge, dragged: wider or narrower, remembered on this PC.
  const sideGrip = h("div", { class: "chat-side-grip", title: t("Trascina per allargare o stringere le conversazioni") });
  const side = h("div", { class: "chat-side" }, h("div", { class: "side-top" }, sideNew, sideFind), historySearch, sideTabs, historyRows, sideGrip);
  // Another open conversation asks a permission: a line over the field takes there.
  const otherAsk = h("button", { class: "chat-other-ask" }) as HTMLButtonElement;
  otherAsk.style.display = "none";
  otherAsk.addEventListener("click", () => {
    const sid = State.pendingApproval?.chatSid;
    if (sid) switchTo(sid);
  });
  // Written while it answers: waiting under the conversation, each to send now, change or drop.
  const queueRow = h("div", { class: "chat-queue" });
  queueRow.style.display = "none";
  let queueKey = "";
  // Work the engine left in the background (claude_cli.rs follow): each one, and «Ferma tutto».
  const bgRow = h("div", { class: "chat-queue chat-bg" });
  bgRow.style.display = "none";
  let bgKey = "";
  // The picture of an empty conversation (chat-empty.ts), behind it.
  const empty = new ChatEmpty();
  // An empty conversation: the last three to pick up again, above the field
  // (Edoardo, 9/11: his own conversations, never suggested questions).
  const recent = h("div", { class: "chat-recent" });
  recent.style.display = "none";
  let recentRead = 0;
  let recentBusy = false;
  function placeMenuAboveComposer(panel: HTMLElement) {
    const parent = panel.offsetParent as HTMLElement | null;
    if (!parent || composer.offsetWidth <= 0) return;
    panel.style.left = `${composer.offsetLeft}px`;
    panel.style.right = "auto";
    panel.style.width = `${composer.offsetWidth}px`;
    panel.style.bottom = `${Math.max(58, parent.clientHeight - composer.offsetTop + 6)}px`;
  }
  /** The recent conversations sit above the composer and, when shown, the tips row. */
  function placeRecent() {
    const body = recent.offsetParent as HTMLElement | null;
    const base = body && composer.offsetWidth > 0 ? Math.max(0, body.clientHeight - composer.offsetTop) : composer.offsetHeight + 16;
    const tips = tipsRow.style.display !== "none" ? tipsRow.offsetHeight + 8 : 0;
    recent.style.bottom = `${base + 14 + tips}px`;
    if (slashMenu.style.display !== "none") placeMenuAboveComposer(slashMenu);
    if (helpPanel.style.display !== "none") placeMenuAboveComposer(helpPanel);
  }
  function showRecent(on: boolean) {
    recent.classList.toggle("under-menu", slashItems.length > 0 || helpPanel.style.display !== "none");
    if (!on || State.settings.chatHistory === false) {
      if (recent.style.display !== "none") recent.style.display = "none";
      recent.parentElement?.classList.remove("has-recent");
      return;
    }
    placeRecent();
    recent.style.display = recent.childElementCount ? "" : "none";
    recent.parentElement?.classList.toggle("has-recent", recent.childElementCount > 0);
    if (recentBusy || Date.now() - recentRead < 30_000) return;
    recentBusy = true;
    void loadHistory("").then((list) => {
      recentRead = Date.now();
      const top = list.filter((c) => c.turns > 0 && c.id !== State.chat.logId).sort((a, b) => b.updated - a.updated).slice(0, 3);
      recent.replaceChildren(
        ...(top.length
          ? [
              h("div", { class: "chat-recent-head", text: t("Riprendi") }),
              ...top.map((c) =>
                h("button", { class: "chat-recent-item", onclick: () => void reopen(c.id) },
                  h("span", { class: "chat-recent-ico", "aria-hidden": "true" }, svg(ICONS.history, 13, { stroke: 1.9 })),
                  h("span", { class: "chat-recent-title", text: shortTitle(c.title) }),
                  h("span", { class: "chat-recent-when", text: when(c.updated) }),
                  h("span", { class: "chat-recent-go", "aria-hidden": "true" }, svg(ICONS.chevronRight, 11, { stroke: 2 })))),
            ]
          : []),
      );
      const shown = top.length > 0 && !State.chatHistory.length;
      recent.style.display = shown ? "" : "none";
      recent.parentElement?.classList.toggle("has-recent", shown);
      if (shown) placeRecent();
    }).finally(() => { recentBusy = false; });
  }
  const panes = new ChatPanes(log, {
    row: (m, live, blocks) => bubble(m, live, blocks),
    hooks: () => MD_HOOKS,
    shows: () => State.mode === "expanded" || isPopped("chat"),
    select: (c) => switchTo(c.sid),
    stop: (c) => stopTurn(c),
    close: (c) => {
      if (c.sending) flash(t("Sta ancora lavorando: fermalo prima di toglierlo"));
      else dropMate(c);
    },
    renamed: (c) => {
      void syncMates(c);
      State.notify();
    },
  });
  const mates = mateMenu(async () => {
    const here = panesOf(State.chat).map((c) => engineOf(c));
    const chosen: string[] = State.settings.chatMates ?? USUAL_MATES;
    return (await readyEngines()).map((e) => e.id).filter((id) => chosen.includes(id) && !here.includes(id));
  }, (engine) => {
    const lead = leadOf(State.chat);
    const c = addMate(lead, engine, "");
    Sound.play("blip");
    State.notify();
    onHeightChange();
    // The work has begun: the first engine gives it its part. Else they divide the first question.
    void syncMates(c).then(() => {
      if (!lead.history.length) { input.focus(); return; }
      // Without Modalità terminale the first one has no way to call it: you write to it.
      if (State.settings.chatTerminal !== true) { switchTo(c.sid); return; }
      const ask = t("{who} è entrato nella conversazione: affidagli tu la parte del lavoro più adatta. Se non resta altro da fare, fagli controllare il risultato.", { who: engineName(engine) });
      // Claude Code at work reads it now, between two steps; the others at the end of the turn.
      const now = canSteer(lead) ? Promise.resolve(Bridge.chatSteer(lead.sid, ask)).catch(() => false) : Promise.resolve(false);
      void now.then((ok) => {
        if (ok && lead.sending) steered(lead, ask);
        else if (lead.sending) lead.queue.push(ask);
        else void submit(ask, lead, "EasyIsland");
        State.notify();
      });
    });
  });
  const chatBody = h("div", { class: "chat-body" }, empty.el, recent, tabsRow, head, finder.el, mates.el, panes.el, convMap.el, jumpBtn, calcRow, tipsRow, hintRow, otherAsk, bgRow, queueRow, termRow, slashMenu, helpPanel, composer);
  const layout = h("div", { class: "chat-layout" }, side, chatBody);
  // «Chiedi su questo»: words selected in an answer, quoted in the field (chat-quote.ts).
  quoteButton(log, chatBody, (text) => {
    setInput(quoted(text, input.value));
    input.focus();
    input.setSelectionRange(input.value.length, input.value.length);
  });
  const el = h(
    "div",
    { class: "view" },
    h("div", { class: "card chat-card" }, layout),
  );
  layout.style.setProperty("--side-w", `${sideWidth}px`);
  let gripFrom: { x: number; w: number } | null = null;
  let gripFrame = 0;
  sideGrip.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    e.preventDefault();
    e.stopPropagation();
    gripFrom = { x: e.clientX, w: sideWidth };
    sideGrip.setPointerCapture(e.pointerId);
    sideGrip.classList.add("dragging");
  });
  sideGrip.addEventListener("pointermove", (e) => {
    if (!gripFrom) return;
    const w = Math.round(Math.min(SIDE_MAX_W, Math.max(SIDE_MIN_W, gripFrom.w + e.clientX - gripFrom.x)));
    if (w === sideWidth) return;
    sideWidth = w;
    layout.style.setProperty("--side-w", `${w}px`);
    // The island grows with it, once a frame.
    if (!gripFrame) {
      gripFrame = winOf(layout).requestAnimationFrame(() => {
        gripFrame = 0;
        State.notify();
        onHeightChange();
      });
    }
  });
  const gripEnd = (e: PointerEvent) => {
    if (!gripFrom) return;
    gripFrom = null;
    if (sideGrip.hasPointerCapture(e.pointerId)) sideGrip.releasePointerCapture(e.pointerId);
    sideGrip.classList.remove("dragging");
    try {
      localStorage.setItem(SIDE_W_KEY, String(sideWidth));
    } catch {
      /* storage off: back to the usual width next time */
    }
  };
  sideGrip.addEventListener("pointerup", gripEnd);
  sideGrip.addEventListener("pointercancel", gripEnd);
  // Double click: the usual width again.
  sideGrip.addEventListener("dblclick", () => {
    sideWidth = SIDE_DEFAULT_W;
    layout.style.setProperty("--side-w", `${sideWidth}px`);
    try {
      localStorage.removeItem(SIDE_W_KEY);
    } catch {
      /* storage off */
    }
    State.notify();
    onHeightChange();
  });

  // Open or closed as left; in a narrow island it floats over the conversation, closed until asked.
  let sideOpen = loadSide();
  let narrow = false;
  let overlay = false;

  let renderedCount = -1;
  let drafted = input.value !== "";
  // «Modifica» on a question: its place in the conversation, until it is sent again.
  let editing: number | null = null;
  // «@appunti»: copied text added to the next question (any turn, any engine).
  let textAttach: { label: string; text: string } | null = null;
  // A second level of the menu ("@finestra" → the windows), until the field changes.
  let subMenu: Slash[] | null = null;

  /** A line over the field for a few seconds (or until replaced; `keep`: until cleared). */
  function flash(text: string, keep = false) {
    window.clearTimeout(hintTimer);
    hintRow.textContent = text;
    hintRow.style.display = text ? "" : "none";
    if (text && !keep) hintTimer = window.setTimeout(() => { hintRow.style.display = "none"; onHeightChange(); }, 4500);
    onHeightChange();
  }

  let pulledAt = 0;
  let pulling = false;
  /**
   * What was said in Claude Desktop since the handoff joins the conversation,
   * under a line that says so; `done` when the island goes on with the session.
   */
  async function pullDesktop(c: ChatSessionState, done: boolean) {
    if (!c.desktop || pulling) return;
    pulling = true;
    pulledAt = Date.now();
    try {
      const turns = (await Bridge.chatDesktopPull(c.sid, done)) ?? [];
      if (turns.length) {
        c.history.push({ id: nextId++, role: "assistant", content: t("↗ Conversazione proseguita in Claude Desktop") });
        for (const l of turns) c.history.push({ id: nextId++, role: l.role, content: l.content });
      }
    } catch { /* the island goes on without what Desktop said */ }
    pulling = false;
    if (done) c.desktop = false;
    State.notify();
  }

  async function toDesktop() {
    const c = State.chat;
    if (c.sending) return;
    desktopBtn.disabled = true;
    // Again: what was said there so far stays, the handoff starts from the end.
    await pullDesktop(c, false);
    try {
      await Bridge.chatToDesktop(c.sid);
      c.desktop = true;
      flash(t("Aperta in Claude Desktop. Quando torni qui ritrovi anche ciò che hai scritto lì: meglio non usarle tutte e due insieme."));
    } catch (err) {
      flash(String(err).replace(/^Error:\s*/, ""));
    }
    desktopBtn.disabled = false;
    State.notify();
  }

  /** What the conversation was so far, as chat_log.rs keeps it. */
  /** Lines of the history (chat_log.rs) as messages: a turn's «↪» messages each a question again. */
  function toMessages(ls: { role: "user" | "assistant"; content: string; files?: string[] }[]): ChatMessage[] {
    return ls.flatMap((l): ChatMessage[] => l.role !== "user"
      ? [{ id: nextId++, role: l.role, content: l.content }]
      : l.content.split("\n\n↪ ").map((content, i) => ({ id: nextId++, role: "user" as const, content, steered: i > 0 || undefined, files: i === 0 && l.files?.length ? l.files : undefined })));
  }

  /**
   * «Modifica» on the question at line `at`: `tail` (what followed it) kept as
   * a version, a new one on screen. Versions further down belong to the tail.
   */
  function withVersion(alts: ChatAlt[], at: number, tail: ChatAlt["versions"][number]): ChatAlt[] {
    const out = alts.filter((a) => a.at <= at);
    const a = out.find((x) => x.at === at);
    if (a) {
      a.versions[a.shown] = tail;
      a.versions.push([]);
      a.shown = a.versions.length - 1;
    } else out.push({ at, versions: [tail, []], shown: 1 });
    return out;
  }

  /** ‹ › under a question changed with «Modifica»: the conversation becomes version `k`. */
  async function showVersion(alt: ChatAlt, k: number) {
    const c = State.chat;
    if (c.sending || k === alt.shown || k < 0 || k >= alt.versions.length) return;
    const all = lines(c.history);
    alt.versions[alt.shown] = all.slice(alt.at);
    // The versions of questions further down belong to the version left.
    c.alts = (c.alts ?? []).filter((a) => a.at <= alt.at);
    alt.shown = k;
    const next = [...all.slice(0, alt.at), ...alt.versions[k]];
    c.history = toMessages(next);
    editing = null;
    renderedCount = -1;
    stick = false;
    Sound.play("blip");
    State.notify();
    await Bridge.chatSwitch(c.sid, next, c.alts);
  }

  function lines(list: ChatMessage[]) {
    // A message taken into a turn joins its question («↪», chat_log::steered),
    // and the reply before it joins the rest of the answer.
    const out: { role: ChatMessage["role"]; content: string; files?: string[] }[] = [];
    let part = "";
    for (const m of list) {
      const last = out[out.length - 1];
      if (m.steered && last?.role === "user") last.content += `\n\n↪ ${m.content}`;
      else if (m.part) part += `${m.content}\n\n`;
      else {
        // A turn that ended in an error left its reply so far: it stays in that turn.
        if (part && m.role === "user") {
          out.push({ role: "assistant", content: part.trim() });
          part = "";
        }
        out.push({ role: m.role, content: m.role === "assistant" ? part + m.content : m.content, ...(m.role === "user" && m.files?.length ? { files: m.files } : {}) });
        if (m.role === "assistant") part = "";
      }
    }
    if (part) out.push({ role: "assistant", content: part.trim() });
    return out;
  }

  /** A reply ended: the field takes the keys, unless the user is writing elsewhere (search, terminal, a rename). */
  function focusIfFree() {
    const at = input.ownerDocument.activeElement;
    if (at && at !== input && at.matches("textarea, input, [contenteditable=true]")) return;
    input.focus();
  }

  function setInput(text: string) {
    input.value = text;
    fit();
    saveDraft(text);
    keepDraft(State.chat, text);
    updateCalc();
    updateSlash();
  }

  /** A tip or an example in the field, its first {{…}} selected; never sent. */
  function useTip(tip: Tip) {
    setInput(tip.prompt);
    input.focus();
    if (!selectPlaceholder(input, 0)) input.setSelectionRange(input.value.length, input.value.length);
    tipsRow.style.display = "none";
    helpPanel.style.display = "none";
    onHeightChange();
  }

  /** The tips for what is on screen: read again at most every 3 s, only with an empty field. */
  let tipsAt = 0;
  let tipsBusy = false;
  let tipsShown = "";
  let tipsClosed = "";
  function refreshTips(force = false) {
    // A menu over the field (engine, folder) hides them: they would cover it.
    const quiet = input.value.trim() !== "" || State.chat.sending || slashItems.length > 0 || helpPanel.style.display !== "none" || engineMenu.style.display !== "none" || State.settings.chatTips === false;
    if (quiet) {
      if (tipsRow.style.display !== "none") {
        tipsRow.style.display = "none";
        onHeightChange();
      }
      return;
    }
    if (tipsBusy || (!force && Date.now() - tipsAt < 3000)) return;
    tipsBusy = true;
    tipsAt = Date.now();
    void (async () => {
      const page = await pageKind();
      const questions = State.chatHistory.filter((m) => m.role === "user").map((m) => m.content);
      const last = questions[questions.length - 1] ?? "";
      const key = `${tipsKey(page)}|${last}`;
      // The rules' tips, then the memory's (memory_tips.rs): at most eight, on a line that scrolls.
      const list = key === tipsClosed ? [] : [...await contextTips(page), ...await memoryTips(tipsText(page, last), questions)].slice(0, 8);
      const shownKey = key + list.map((x) => x.label).join("|");
      const show = list.length > 0 && input.value.trim() === "" && engineMenu.style.display === "none";
      if (shownKey !== tipsShown) {
        tipsShown = shownKey;
        const close = h("button", { class: "chat-tip close", text: "✕", title: t("Nascondi i suggerimenti finché non cambia la pagina") });
        close.addEventListener("click", () => {
          tipsClosed = key;
          tipsRow.style.display = "none";
          placeRecent();
          onHeightChange();
        });
        // One line that scrolls sideways: the wheel, ‹ › and its bar (15 Nov 2026).
        const strip = h("div", { class: "chat-tips-strip" },
          ...list.map((x) => {
            const b = h("button", { class: "chat-tip", text: x.label, title: x.prompt });
            b.addEventListener("click", () => useTip(x));
            return b;
          }));
        const prev = h("button", { class: "chat-tip arrow", text: "‹", title: t("Indietro") }) as HTMLButtonElement;
        const next = h("button", { class: "chat-tip arrow", text: "›", title: t("Avanti") }) as HTMLButtonElement;
        const arrows = () => {
          const over = strip.scrollWidth > strip.clientWidth + 1;
          prev.style.display = next.style.display = over ? "" : "none";
          prev.disabled = strip.scrollLeft <= 0;
          next.disabled = strip.scrollLeft + strip.clientWidth >= strip.scrollWidth - 1;
        };
        const by = (dir: number) => strip.scrollBy({ left: dir * Math.max(120, strip.clientWidth * 0.7), behavior: "smooth" });
        prev.addEventListener("click", () => by(-1));
        next.addEventListener("click", () => by(1));
        strip.addEventListener("scroll", arrows, { passive: true });
        strip.addEventListener("wheel", (e) => {
          if (strip.scrollWidth <= strip.clientWidth || Math.abs(e.deltaX) > Math.abs(e.deltaY)) return;
          e.preventDefault();
          strip.scrollLeft += e.deltaY;
        }, { passive: false });
        new ResizeObserver(arrows).observe(strip);
        tipsRow.replaceChildren(h("span", { class: "chat-tips-label", text: t("Puoi chiedere:") }), prev, strip, next, close);
        frameFor(strip, arrows);
      }
      if ((tipsRow.style.display !== "none") !== show) {
        tipsRow.style.display = show ? "" : "none";
        placeRecent();
        onHeightChange();
      }
    })().finally(() => { tipsBusy = false; });
  }

  /** «Cosa so fare»: open or closed. */
  function toggleHelp(open = helpPanel.style.display === "none") {
    if (!open) {
      helpPanel.style.display = "none";
      recent.classList.toggle("under-menu", slashItems.length > 0);
      onHeightChange();
      return;
    }
    clear(helpPanel);
    helpPanel.append(h("div", { class: "engine-note", text: t("Cosa so fare: un clic mette l'esempio nel campo, poi completa le parti {{…}} (Tab passa alla successiva) e invia.") }));
    for (const g of helpGroups()) {
      helpPanel.append(h("div", { class: "chat-help-title", text: g.title }));
      for (const x of g.items) {
        const row = h("button", { class: "slash-item" }, h("b", { text: x.label }), h("span", { text: x.prompt }));
        row.addEventListener("mousedown", (e) => {
          e.preventDefault();
          useTip(x);
        });
        helpPanel.append(row);
      }
    }
    helpPanel.append(h("div", { class: "engine-note", text: t("Scrivi «/» per i comandi, come /portali e /impara-portale. La guida completa: «Guida» in fondo alle Impostazioni.") }));
    // Over the entire composer (context bar + field) and matching its width.
    helpPanel.style.display = "";
    placeMenuAboveComposer(helpPanel);
    tipsRow.style.display = "none";
    recent.classList.add("under-menu");
    placeRecent();
    onHeightChange();
  }
  document.addEventListener("mousedown", (e) => {
    if (helpPanel.style.display !== "none" && !helpPanel.contains(e.target as Node) && e.target !== helpBtn) toggleHelp(false);
  });

  /** Requests of another engine waiting in a queue: not the user's words. */
  const engineAsks = new Set<string>();
  /** The user's own words, for a sign-in with what they wrote (chat_login.rs). */
  async function said(c: ChatSessionState, text: string) {
    if (!engineAsks.delete(text)) await Bridge.chatWords(c.sid, text);
  }

  /** `from`: asked by another engine of the conversation (chat-panes.ts), by its name. */
  async function submit(override?: string, target?: ChatSessionState, from?: string) {
    const raw = override ?? input.value;
    // The conversation on screen now (or the one whose queue goes on): the answer goes to it even if another one is shown by then.
    const c = target ?? State.chat;
    // Only an attachment (a screenshot pasted): it goes with a few words of its
    // own (17 Nov 2026: «.» or «?» typed just to send an image, 11 times).
    const query = raw.trim() || (override == null && c.attach.length ? t("Guarda l'allegato.") : "");
    if (!query || c.sending) return;
    if (override == null && answerOpenQuestion(query)) return;
    if (override == null && runSlash(query)) return;
    if (override == null) toOthers(query);
    if (override == null) setInput("");
    // Back from Claude Desktop: what was said there first, then the island takes the session again.
    if (c.desktop) await pullDesktop(c, true);
    c.sending = true;
    c.stopping = false;
    c.at = Date.now();
    const began = Date.now();
    if (c === State.chat) stick = true;
    if (overlay && c === State.chat) showSide(false);
    // «Modifica»: the conversation goes back to just before that question.
    if (editing != null && c === State.chat) {
      const keep = c.history.slice(0, editing);
      // What followed stays as a version of this question: ‹ › under it goes back to it.
      const at = lines(keep).length;
      const tail = lines(c.history).slice(at);
      if (tail.length) c.alts = withVersion(c.alts ?? [], at, tail);
      editing = null;
      flash("");
      c.history = keep;
      renderedCount = -1;
      await Bridge.chatRewind(c.sid, lines(keep));
      if (c.alts?.length) void Bridge.chatAlts(c.sid, c.alts);
    }
    Sound.play("send");

    const file = State.droppedFile;
    const text = c.text;
    const win = c.window;
    const attach = c.attach;
    c.attach = [];
    c.recap = null;
    const first = c.history.length === 0;
    const mine: ChatMessage = {
      id: nextId++, role: "user", content: query, from,
      file: attach.length ? attach.map((a) => a.folder ? `${a.name}/` : a.name).join(", ") : undefined,
      files: attach.length ? attach.filter((a) => !a.folder).map((a) => a.path) : undefined,
    };
    entering.add(mine);
    c.history.push(mine);
    State.stateOverride = "thinking";
    State.notify();
    onHeightChange();
    renderSide();

    const base: ChatContext | null = !first
      ? null
      : text
        ? { kind: "text", label: text.label, text: text.text }
        : win
          ? { kind: "window", appName: win.appName, title: win.title, image: win.path }
          : file
            ? { kind: "file", name: file.name, path: file.path }
            : null;
    // The attachments go as the context (each engine reads every file, and a
    // folder's outline); with a text or a window already there, their paths
    // go in the question for the engines that read files.
    let context: ChatContext | null = base;
    let asked = query;
    const files = attach.map((a) => ({ name: a.name, path: a.path, folder: !!a.folder }));
    if (files.length && (!base || base.kind === "file")) {
      context = { kind: "files", files: base?.kind === "file" ? [{ name: base.name, path: base.path, folder: false }, ...files] : files };
    } else if (files.length) {
      const list = files.map((f) => f.folder
        ? t("Cartella allegata: {path}", { path: f.path })
        : t("File allegato: {name}\nPercorso: {path}", { name: f.name, path: f.path }));
      asked = `${list.join("\n")}\n\n${query}`;
    }
    if (textAttach) {
      asked = `${textAttach.label}:\n${textAttach.text}\n\n${asked}`;
      textAttach = null;
    }

    if (!from) await said(c, query);
    c.streamed = "";
    c.streamCut = "";
    c.step = undefined;
    const engine = engineOf(c);
    // «Solo EasyIsland»: no engine, but «Chiedi al motore» sends this one question to it.
    const sent = c.onlyEasy && !c.engineOnce ? "easyisland" : engine;
    c.engineOnce = false;
    try {
      // "Chiedi a questa sessione": a read-only copy of the session answers;
      // the next questions go on in that copy.
      const session = c.session;
      // Who works with it, as it is now (an engine changed in the menu too).
      if (panesOf(c).length > 1) await syncMates(c);
      const reply = session
        ? await Bridge.sessionAsk(session.sessionId, session.fork, session.cwd, query).then((r) => {
          if (c.session === session) session.fork = r.fork;
          return { text: r.text, log: null, context: null };
        })
        : await Bridge.chatSend(c.sid, asked, context, sent, c.auto && State.settings.chatTerminal === true, c.folder, !!from, engine === "antigravity" ? (c.agyEffort ?? State.settings.agyEffort ?? "") : c.effort ?? (State.settings.cliEffort || null),
          State.settings.chatTerminal === true ? (c.auto ? (c.free && engine !== "antigravity" ? "free" : "") : c.mode) : "", engine === "server" ? c.model : engine === "subscription" ? claudeModel(c.model) : engine === "antigravity" ? c.agyModel : null, engine === "subscription" && c.fast, engine === "subscription" && c.agents);
      if (reply.log) c.logId = reply.log;
      // «Piano» ends when its plan is approved, as in Claude Desktop.
      if (!session && "mode" in reply && !c.auto) c.mode = (reply as { mode?: string }).mode ?? "";
      const note = (reply as { note?: string | null }).note;
      if (note && c === State.chat) flash(note);
      // Antigravity in «Piano»: its plan waits on a card for «Procedi».
      c.plan = (reply as { plan?: string | null }).plan ?? null;
      c.context = reply.context ?? null;
      // Past HEAVY_CONTEXT every step re-reads it all: said once, the meter stays amber and compacts on a click.
      // With «Ripresa leggera» (Claude Code) EasyIsland lightens it by itself at the next question.
      const lightens = engine === "subscription" && State.settings.chatLight !== false;
      if ((c.context?.[0] ?? 0) >= HEAVY_CONTEXT && !c.heavyWarned && !lightens && c === State.chat) {
        c.heavyWarned = true;
        flash(t("La conversazione pesa {n} token e ogni passo li rilegge tutti: clic sull'indicatore del contesto e «Compatta ora» (o /compatta) per riassumerla, o «Nuovo» se cambi argomento.", { n: Math.round((c.context?.[0] ?? 0) / 1000) + "k" }), true);
      }
      const usage = (reply as { usage?: TurnUsage | null }).usage ?? undefined;
      const direct = (reply as { direct?: boolean }).direct === true;
      const command = (reply as { command?: ChatCommand | null }).command ?? undefined;
      const meaning = (reply as { meaning?: [string, number][] }).meaning;
      const memory = (reply as { memory?: string[] }).memory;
      const saved = c.savedSoon?.length ? c.savedSoon : undefined;
      c.savedSoon = undefined;
      c.savedUntil = Date.now() + 3 * 60_000;
      c.history.push({ id: nextId++, role: "assistant", content: afterCut(reply.text, c.streamCut), engine: session ? undefined : sent, usage, ms: Date.now() - began, direct: direct || undefined, command, meaning: meaning?.length ? meaning : undefined, memory: memory?.length ? memory : undefined, saved });
      Sound.play("finish");
      takeReplyHook()?.(reply.text);
      doneNotice(c, began, true);
      if (c.alts?.length) void Bridge.chatAlts(c.sid, c.alts);
    } catch (err) {
      takeReplyHook()?.(null);
      if (c.stopping) {
        const soFar = afterCut(c.streamed.trim(), c.streamCut).trim();
        c.history.push({ id: nextId++, role: "assistant", content: `${soFar ? soFar + "\n\n" : ""}⏹ ${t("Fermato.")}` });
        Sound.play("blip");
        return;
      }
      const message = String(err).replace(/^Error:\s*/, "");
      // The one on screen says it as before; one in the background keeps it in its conversation.
      if (c === State.chat) {
        State.noteMessage = message;
        State.view = "note";
      } else {
        c.history.push({ id: nextId++, role: "assistant", content: `⚠ ${message}` });
      }
      Sound.play("error");
      doneNotice(c, began, false);
    } finally {
      c.sending = false;
      c.stopping = false;
      c.streamed = "";
      c.streamCut = "";
      c.working = false;
      c.at = Date.now();
      if (c !== State.chat && leadOf(c) !== leadOf(State.chat)) c.unread = true;
      if (!State.chats.some((x) => x.sending || x.working)) State.stateOverride = null;
      streamEl = null;
      renderedCount = -1;
      State.notify();
      onHeightChange();
      if (c === State.chat) focusIfFree();
      void refreshHistory();
      // What was written meanwhile goes now, the first in line.
      const next = c.queue.shift();
      // Saved here too: with the chat not on screen renderQueue does not run,
      // and a message already sent came back in the field at the next start.
      saveQueues(State.chats.flatMap((x) => x.queue));
      if (next != null && State.chats.includes(c)) {
        State.notify();
        window.setTimeout(() => void submit(next, c), 0);
      }
    }
  }

  /** Written while it answers: the message waits for the end of the turn. */
  /**
   * A question of the chat on screen is open (its options above the field):
   * what is written is the answer to it, not a message for later (27 Nov 2026,
   * on the laptop: a note written with a question open stopped the question
   * and the note was left unanswered). True when it went as the answer.
   */
  function answerOpenQuestion(text: string): boolean {
    const req = State.pendingApproval;
    const c = State.chat;
    if (!text || req?.source !== "chat" || (req.chatSid && req.chatSid !== c.sid) || !req.questions?.length) return false;
    const answers: Record<string, string> = {};
    for (const q of req.questions) answers[q.question] = text;
    setInput("");
    actions.answerQuestions(answers);
    Sound.play("blip");
    return true;
  }

  /** «A tutti»: the same words to the other engines of the conversation too, each in its turn or in its queue. */
  function toOthers(text: string) {
    if (!toAll) return;
    const now = State.chat;
    const words = textAttach ? `${textAttach.label}:\n${textAttach.text}\n\n${text}` : text;
    for (const c of panesOf(now)) {
      if (c === now) continue;
      if (c.sending) c.queue.push(words);
      else {
        c.attach = [...now.attach];
        void submit(words, c);
      }
    }
  }

  /** One more engine in the conversation of `lead`, in its pane: same folder, same way of asking. */
  function addMate(lead: ChatSessionState, engine: ChatEngine, role: string, sid?: string): ChatSessionState {
    const c = newChatSession();
    if (sid) c.sid = sid;
    c.mateOf = lead.sid;
    c.role = role;
    c.engineOverride = engine;
    c.folder = lead.folder;
    c.auto = lead.auto;
    c.mode = hasModes(engine) ? lead.mode : "";
    State.chats.push(c);
    return c;
  }

  /** Rust knows who works with whom (team.rs). */
  function syncMates(c: ChatSessionState): Promise<void> {
    return Promise.resolve(Bridge.chatMates(panesOf(c).map((x) => ({ sid: x.sid, engine: engineOf(x), role: x.role })))).then(() => undefined, () => undefined);
  }

  /** A pane goes; its conversation stays in the history, under the first one's. */
  function dropMate(c: ChatSessionState) {
    const lead = leadOf(c);
    if (lead === c) return;
    if (c === State.chat) switchTo(lead.sid);
    State.chats = State.chats.filter((x) => x !== c);
    void Bridge.chatClose(c.sid);
    void syncMates(lead);
    Sound.play("blip");
    State.notify();
    onHeightChange();
  }

  /** «Ferma» on the turn of `c`. */
  function stopTurn(c: ChatSessionState) {
    if (!c.sending || c.stopping) return;
    takeBackUnread(c);
    c.stopping = true;
    void Bridge.chatStop(c.sid);
    State.notify();
  }

  /** A conversation closes with the panes of the engines it called. */
  function closeChat(c: ChatSessionState) {
    const gone = c.mateOf ? [c] : panesOf(c);
    State.chats = State.chats.filter((x) => !gone.includes(x));
    for (const x of gone) void Bridge.chatClose(x.sid);
  }

  function enqueue() {
    const c = State.chat;
    const text = input.value.trim();
    if (!text) return;
    if (answerOpenQuestion(text)) return;
    toOthers(text);
    setInput("");
    // As in Claude Desktop: it waits in line, and «Invia subito» on its row has it read now.
    c.queue.push(text);
    Sound.play("blip");
    State.notify();
    onHeightChange();
    input.focus();
  }

  /** Claude Code in a turn of its own (not a read-only session copy, not a team) takes a message into it. */
  function canSteer(c: ChatSessionState) {
    return c.sending && !c.session && engineOf(c) === "subscription";
  }

  /**
   * A message taken into the turn: the reply so far stays above it, the
   * message is a question of its own under it, and the turn goes on below
   * (as in Claude Desktop), never added to the question before.
   */
  function steered(c: ChatSessionState, text: string) {
    const body = splitStatus(c.streamed).body.trim();
    const before = afterCut(body, c.streamCut).trim();
    if (before) c.history.push({ id: nextId++, role: "assistant", content: before, part: true });
    const id = nextId++;
    c.history.push({ id, role: "user", content: text, steered: true });
    (c.steeredOut ??= []).push({ id, text });
    if (body) c.streamCut = body;
    renderedCount = -1;
    watchSteer(c);
  }

  /** While the turn runs: how many messages written into it Claude Code has not read yet. */
  const steerTimers = new Map<string, number>();
  function watchSteer(c: ChatSessionState) {
    if (steerTimers.has(c.sid)) return;
    const timer = window.setInterval(() => {
      if (!c.sending) {
        window.clearInterval(timer);
        steerTimers.delete(c.sid);
        c.steeredOut = [];
        c.steerWaiting = 0;
        State.notify();
        return;
      }
      void Bridge.chatSteerWaiting(c.sid).then((n) => {
        if (n === (c.steerWaiting ?? 0) || !c.sending) return;
        c.steerWaiting = n;
        State.notify();
        onHeightChange();
      });
    }, 1000);
    steerTimers.set(c.sid, timer);
  }

  /**
   * «Ferma» with messages Claude Code has not read yet (it was in the middle
   * of a long command): they leave the stopped turn and go first, as one
   * message, instead of being lost with it.
   */
  function takeBackUnread(c: ChatSessionState) {
    const n = c.steerWaiting ?? 0;
    const out = c.steeredOut ?? [];
    if (n <= 0 || !out.length) return;
    const back = out.splice(-n);
    const ids = new Set(back.map((b) => b.id));
    c.history = c.history.filter((m) => !ids.has(m.id));
    c.queue.unshift(back.map((b) => b.text).join("\n\n"));
    c.steerWaiting = 0;
    renderedCount = -1;
  }

  /** «Invia subito»: Claude Code reads it now in the turn; the other engines stop and this one goes first. */
  function sendNow(i: number) {
    const c = State.chat;
    const [text] = c.queue.splice(i, 1);
    if (text == null) return;
    if (c.sending && answerOpenQuestion(text)) {
      State.notify();
      return;
    }
    if (!c.sending) {
      void submit(text, c);
      return;
    }
    // Claude Code reads it between two steps of the turn in progress, with no stop.
    if (canSteer(c)) {
      void said(c, text).then(() => Bridge.chatSteer(c.sid, text)).then((ok) => {
        if (ok && c.sending) steered(c, text);
        // The turn ended meanwhile (its queue already went on): this one goes now.
        else if (!c.sending) void submit(text, c);
        else {
          // No turn to join after all: it stops and this one goes first.
          c.queue.unshift(text);
          if (c.sending && !c.stopping) {
            c.stopping = true;
            void Bridge.chatStop(c.sid);
          }
        }
        Sound.play("blip");
        State.notify();
        onHeightChange();
      });
      return;
    }
    c.queue.unshift(text);
    if (!c.session && !c.stopping) {
      c.stopping = true;
      void Bridge.chatStop(c.sid);
    }
    State.notify();
  }

  /** When each background job was first seen (its id), for «da 12 min». */
  const bgSince = new Map<string, number>();
  let bgTimer = 0;
  function renderBackground() {
    const c = State.chat;
    const now = Date.now();
    for (const b of c.background) if (!bgSince.has(b.id)) bgSince.set(b.id, now);
    const minutes = (b: { id: string }) => Math.floor((now - (bgSince.get(b.id) ?? now)) / 60_000);
    // Once a minute while there is work, for the time shown; none without (CPU ~0).
    if (c.background.length && !bgTimer) bgTimer = window.setInterval(renderBackground, 60_000);
    else if (!c.background.length && bgTimer) {
      window.clearInterval(bgTimer);
      bgTimer = 0;
    }
    const key = `${c.sid}|${c.stopping ? 1 : 0}|${c.background.map((b) => b.id + b.description + minutes(b)).join("\u0000")}`;
    if (key === bgKey) return;
    bgKey = key;
    const kindOf = (b: { kind: string }) => (b.kind.includes("agent") ? t("agente") : b.kind.includes("bash") || b.kind.includes("shell") ? t("comando") : t("lavoro"));
    // How long it runs and, past 10 minutes, a click to ask how far it got
    // (17 Nov 2026: a job ended unseen, «credo che ti sei bloccato» 23 min later).
    const ask = (b: { id: string; description: string }) => {
      const q = t("A che punto è il lavoro in background «{name}» (id {id})? Guarda il suo output e dimmelo.", { name: b.description || b.id, id: b.id });
      if (c.sending) c.queue.push(q);
      else void submit(q, c);
      State.notify();
    };
    const rows = c.background.map((b) => h("div", { class: "chat-queued" },
      h("span", { class: "chat-bg-dot" }),
      h("span", { class: "chat-queued-tag", text: kindOf(b) }),
      h("span", { class: "chat-queued-text", text: b.description || b.id, title: b.description || b.id }),
      minutes(b) >= 1 ? h("span", { class: "chat-bg-time", text: t("da {n} min", { n: minutes(b) }) }) : null,
      minutes(b) >= 10 ? h("button", { class: "chat-queued-btn", text: t("A che punto è?"), title: t("Chiedi a che punto è questo lavoro"), onclick: () => ask(b) }) : null,
      h("button", { class: "chat-queued-btn", text: "✕", title: t("Chiedi di fermare solo questo lavoro"),
        onclick: () => {
          const ask = t("Ferma il lavoro in background «{name}» (id {id}) con TaskStop e dimmi a che punto era.", { name: b.description || b.id, id: b.id });
          if (c.sending) c.queue.push(ask);
          else void submit(ask, c);
          State.notify();
        } })));
    if (rows.length) {
      rows.unshift(h("div", { class: "chat-bg-head" },
        h("span", { text: t("In background: {n}. Il risultato arriva qui.", { n: c.background.length }) }),
        h("button", { class: "chat-queued-btn", text: t("Ferma tutto"), title: t("Ferma tutti i lavori in background di questa conversazione"),
          onclick: () => {
            c.background = [];
            c.working = false;
            if (!c.sending) c.streamed = "";
            void Bridge.chatStop(c.sid);
            State.notify();
          } })));
    }
    bgRow.replaceChildren(...rows);
    bgRow.style.display = rows.length ? "" : "none";
    onHeightChange();
  }

  let savedQueues = "";
  function renderQueue() {
    // Every conversation's line, also the ones not on screen: saved when it changes.
    const all = State.chats.flatMap((x) => x.queue);
    const allKey = all.join("\u0000");
    if (allKey !== savedQueues) {
      savedQueues = allKey;
      saveQueues(all);
    }
    const c = State.chat;
    const unread = c.sending ? (c.steerWaiting ?? 0) : 0;
    const key = `${c.sid}|${c.sending ? 1 : 0}|${unread}|${c.queue.join("\u0000")}`;
    if (key === queueKey) return;
    queueKey = key;
    const waiting = unread > 0 ? [h("div", { class: "chat-queued" },
      h("span", { class: "chat-queued-tag", text: t("non ancora letto") }),
      h("span", { class: "chat-queued-text", text: t("Claude lo legge appena finisce il passo in corso (un comando può durare a lungo)."),
        title: t("Claude Code legge i messaggi tra un passo e l'altro: finché un comando o uno strumento lavora, il messaggio aspetta.") }),
      h("button", { class: "chat-queued-btn now", text: t("Ferma e rispondi"),
        title: t("Ferma il passo in corso e manda subito questo messaggio"),
        onclick: () => {
          if (!c.sending || c.stopping) return;
          takeBackUnread(c);
          c.stopping = true;
          void Bridge.chatStop(c.sid);
          State.notify();
        } }))] : [];
    queueRow.replaceChildren(...waiting, ...c.queue.map((text, i) => h("div", { class: "chat-queued" },
      h("span", { class: "chat-queued-tag", text: t("in attesa") }),
      h("span", { class: "chat-queued-text", text, title: text }),
      h("button", { class: "chat-queued-btn now", text: t("Invia subito"),
        title: !c.sending ? t("Manda subito questo messaggio") : canSteer(c) ? t("Claude lo legge subito, senza fermare il lavoro in corso") : t("Ferma la risposta e manda subito questo messaggio"),
        onclick: () => sendNow(i) }),
      h("button", { class: "chat-queued-btn", text: t("Modifica"), title: t("Rimetti il messaggio nel campo"),
        onclick: () => {
          const [back] = c.queue.splice(i, 1);
          if (back == null) return;
          const now = input.value.trim();
          setInput(now ? `${back}\n${now}` : back);
          State.notify();
          input.focus();
        } }),
      h("button", { class: "chat-queued-btn", text: "✕", title: t("Togli dalla coda"),
        onclick: () => { c.queue.splice(i, 1); State.notify(); onHeightChange(); } }))));
    queueRow.style.display = c.queue.length || waiting.length ? "" : "none";
    onHeightChange();
  }

  /** The button: «Ferma» while it answers with an empty field, else «Invia» (in the queue while it answers). */
  function updateSendBtn() {
    const c = State.chat;
    const stopMode = (c.sending || c.working) && !c.session && !input.value.trim() && !(c.working && !c.sending && c.attach.length);
    const mode = stopMode ? "stop" : "send";
    if (send.dataset.mode !== mode) {
      send.dataset.mode = mode;
      send.classList.toggle("stop", stopMode);
      if (!stopMode) send.replaceChildren(planeIcon(14));
      else {
        // Sent: the plane flies off first, then «Ferma» takes its place.
        playIcon(send);
        window.setTimeout(() => {
          if (send.dataset.mode === "stop") send.replaceChildren(svg(ICONS.stop, 12));
        }, ICON_PLAY_MS);
      }
    }
    tip(send, stopMode ? t("Ferma") : c.sending ? t("Metti in coda: parte a fine risposta (Ctrl+Invio: subito)") : t("Invia"));
  }

  /** «Rigenera»: the last question asked again, its answer forgotten. */
  async function regenerate() {
    const c = State.chat;
    if (c.sending) return;
    const list = c.history;
    const u = list.map((m) => m.role === "user").lastIndexOf(true);
    if (u < 0) return;
    const question = list[u].content;
    const keep = list.slice(0, u);
    // «Chiedi al motore» after an answer of «Solo EasyIsland»: this time the engine.
    if (c.onlyEasy && list[list.length - 1]?.direct) c.engineOnce = true;
    c.history = keep;
    renderedCount = -1;
    await Bridge.chatRewind(c.sid, lines(keep));
    await submit(question);
  }

  /** «⑂ Dirama da qui» (as LibreChat and TypingMind fork a chat): a new conversation up to this answer. */
  async function fork(index: number) {
    const c = State.chat;
    if (c.sending) return;
    const keep = c.history.slice(0, index + 1);
    c.history = keep;
    c.logId = null;
    c.alts = [];
    renderedCount = -1;
    await Bridge.chatFork(c.sid, lines(keep));
    flash(`⑂ ${t("Nuova conversazione da qui: quella di prima resta nella cronologia")}`);
    Sound.play("blip");
    State.notify();
    input.focus();
  }

  /** "/" → an assistant: a new conversation with its engine and instructions. */
  async function useAssistant(a: ChatAssistant) {
    startOver();
    const c = State.chat;
    await Bridge.chatReset(c.sid);
    c.assistant = a;
    if (a.engine && CHAT_ENGINES.some((e) => e.id === a.engine)) {
      c.engineOverride = a.engine === State.settings.chatEngine ? null : (a.engine as ChatEngine);
    }
    await Bridge.chatPersona(c.sid, a.instructions);
    chipRow.dataset.label = "";
    flash(`${a.icon || "🤖"} ${t("Assistente {n}: scrivi la domanda", { n: a.name })}`);
    State.notify();
    input.focus();
  }

  function dropAssistant() {
    State.chat.assistant = null;
    void Bridge.chatPersona(State.chatSid, null);
    chipRow.dataset.label = "";
    State.notify();
  }

  // ── 🎤 dictation ──
  let recorder: MediaRecorder | null = null;
  let chunks: Blob[] = [];
  async function dictate() {
    if (recorder) {
      recorder.stop();
      return;
    }
    const service = (State.settings.integrationConfig as { telegramVoice?: string }).telegramVoice;
    if (!service) {
      // No service: Windows' dictation writes in the field itself.
      input.focus();
      try {
        await Bridge.chatDictateWindows();
      } catch (err) {
        flash(String(err).replace(/^Error:\s*/, ""));
      }
      return;
    }
    try {
      // Said before the microphone turns on, so "davanti al cliente" does not hide the island.
      await Bridge.chatDictation(true);
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      chunks = [];
      const rec = new MediaRecorder(stream);
      recorder = rec;
      rec.ondataavailable = (e) => { if (e.data.size) chunks.push(e.data); };
      rec.onstop = async () => {
        stream.getTracks().forEach((tr) => tr.stop());
        // Windows marks the microphone free a moment after the tracks stop.
        window.setTimeout(() => void Bridge.chatDictation(false), 3000);
        recorder = null;
        mic.classList.remove("on");
        mic.replaceChildren(micIcon());
        const blob = new Blob(chunks, { type: rec.mimeType || "audio/webm" });
        if (!blob.size) return;
        flash(t("Trascrivo…"), true);
        try {
          const bytes = Array.from(new Uint8Array(await blob.arrayBuffer()));
          const words = (await Bridge.chatTranscribe(bytes, (rec.mimeType || "audio/webm").split(";")[0])).trim();
          flash("");
          if (words) {
            const before = input.value.trimEnd();
            setInput(`${before}${before ? " " : ""}${words}`);
            input.focus();
          } else flash(t("Non ho sentito parole."));
        } catch (err) {
          flash(String(err).replace(/^Error:\s*/, ""));
        }
      };
      rec.start();
      mic.classList.add("on");
      mic.replaceChildren(svg(ICONS.stop, 11));
      flash(t("Parla… clic su ■ per finire"), true);
    } catch (err) {
      recorder = null;
      void Bridge.chatDictation(false);
      flash(t("Microfono non disponibile: {e}", { e: String(err).replace(/^\w*Error:\s*/, "") }));
    }
  }

  /** «@» in the field (Raycast's @ menu): what to add to the question. */
  function mentions(word: string): Slash[] {
    const top: Slash[] = [
      { name: "appunti", hint: t("Il testo o l'immagine copiati"), run: () => void mentionClipboard() },
      { name: "finestra", hint: t("La foto di una finestra aperta"), run: () => void mentionWindows() },
      { name: "vassoio", hint: t("Un file del Vassoio"), run: () => void mentionTray() },
      { name: "file", hint: t("Uno o più file dal PC"), run: () => void pick(false) },
      { name: "cartella", hint: t("Un'intera cartella"), run: () => void pick(true) },
    ];
    return top.filter((c) => c.name.startsWith(word.toLowerCase()));
  }

  /** The "@word" being typed at the end of the field is replaced by nothing. */
  function dropMention() {
    setInput(input.value.replace(/(^|\s)@\S*$/, "$1"));
  }

  async function mentionClipboard() {
    dropMention();
    const pic = await Bridge.clipboardPicture().catch(() => null);
    if (pic) {
      State.addAttachments([{ name: pic.name, path: pic.path }]);
      Sound.play("approve");
      State.notify();
      return;
    }
    const text = (await Bridge.clipboardText().catch(() => null))?.trim();
    if (!text) {
      flash(t("Negli appunti non c'è niente da allegare."));
      return;
    }
    textAttach = { label: t("Testo copiato"), text };
    chipRow.dataset.label = "";
    Sound.play("approve");
    State.notify();
  }

  async function mentionWindows() {
    const list = (await Bridge.recordWindows()).slice(0, 8);
    if (!list.length) {
      dropMention();
      flash(t("Nessuna finestra da fotografare."));
      return;
    }
    subMenu = list.map((w) => ({
      name: (w.appName || t("Finestra")).toLowerCase(),
      hint: w.title,
      run: () => {
        dropMention();
        void Bridge.windowShot(w.id)
          .then((f) => {
            State.addAttachments([{ name: f.name, path: f.path }]);
            Sound.play("approve");
            State.notify();
          })
          .catch((err) => flash(String(err).replace(/^Error:\s*/, "")));
      },
    }));
    renderMenu();
  }

  async function mentionTray() {
    const files = ((await Bridge.inboxList()) ?? []).sort((a, b) => b.at - a.at).slice(0, 8);
    if (!files.length) {
      dropMention();
      flash(t("Il Vassoio è vuoto."));
      return;
    }
    subMenu = files.map((f) => ({
      name: f.name,
      hint: "",
      run: () => {
        dropMention();
        State.addAttachments([{ name: f.name, path: f.path }]);
        Sound.play("approve");
        State.notify();
      },
    }));
    renderMenu();
  }

  /** «Modifica»: the question back in the field; sending it starts over from there. */
  /** «⟲ File»: what changed from this question on, then a second click restores it. */
  let restoreAsk: { sid: string; at: number; until: number } | null = null;
  async function restoreFiles(index: number) {
    const c = State.chat;
    const list = (await Bridge.chatFilesSince(c.sid, index)) ?? [];
    if (!list.length) {
      flash(t("Nessun file cambiato da Claude Code da questa domanda in poi (i comandi non contano)."));
      return;
    }
    const ask = restoreAsk;
    if (!ask || ask.sid !== c.sid || ask.at !== index || Date.now() > ask.until) {
      restoreAsk = { sid: c.sid, at: index, until: Date.now() + 8000 };
      const names = list.map(([p, del]) => `${folderName(p)}${del ? ` (${t("da eliminare")})` : ""}`).join(", ");
      flash(t("Ripristino {n} file: {names}. Clic di nuovo su ⟲ File per confermare.", { n: list.length, names }));
      return;
    }
    restoreAsk = null;
    try {
      const n = await Bridge.chatFilesRestore(c.sid, index);
      flash(t("{n} file come prima di questa domanda.", { n }));
      Sound.play("finish");
    } catch (e) {
      flash(String(e).replace(/^Error:\s*/, ""));
    }
  }

  function edit(index: number) {
    if (State.chat.sending) return;
    editing = index;
    setInput(State.chatHistory[index]?.content ?? "");
    flash(`✎ ${t("Stai modificando la domanda: invia per ripartire da lì, la risposta di prima resta (‹ › sotto la domanda) · Esc annulla")}`, true);
    input.focus();
    input.setSelectionRange(input.value.length, input.value.length);
  }

  function cancelEdit() {
    editing = null;
    setInput("");
    flash("");
  }

  async function copyText(text: string, btn: HTMLButtonElement) {
    try {
      await navigator.clipboard.writeText(text);
      btn.textContent = t("Copiato ✓");
    } catch {
      btn.textContent = t("Copia non riuscita");
    }
    window.setTimeout(() => { btn.textContent = t("Copia"); }, 1400);
  }

  /** «Esegui» under a command the chat offered: runs it once, the result goes under the answer. */
  async function runCommand(m: ChatMessage, cmd: ChatCommand, btn: HTMLButtonElement) {
    btn.disabled = true;
    let line: string;
    try {
      const out = await Bridge.chatCommandRun(cmd.tool, cmd.args);
      line = `✓ ${out || t("Fatto.")}`;
    } catch (err) {
      line = `✗ ${err instanceof Error ? err.message : String(err)}`;
    }
    m.commandDone = true;
    m.content = `${m.content}\n\n${line}`;
    renderedCount = -1;
    State.notify();
  }

  /** 👍 / 👎 (votes.rs): pressed again, taken back. EasyIsland says what it learnt. */
  async function giveVote(m: ChatMessage, index: number, v: 1 | -1) {
    const q = State.chatHistory.slice(0, index).reverse().find((x) => x.role === "user");
    if (!q) return;
    const next = m.vote === v ? 0 : v;
    m.vote = next || undefined;
    renderedCount = -1;
    Sound.play("blip");
    State.notify();
    const said = await Bridge.chatVote(q.content, m.content, m.engine ?? "", !!m.direct, m.memory ?? [], next);
    if (said) flash(said);
  }

  /** Copia under every message, Rigenera under the last answer, Modifica under a question. */
  function withActions(row: HTMLElement, m: ChatMessage, index: number, last: boolean): HTMLElement {
    // A question changed with «Modifica»: its versions, ‹ 2/3 › beside it.
    const alts = State.chat.alts;
    if (alts?.length && m.role === "user" && !m.steered) {
      const at = lines(State.chatHistory.slice(0, index)).length;
      const alt = alts.find((a) => a.at === at && a.versions.length > 1);
      if (alt) {
        const busy = State.chat.sending;
        const go = (k: number) => h("button", {
          class: "msg-alt-btn", text: k < alt.shown ? "‹" : "›",
          title: k < alt.shown ? t("Versione precedente di questa domanda") : t("Versione successiva di questa domanda"),
          disabled: busy || k < 0 || k >= alt.versions.length, onclick: () => void showVersion(alt, k),
        });
        row.append(h("div", { class: "msg-alts", title: t("Questa domanda è stata modificata: ogni versione con le sue risposte") },
          go(alt.shown - 1), h("span", { text: `${alt.shown + 1}/${alt.versions.length}` }), go(alt.shown + 1)));
      }
    }
    const bar = h("div", { class: `msg-actions${last ? " last" : ""}` });
    const copy = h("button", { class: "msg-act", text: t("Copia") }) as HTMLButtonElement;
    copy.addEventListener("click", () => void copyText(m.content, copy));
    bar.append(copy);
    const own = !State.chatSession && !State.chat.sending;
    if (own && m.role === "user") {
      bar.append(h("button", { class: "msg-act", text: t("Modifica"), onclick: () => edit(index) }));
      if (State.settings.chatTerminal === true) {
        bar.append(h("button", { class: "msg-act", title: t("Riporta i file cambiati da questa domanda in poi com'erano prima (come in Claude Desktop); la conversazione resta"), text: `⟲ ${t("File")}`, onclick: () => void restoreFiles(index) }));
      }
    }
    if (own && last && m.role === "assistant" && m.command && !m.commandDone) {
      const cmd = m.command;
      const run = h("button", { class: "msg-act msg-run", title: `${cmd.label} (${t("Invio")})`, text: `▶︎ ${t("Esegui")}` }) as HTMLButtonElement;
      run.addEventListener("click", () => void runCommand(m, cmd, run));
      bar.append(run);
    }
    // Antigravity without its hooks (antigravity.rs): straight to where they are installed.
    if (m.role === "assistant" && /Agenti di codice → Antigravity|Coding agents → Antigravity/.test(m.content)) {
      bar.append(h("button", { class: "msg-act", text: `🔌 ${t("Installa gli hook di Antigravity")}`, onclick: () => void Bridge.openSettingsAt("claude", "agent-antigravity") }));
    }
    if (own && last && m.role === "assistant" && m.direct) {
      // The same question again goes to the engine, and that recipe stops answering by itself (router.rs).
      bar.append(h("button", { class: "msg-act", title: t("EasyIsland ha risposto da solo con i dati delle domande simili: chiedi al motore, e per questo tipo di domanda risponderà sempre il motore"), text: `⚡ ${t("Chiedi al motore")}`, onclick: () => void regenerate() }));
    } else if (own && last && m.role === "assistant" && !m.reviewer) {
      bar.append(h("button", { class: "msg-act", text: `↻ ${t("Rigenera")}`, onclick: () => void regenerate() }));
    }
    if (own && m.role === "assistant" && !last) {
      bar.append(h("button", { class: "msg-act", title: t("Una conversazione nuova che parte da qui; questa resta nella cronologia"), text: `⑂ ${t("Dirama da qui")}`, onclick: () => void fork(index) }));
    }
    if (!State.chatSession && m.role === "assistant" && !m.reviewer && !m.content.endsWith(`⏹ ${t("Fermato.")}`)) {
      for (const [v, icon, hint] of [[1, "👍", t("Risposta giusta: EasyIsland se lo ricorda per le domande simili")], [-1, "👎", t("Risposta sbagliata: EasyIsland non la ripete per le domande simili")]] as [1 | -1, string, string][]) {
        bar.append(h("button", { class: `msg-act vote${m.vote === v ? " on" : ""}`, title: hint, text: icon, onclick: () => void giveVote(m, index, v) }));
      }
    }
    if (m.role === "assistant" && m.meaning?.length) bar.append(meaningMark(m.meaning));
    if (m.role === "assistant" && m.usage) bar.append(usageMark(m.usage));
    row.classList.add("with-actions");
    row.append(bar);
    // What this answer put in the memory: «Condividi» with the group (src/memory/share.ts).
    if (m.role === "assistant" && m.saved?.length) {
      const box = h("div", { class: "msg-share-box" });
      for (const s of m.saved) {
        const label = s.kind === "pagina" ? t("Condividi la pagina «{l}»", { l: s.label }) : t("Condividi la nota «{l}»", { l: s.label });
        const b = shareButton(s.kind, s.key, box, `🔗 ${label}`);
        if (b) {
          // A note's label is its whole text: one cut line, all of it in the tooltip.
          b.classList.add("msg-act", "msg-share");
          b.title = label;
          bar.append(b);
        }
      }
      row.append(box);
    }
    return row;
  }

  /**
   * The answer a second opinion is about: the last one not written by a
   * reviewer, with its question and engine (none for a session's copy or a
   * stopped answer).
   */
  function reviewable(): { question: string; answer: string; engine: string } | null {
    const list = State.chatHistory;
    const i = list.map((m) => m.role === "assistant" && !m.reviewer).lastIndexOf(true);
    const a = list[i];
    if (!a?.engine || a.content.endsWith(`⏹ ${t("Fermato.")}`)) return null;
    const q = list.slice(0, i).reverse().find((m) => m.role === "user");
    return q ? { question: q.content, answer: a.content, engine: a.engine } : null;
  }

  /** «⇄ Seconda opinione»: another engine reviews the last answer (second.rs). */
  async function secondOpinion(engine: ChatEngine) {
    const target = reviewable();
    const c = State.chat;
    if (!target || c.sending) return;
    const name = CHAT_ENGINES.find((e) => e.id === engine)?.name ?? engine;
    c.sending = true;
    c.stopping = false;
    stick = true;
    Sound.play("send");
    State.stateOverride = "thinking";
    State.notify();
    onHeightChange();
    c.streamed = "";
    c.step = undefined;
    try {
      const text = await Bridge.chatSecond(c.sid, engine, target.engine, target.question, target.answer);
      c.history.push({ id: nextId++, role: "assistant", content: text, reviewer: name });
      Sound.play("finish");
    } catch (err) {
      if (c.stopping) {
        const soFar = c.streamed.trim();
        c.history.push({ id: nextId++, role: "assistant", content: `${soFar ? soFar + "\n\n" : ""}⏹ ${t("Fermato.")}`, reviewer: name });
        Sound.play("blip");
        return;
      }
      const message = String(err).replace(/^Error:\s*/, "");
      if (c === State.chat) {
        State.noteMessage = message;
        State.view = "note";
      } else {
        c.history.push({ id: nextId++, role: "assistant", content: `⚠ ${message}`, reviewer: name });
      }
      Sound.play("error");
    } finally {
      c.sending = false;
      c.stopping = false;
      c.streamed = "";
      if (c !== State.chat && leadOf(c) !== leadOf(State.chat)) c.unread = true;
      if (!State.chats.some((x) => x.sending || x.working)) State.stateOverride = null;
      streamEl = null;
      renderedCount = -1;
      State.notify();
      onHeightChange();
      if (c === State.chat) focusIfFree();
    }
  }

  /** The button under the last answer, and its menu of the other engines. */
  function secondRow(): HTMLElement {
    const menu = h("div", { class: "second-menu" });
    menu.style.display = "none";
    const btn = h("button", { class: "second-btn", title: t("Un altro motore controlla quest'ultima risposta"), text: `⇄ ${t("Seconda opinione")}` }) as HTMLButtonElement;
    btn.addEventListener("click", async () => {
      if (menu.style.display !== "none") {
        menu.style.display = "none";
        onHeightChange();
        return;
      }
      const first = reviewable()?.engine;
      const list = (await readyEngines()).filter((e) => e.id !== first);
      clear(menu);
      for (const e of list) {
        menu.append(h("button", {
          class: "engine-item", title: e.hint,
          text: engineLabel({ ...State.settings, chatEngine: e.id }),
          onclick: () => void secondOpinion(e.id),
        }));
      }
      if (!list.length) menu.append(h("div", { class: "engine-note", text: t("Nessun altro motore pronto: Impostazioni → Chat") }));
      menu.style.display = "";
      log.scrollTop = log.scrollHeight;
      onHeightChange();
    });
    return h("div", { class: "chat-row second-row" }, btn, menu);
  }

  /**
   * «Nuova chat»: a conversation with messages stays open in the sidebar (its
   * engine goes on) and a new one takes the screen; an empty one starts over.
   */
  function startOver() {
    if (overlay) showSide(false);
    if (State.chat.history.length || State.chat.sending || panesOf(State.chat).length > 1) {
      openNew();
    } else {
      const c = State.chat;
      c.text = null;
      c.window = null;
      c.attach = [];
      c.session = null;
      // An engine picked in the menu was for that conversation only; "Automatica" starts on (Edoardo, 12 Nov 2026).
      c.engineOverride = null;
      c.auto = true;
      c.free = false;
      c.mode = "";
      c.model = null;
      c.fast = false;
      c.agents = false;
      c.heavyWarned = false;
      c.desktop = false;
      c.assistant = null;
      c.folder = null;
      c.logId = null;
      void Bridge.chatReset(c.sid);
    }
    State.droppedFile = null;
    State.promptContext = null;
    editing = null;
    textAttach = null;
    flash("");
    Sound.play("blip");
    State.notify();
    onHeightChange();
    setInput("");
    input.focus();
  }

  /**
   * A long answer (over LONG_TURN) ended where it is not seen (another tab,
   * the island shut, the PC on something else): a notice that opens it.
   */
  function doneNotice(c: ChatSessionState, began: number, ok: boolean) {
    if (Date.now() - began < LONG_TURN) return;
    const seen = c === State.chat && (isPopped("chat") || (State.mode === "expanded" && State.view === "prompt" && document.hasFocus()));
    if (seen) return;
    const first = c.history.find((m) => m.role === "user")?.content ?? "";
    const go = () => {
      if (!State.chats.includes(c)) return;
      actions.setView("prompt");
      window.setTimeout(() => switchTo(c.sid), 60);
    };
    Notices.push({
      key: `chat:${c.sid}`,
      icon: ok ? "💬" : "⚠️",
      title: ok ? t("Risposta pronta") : t("La risposta si è fermata con un errore"),
      text: first ? shortTitle(first) : undefined,
      level: ok ? "ok" : "warn",
      actions: [{ label: t("Apri"), run: go }],
      open: go,
    });
  }

  /** What stays of the conversation leaving the screen: the field's text. An empty one goes. */
  function leave() {
    const c = State.chat;
    c.draft = input.value;
    keepDraft(c, c.draft);
    // A new conversation with only something written in the field stays open with it.
    if (!c.draft.trim() && !c.history.length && !c.sending && !c.text && !c.window && !c.attach.length && !c.session && !c.assistant && panesOf(c).length === 1 && State.chats.length > 1) {
      closeChat(c);
    }
  }

  /** The conversation `c` on screen: its messages, its field, its buttons. */
  function show(c: ChatSessionState) {
    State.chatSid = c.sid;
    // The tips read the Anteprima of this conversation: once it is its own.
    void Bridge.previewScope(c.sid).then(() => refreshTips(true));
    c.unread = false;
    c.at = Date.now();
    editing = null;
    textAttach = null;
    subMenu = null;
    setInput(c.draft);
    flash("");
    renderedCount = -1;
    stick = true;
    chipRow.dataset.label = "";
    attachRow.dataset.key = "";
    State.notify();
    onHeightChange();
    renderSide();
  }

  function switchTo(sid: string) {
    if (overlay) showSide(false);
    if (sid === State.chatSid) return;
    const c = State.chats.find((x) => x.sid === sid);
    if (!c) return;
    leave();
    show(c);
    Sound.play("blip");
    input.focus();
  }

  /** A new empty conversation on screen; past MAX_OPEN_CHATS the least used idle one closes. */
  function openNew(): ChatSessionState {
    leave();
    const c = newChatSession();
    State.chats.push(c);
    show(c);
    const idle = State.chats
      .filter((x) => x !== c && !x.mateOf && !panesOf(x).some((y) => y.sending || State.pendingApproval?.chatSid === y.sid))
      .sort((a, b) => a.at - b.at);
    while (State.chats.filter((x) => !x.mateOf).length > MAX_OPEN_CHATS && idle.length) closeChat(idle.shift()!);
    return c;
  }

  /** «/oggi», «/domani»: the day gathered by the engine with EasyIsland's tools. */
  async function day(tomorrow: boolean) {
    const prompt = await Bridge.chatDayPrompt(tomorrow);
    await submit(prompt || (tomorrow ? t("Com'è la mia giornata di domani?") : t("Com'è la mia giornata di oggi?")));
  }

  /** «/ricorda …»: a note in the chat's memory (memory.rs), no model asked. */
  async function remember(text: string) {
    if (!text.trim()) {
      flash(t("Scrivi cosa ricordare dopo /ricorda"));
      return;
    }
    try {
      flash(`🧠 ${await Bridge.memoryNote(text)}`);
      Sound.play("finish");
    } catch (err) {
      flash(String(err).replace(/^Error:\s*/, ""));
    }
  }

  /** A skill's «/command»: its instructions, then the words after it, to the engine. */
  async function useSkill(sk: Skill, arg: string) {
    try {
      await submit(await Bridge.skillPrompt(sk.id, arg));
    } catch (err) {
      flash(String(err).replace(/^Error:\s*/, ""));
    }
  }

  /** «/compito …»: a task (tasks.rs) that starts now; it shows up in Agenti. */
  async function newTask(goal: string) {
    if (!goal.trim()) {
      flash(t("Scrivi l'obiettivo dopo /compito"));
      return;
    }
    try {
      const task = await Bridge.taskNew("", goal, "", "");
      flash(`✓ ${t("Compito «{title}» in coda: lo segui in Agenti", { title: task.title })}`);
      Sound.play("finish");
    } catch (err) {
      flash(String(err).replace(/^Error:\s*/, ""));
    }
  }

  /** «Esporta»: the conversation as Markdown in the Vassoio. */
  async function exportChat() {
    if (!State.chatHistory.length) {
      flash(t("Niente da esportare: la conversazione è vuota."));
      return;
    }
    const firstQ = State.chatHistory.find((m) => m.role === "user")?.content ?? t("Chat");
    const title = firstQ.split(/\s+/).join(" ").slice(0, 60);
    try {
      const f = await Bridge.chatExport(title, lines(State.chatHistory));
      flash(`⤓ ${t("Esportata nel Vassoio: {name}", { name: f.name })}`);
      Sound.play("finish");
    } catch (err) {
      flash(String(err).replace(/^Error:\s*/, ""));
    }
  }

  /**
   * An attached picture: its thumbnail, and ✎ to mark what to look at before
   * it goes (chat-mark.ts); the marked copy takes its place in the question.
   */
  function dressPicture(chip: HTMLElement, a: Attached) {
    const open = async () => {
      const marked = await markImage(chatBody, a);
      if (marked) {
        State.chatAttach = State.chatAttach.map((x) => (x === a ? marked : x));
        Sound.play("approve");
        State.notify();
      }
      input.focus();
    };
    const icon = chip.querySelector(".attach-icon");
    void Bridge.fileThumb(a.path).then((src) => {
      if (src && icon?.isConnected) icon.replaceWith(h("img", { class: "attach-thumb", src, alt: "" }));
    });
    chip.querySelector(".attach-del")?.before(h("button", { class: "attach-mark", title: t("Segna cosa guardare: riquadro, freccia, oscura"), text: "✎", onclick: () => void open() }));
  }

  /** Ctrl+V with files and folders copied in Explorer, or a picture: they all join the question. */
  async function pasteFile() {
    try {
      const list = await Bridge.chatPaste();
      if (!list.length) return;
      State.addAttachments(list);
      Sound.play("approve");
      State.notify();
      onHeightChange();
    } catch (err) {
      flash(String(err).replace(/^Error:\s*/, ""));
    }
  }

  /** 📎 or @file / @cartella: Windows' dialog, several at once. */
  async function pick(folders: boolean) {
    dropMention();
    try {
      const list = await Bridge.chatPick(folders);
      if (!list.length) return;
      State.addAttachments(list);
      Sound.play("approve");
      State.notify();
      onHeightChange();
      input.focus();
    } catch (err) {
      flash(String(err).replace(/^Error:\s*/, ""));
    }
  }

  function commands(): Slash[] {
    // Read again in the background (at most every 5 s): a skill saved meanwhile shows up the next time.
    if (Date.now() - skillsRead > 5000) {
      skillsRead = Date.now();
      void Bridge.skillsList().then((l) => {
        if (l) skillCache = l;
      });
    }
    const list: Slash[] = [
      { name: "nuova", hint: t("Nuova chat"), run: () => startOver() },
      // Second, so that «/» alone shows it.
      { name: "aiuto", hint: t("Cosa so fare: esempi da mettere nel campo"), run: () => toggleHelp(true) },
      { name: "cronologia", hint: t("Le conversazioni di prima"), run: () => void toggleHistory() },
      { name: "cerca", hint: t("Cerca nelle conversazioni di prima"), arg: true, run: (a) => void toggleHistory(a) },
      { name: "ricorda", hint: t("Salva una nota nella memoria della chat"), arg: true, run: (a) => void remember(a) },
      { name: "compito", hint: t("Un obiettivo che EasyIsland porta avanti da solo"), arg: true, run: (a) => void newTask(a) },
      { name: "memoria", hint: t("Apri la memoria della chat (MEMORIA.md)"), run: () => void Bridge.memoryOpen(false).catch((e) => flash(String(e))) },
      { name: "esporta", hint: t("La conversazione in Markdown, nel Vassoio"), run: () => void exportChat() },
      // The engine goes on from a summary (lib.rs is_compact; Claude Code's own /compact too).
      { name: "compatta", hint: t("Riassumi la conversazione per il motore: meno contesto, meno token"), run: () => {
        const c = State.chat;
        if (c.sending) c.queue.push("/compatta");
        else void submit("/compatta", c);
        State.notify();
      } },
      { name: "motore", hint: t("Cambia motore per questa chat"), run: () => void toggleEngineMenu() },
      { name: "oggi", hint: t("Il punto della mia giornata di oggi"), run: () => void day(false) },
      // The suppliers' portals (portals.rs): the list here, a search by the engine.
      { name: "portali", hint: t("I portali dei fornitori insegnati; con delle parole li cerca in tutti"), arg: true, run: (a) => void portalsCommand(a) },
      { name: "impara-portale", hint: t("Insegna alla chat a cercare sul portale aperto nell'Anteprima"), run: () => useTip({ label: "", prompt: t("Impara a cercare su questo portale: fai una ricerca di prova con {{un codice che ha}} e mostrami cosa trovi") }) },
      { name: "domani", hint: t("Il punto della mia giornata di domani"), run: () => void day(true) },
    ];
    const taken = new Set(list.map((c) => c.name));
    // The user's skills (skills.rs): «/resoconto-cliente Rossi» sends its instructions with the words.
    for (const sk of skillCache) {
      if (taken.has(sk.id)) continue;
      taken.add(sk.id);
      list.push({ name: sk.id, arg: true, hint: `📘 ${t("Abilità: {n}", { n: sk.name })}`, run: (a) => void useSkill(sk, a) });
    }
    // Claude Code's own commands, the user's (.claude/commands), skills and plugins, as Claude Desktop lists them.
    if (engineOf(State.chat) === "subscription") {
      if (Date.now() - claudeRead > 30_000) {
        claudeRead = Date.now();
        void Promise.resolve(Bridge.chatClaudeCommands()).then((l) => { if (l) claudeCommands = l; });
      }
      for (const name of claudeCommands) {
        if (taken.has(name)) continue;
        taken.add(name);
        list.push({ name, arg: true, hint: `✳ ${t("Comando di Claude Code")}`, run: (a) => {
          const text = a ? `/${name} ${a}` : `/${name}`;
          const c = State.chat;
          if (c.sending) c.queue.push(text);
          else void submit(text, c);
          State.notify();
        } });
      }
    }
    for (const a of State.settings.chatAssistants ?? []) {
      const name = slug(a.name);
      if (!name || taken.has(name)) continue;
      taken.add(name);
      list.push({ name, hint: `${a.icon || "🤖"} ${t("Assistente: {n}", { n: a.name })}`, run: () => void useAssistant(a) });
    }
    for (const a of State.settings.actions ?? []) {
      const name = slug(a.name);
      if (!name || taken.has(name)) continue;
      taken.add(name);
      // A saved prompt with {{fields}} (a prompt library with variables): in
      // the field to fill, Tab from one field to the next.
      if (a.kind === "prompt" && PLACEHOLDER.test(a.prompt)) {
        list.push({ name, hint: `${a.icon} ${t("Modello da completare: {n}", { n: a.name })}`, run: () => {
          setInput(a.prompt);
          selectPlaceholder(input, 0);
          flash(t("Completa i campi {{…}}: Tab passa al successivo"));
        } });
        continue;
      }
      list.push({ name, hint: `${a.icon} ${t("Azione rapida: {n}", { n: a.name })}`, run: () => actions.runAction(a) });
    }
    return list;
  }

  /** /portali: without words the list (no engine); with words, a search in all of them. */
  async function portalsCommand(words: string) {
    if (words) {
      const c = State.chat;
      const text = t("Cerca {q} in tutti i portali e confronta prezzi e disponibilità", { q: words });
      if (c.sending) c.queue.push(text);
      else void submit(text, c);
      State.notify();
      return;
    }
    const list = (await Bridge.portalsList()) ?? [];
    flash(list.length
      ? t("Portali: {l}. «/portali codice» li cerca tutti.", { l: list.map((p) => p.name).join(", ") })
      : t("Nessun portale insegnato: apri un portale nell'Anteprima e scrivi /impara-portale."), true);
  }

  /** The command typed in the field, if it is one: run it (true) or leave it to the engine. */
  function runSlash(text: string): boolean {
    const m = /^\/(\S+)(?:\s+([\s\S]*))?$/.exec(text);
    if (!m) return false;
    const cmd = commands().find((c) => c.name === m[1].toLowerCase());
    if (!cmd) return false;
    setInput("");
    cmd.run((m[2] ?? "").trim());
    return true;
  }

  /** The menu over the field while a command ("/") or an "@" is being typed. */
  function updateSlash() {
    subMenu = null;
    // The «/» was deleted by hand: what it set aside stays where it is.
    if (!input.value.startsWith("/")) slashStash = null;
    const m = /^\/(\S*)$/.exec(input.value);
    const at = /(?:^|\s)@(\S*)$/.exec(input.value);
    slashItems = State.chatSession ? []
      : m ? commands().filter((c) => c.name.startsWith(m[1].toLowerCase())).slice(0, 10)
        : at ? mentions(at[1])
          : [];
    menuPrefix = m ? "/" : "@";
    renderMenu();
  }

  let menuPrefix = "/";
  function renderMenu() {
    if (subMenu) {
      slashItems = subMenu;
      menuPrefix = "";
    }
    slashSel = Math.min(slashSel, Math.max(0, slashItems.length - 1));
    clear(slashMenu);
    slashItems.forEach((c, i) => {
      const row = h("button", { class: `slash-item${i === slashSel ? " on" : ""}` },
        h("b", { text: `${menuPrefix}${c.name}` }), h("span", { text: c.hint }));
      row.addEventListener("mousedown", (e) => {
        e.preventDefault();
        pickSlash(i);
      });
      slashMenu.append(row);
    });
    const show = slashItems.length > 0;
    const wasShown = slashMenu.style.display !== "none";
    if (wasShown !== show) {
      slashMenu.style.display = show ? "" : "none";
      onHeightChange();
    }
    if (show) placeMenuAboveComposer(slashMenu);
    recent.classList.toggle("under-menu", show || helpPanel.style.display !== "none");
  }

  function pickSlash(i: number) {
    const c = slashItems[i];
    if (!c) return;
    if (menuPrefix !== "/") {
      // "@…" and the second level run on their own; the field keeps the rest.
      subMenu = null;
      slashItems = [];
      renderMenu();
      c.run("");
      return;
    }
    const stash = slashStash;
    slashStash = null;
    if (c.arg) {
      setInput(`/${c.name} ${stash ?? ""}`);
      input.focus();
      return;
    }
    setInput("");
    c.run("");
    if (stash) setInput(stash);
  }

  /** Claude Code with its login, asked once per run (it starts a process). */
  let cliReady: Promise<boolean> | null = null;
  let serverReady: Promise<boolean> | null = null;

  /** Engines worth offering: the default and the one in use, then only the configured ones. */
  async function readyEngines(): Promise<typeof CHAT_ENGINES> {
    const s = State.settings;
    const out: typeof CHAT_ENGINES = [];
    for (const e of CHAT_ENGINES) {
      if (e.id === s.chatEngine || e.id === State.chatEngine) { out.push(e); continue; }
      if (e.id === "subscription") {
        cliReady ??= Bridge.claudeCliStatus().then((st) => !!st?.found && !!st.loggedIn);
        if (await cliReady) out.push(e);
        continue;
      }
      // «Server»: ready when this PC is linked to easymemory (its model is the account's).
      if (e.id === "server") {
        serverReady ??= Promise.resolve(Bridge.enginesReady()).then((l) => !!l?.find(([i]) => i === "server")?.[2]).catch(() => false);
        if (await serverReady) out.push(e);
        continue;
      }
      const hasModel = e.id === "api" || !!s.engineModels?.[e.id];
      const hasKey = !e.key || ((await Bridge.secretPresent(e.key)) ?? false);
      if (hasModel && hasKey) out.push(e);
    }
    return out;
  }

  async function toggleEngineMenu() {
    if (engineMenu.style.display !== "none") {
      engineMenu.style.display = "none";
      return;
    }
    const list = await readyEngines();
    clear(engineMenu);
    const close = () => { engineMenu.style.display = "none"; Sound.play("blip"); State.notify(); input.focus(); };
    // Engine: tiles, the default one marked under its name.
    const engineTiles: MenuTile[] = list.map((e) => ({
      label: engineLabel({ ...State.settings, chatEngine: e.id }),
      sub: e.id === State.settings.chatEngine ? t("predefinito") : undefined,
      hint: e.hint, on: e.id === State.chatEngine && !State.chat.onlyEasy, pick: () => pickEngine(e.id),
    }));
    // «Solo EasyIsland»: no engine, for zero tokens and to teach it with 👍 / 👎.
    engineTiles.push({
      label: t("Solo EasyIsland"), sub: t("senza motore"), on: State.chat.onlyEasy, pick: () => pickOnlyEasy(),
      hint: t("Nessun motore: risponde solo EasyIsland, dalla memoria, con le ricette e i comandi; se non sa, mostra le righe più vicine e «Chiedi al motore». Zero token"),
    });
    // «Continua sul server»: this conversation goes on on easymemory's agent, story and all.
    if (State.chat.history.length && State.chat.logId && State.chatEngine !== "server" && !State.chat.sending && list.some((e) => e.id === "server")) {
      engineTiles.push({
        label: `☁ ${t("Continua sul server")}`, on: false, pick: () => void toServer(),
        hint: t("La conversazione continua sull'agente di easymemory, con tutto quello che è stato detto (per Claude Code anche la sua sessione): da qui con il motore Server, dal pannello o dal telefono, anche a PC spento. Questa resta com'è."),
      });
    }
    engineMenu.append(menuHead(t("Motore"), t("Vale per questa chat. Predefinito, chiavi e modelli: Impostazioni → Chat")), menuTiles(engineTiles, 2));
    // Claude Code: how much it reasons (`--effort`), for this chat and the next ones.
    if (State.chatEngine === "subscription" && !State.chat.onlyEasy) {
      const now = effortOf(State.chat);
      engineMenu.append(
        menuHead(t("Impegno di Claude"), t("Più impegno: risposte più ragionate, ma più lente e più consumo. Vale da subito, anche a metà conversazione.")),
        effortGrid([
          // «Automatico» (auto_effort.rs): only for this conversation, never remembered for the next ones.
          {
            id: "auto",
            label: t("Automatico"),
            hint: t("A ogni messaggio EasyIsland sceglie l'impegno (basso, medio o alto) e accende i sotto-agenti quando il lavoro ha parti indipendenti. Solo per questa conversazione."),
            on: now === "auto",
            pick: () => pickEffort("auto"),
          },
          ...efforts().map(([id, label, hint]) => ({
            id, label, hint, on: id === now, pick: () => pickEffort(id),
          })),
        ]),
      );
      // The model for this conversation, as Claude Desktop's picker: the session goes on with it.
      const model = State.chat.model ?? "";
      engineMenu.append(
        menuHead(t("Modello di Claude"), t("Per questa conversazione: Claude continua la stessa sessione con il modello scelto.")),
        menuTiles(([["", t("Predefinito")], ["fable", "Fable"], ["opus", "Opus"], ["sonnet", "Sonnet"], ["haiku", "Haiku"]] as [string, string][]).map(([id, label]) => ({
          label, hint: id ? undefined : t("Quello delle Impostazioni"), on: id === model,
          pick: () => { State.chat.model = id || null; close(); },
        })), 5),
      );
      const switches = [menuSwitch(t("Fast mode"), t("Risposte più rapide con lo stesso modello; costa di più e richiede l'uso extra sull'account Claude"), State.chat.fast, () => { State.chat.fast = !State.chat.fast; close(); })];
      // Sub-agents (Claude Code's Agent tool): off unless turned on here, they start each from zero tokens.
      if (State.settings.chatTerminal === true) {
        switches.push(menuSwitch(t("Sotto-agenti"), t("Claude può affidare pezzi del lavoro a sotto-agenti in parallelo; ognuno riparte da capo e consuma molti token in più"), State.chat.agents, () => { State.chat.agents = !State.chat.agents; close(); }));
      }
      engineMenu.append(menuHead(t("Opzioni")), h("div", { class: "menu-switches" }, ...switches));
    }
    // «Server» (easymemory): the engine there, its effort and model, as Claude's
    // menu. The pick is "engine" or "engine:model" (server_agent.rs `split_pick`).
    if (State.chatEngine === "server" && !State.chat.onlyEasy) {
      const pick = State.chat.model ?? "";
      const [sEngine, sModel] = pick.includes(":") ? pick.split(/:(.*)/s, 2) : [pick || "claude", ""];
      const done = (v: string) => { State.chat.model = v; engineMenu.style.display = "none"; Sound.play("blip"); State.notify(); input.focus(); };
      engineMenu.append(
        menuHead(t("Motore sul server"), t("Con il tuo account collegato nel pannello di easymemory. Cambiarlo apre una conversazione nuova sul server.")),
        menuTiles(([["claude", "Claude Code"], ["codex", "Codex"], ["antigravity", "Antigravity"]] as [string, string][]).map(([id, label]) => ({ label, on: id === sEngine, pick: () => done(id) })), 3),
      );
      const effortBox = h("div", { class: "engine-models" });
      const modelBox = h("div", { class: "menu-tiles", style: "--cols: 2" });
      engineMenu.append(menuHead(t("Impegno")), effortBox, menuHead(t("Modello")), modelBox);
      const plainEfforts = () => {
        const now = effortOf(State.chat);
        effortBox.append(effortGrid(efforts().map(([id, label, hint]) => ({
          id, label: id ? label : t("Predefinito del modello"), hint, on: id === now, pick: () => pickEffort(id),
        }))));
      };
      modelBox.append(menuTile({ label: t("Predefinito del motore"), on: !sModel, pick: () => done(sEngine) }));
      void Promise.resolve(Bridge.chatModels("server", sEngine)).then((l) => {
        const ids = (l ?? []).map((m) => m.id);
        if (sEngine !== "antigravity") {
          plainEfforts();
          for (const id of ids) modelBox.append(menuTile({ label: id, hint: id, on: id === sModel, pick: () => done(`${sEngine}:${id}`) }));
          return;
        }
        // Antigravity, as on this PC: the effort is in the model's name
        // (`…-high`, agy refuses `--effort` with it): each model once, its efforts apart.
        const groups = agyGroups(ids);
        const [base, effort] = splitAgy(sModel);
        const group = groups.get(base);
        if (group && group.efforts.length) {
          effortBox.append(effortGrid(
            efforts().filter(([id]) => group.efforts.includes(id)).map(([id, label, hint]) => ({
              id, label, hint, on: id === effort, pick: () => done(`antigravity:${base}-${id}`),
            })),
          ));
        } else {
          plainEfforts();
        }
        for (const [b, g] of groups) {
          modelBox.append(menuTile({ label: g.label, hint: g.label, on: !!sModel && b === base, pick: () => done(`antigravity:${agySlug(b, g.efforts, effort || effortOf(State.chat))}`) }));
        }
      }).catch(() => plainEfforts());
    }
    // Antigravity: effort and model as Claude's. Its models carry the effort in
    // their name (`gemini-4-hydrogen-high`): the menu shows each model once and
    // its efforts apart, and the pair becomes the slug again.
    if (State.chatEngine === "antigravity" && !State.chat.onlyEasy) {
      const effortBox = h("div", { class: "engine-models" });
      const modelBox = h("div", { class: "menu-tiles", style: "--cols: 2" });
      engineMenu.append(
        menuHead(t("Impegno di Antigravity"), t("Più impegno: risposte più ragionate, ma più lente e più consumo. Solo per Antigravity, separato da quello di Claude.")), effortBox,
        menuHead(t("Modello di Antigravity"), t("Per questa conversazione: Antigravity continua la stessa conversazione con il modello scelto.")), modelBox,
      );
      const done = (model: string | null) => { State.chat.agyModel = model; engineMenu.style.display = "none"; Sound.play("blip"); State.notify(); input.focus(); };
      agyModels ??= Promise.resolve(Bridge.chatModels("antigravity", null)).then((l) => (l ?? []).map((m) => m.id)).catch(() => { agyModels = null; return []; });
      void agyModels.then((ids) => {
        const groups = agyGroups(ids);
        const chosen = State.chat.agyModel ?? "";
        const current = chosen || State.settings.engineModels?.antigravity || "";
        const [base, effort] = splitAgy(current);
        const group = groups.get(base);
        // Effort: the ones of the model in use; with no model, agy's own `--effort`.
        if (group && group.efforts.length) {
          effortBox.append(effortGrid(
            efforts().filter(([id]) => group.efforts.includes(id)).map(([id, label, hint]) => ({
              id, label, hint, on: id === effort,
              pick: () => { State.chat.agyEffort = id; State.settings.agyEffort = id; void Bridge.saveSettings(State.settings); done(`${base}-${id}`); },
            })),
          ));
        } else {
          // No model, a model without levels in its name, or no list: agy's own `--effort`.
          const now = effortOf(State.chat, "antigravity");
          effortBox.append(effortGrid(efforts().map(([id, label, hint]) => ({
            id, label: id ? label : t("Predefinito del modello"), hint: id ? hint : t("Quello del modello scelto"),
            on: id === now, pick: () => pickEffort(id, "antigravity"),
          }))));
        }
        // Model: each once; it keeps the effort picked, if it has it.
        modelBox.append(menuTile({ label: t("Predefinito"), hint: t("Quello delle Impostazioni"), on: !chosen, pick: () => done(null) }));
        for (const [b, g] of groups) {
          modelBox.append(menuTile({ label: g.label, hint: g.label, on: !!chosen && b === base, pick: () => done(agySlug(b, g.efforts, effort || State.settings.agyEffort || "")) }));
        }
        if (!groups.size) modelBox.after(h("div", { class: "engine-note", text: t("Elenco dei modelli non disponibile: controlla che agy sia installato e con il login.") }));
      });
    }
    engineMenu.style.display = "";
  }

  /** Antigravity's models, read once per run (`agy models` takes a few seconds). */
  let agyModels: Promise<string[]> | null = null;

  /** Antigravity's models by name without the effort, with the efforts each has. */
  function agyGroups(ids: string[]): Map<string, { label: string; efforts: string[] }> {
    const groups = new Map<string, { label: string; efforts: string[] }>();
    for (const id of ids) {
      const [base, effort] = splitAgy(id);
      const g = groups.get(base) ?? { label: agyLabel(base), efforts: [] };
      if (effort && !g.efforts.includes(effort)) g.efforts.push(effort);
      groups.set(base, g);
    }
    const order = efforts().map(([id]) => id);
    for (const g of groups.values()) g.efforts.sort((a, b) => order.indexOf(a) - order.indexOf(b));
    return groups;
  }

  /** The slug for a model and an effort: the one asked if it has it, else the closest. */
  function agySlug(base: string, have: string[], want: string): string {
    if (!have.length) return base;
    const order = efforts().map(([id]) => id);
    const at = order.indexOf(want || "medium");
    const best = have.reduce((a, b) => Math.abs(order.indexOf(b) - at) < Math.abs(order.indexOf(a) - at) ? b : a);
    return `${base}-${best}`;
  }

  /** Engines with Claude Code's modes and effort: Claude Code and Antigravity. */
  function hasModes(engine: string): boolean {
    return engine === "subscription" || engine === "antigravity" || engine === "server";
  }

  /** A tile of the engine menu (engines, models): a name, maybe a word under it. */
  interface MenuTile { label: string; sub?: string; hint?: string; on: boolean; pick: () => void }

  function menuTile(c: MenuTile): HTMLElement {
    return h("button", {
      type: "button", class: `effort-tile menu-tile${c.on ? " on" : ""}`, title: c.hint ?? "", "aria-pressed": c.on ? "true" : "false", onclick: c.pick,
    }, h("span", { class: "effort-lbl", text: c.label }), ...(c.sub ? [h("span", { class: "menu-sub", text: c.sub })] : []));
  }

  /** Tiles in a grid of `cols` columns. */
  function menuTiles(items: MenuTile[], cols: number): HTMLElement {
    return h("div", { class: "menu-tiles", style: `--cols: ${cols}` }, ...items.map(menuTile));
  }

  /** A section's name; what it does on hover (the notes under each section made the menu long). */
  function menuHead(text: string, hint?: string): HTMLElement {
    return h("div", { class: `engine-head${hint ? " has-hint" : ""}`, text, title: hint ?? "" });
  }

  /** An on/off option as a switch, its explanation on hover. */
  function menuSwitch(label: string, hint: string, on: boolean, toggle: () => void): HTMLElement {
    return h("button", { type: "button", class: `menu-switch${on ? " on" : ""}`, role: "switch", "aria-checked": on ? "true" : "false", title: hint, onclick: toggle },
      h("span", { class: "menu-switch-lbl", text: label }), h("span", { class: "menu-switch-track" }, h("span", { class: "menu-switch-knob" })));
  }

  const EFFORT_LEVELS: Record<string, number> = { low: 1, medium: 2, high: 3, xhigh: 4, max: 5 };

  /** Five ascending bars indicating the reasoning intensity of an effort level. */
  function effortBars(level: number): SVGSVGElement {
    const el = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    el.setAttribute("class", "effort-bars");
    el.setAttribute("viewBox", "0 0 20.4 12");
    el.setAttribute("width", "22");
    el.setAttribute("height", "13");
    el.setAttribute("aria-hidden", "true");
    const bars: [number, number, number][] = [
      [1, 7.7, 3.5],
      [5, 6.0, 5.2],
      [9, 4.4, 6.8],
      [13, 2.7, 8.5],
      [17, 1.0, 10.2],
    ];
    bars.forEach(([x, y, height], i) => {
      const r = document.createElementNS("http://www.w3.org/2000/svg", "rect");
      r.setAttribute("x", String(x));
      r.setAttribute("y", String(y));
      r.setAttribute("width", "2.4");
      r.setAttribute("height", String(height));
      r.setAttribute("rx", "1");
      r.setAttribute("class", i < level ? "effort-bar on" : "effort-bar");
      el.append(r);
    });
    return el;
  }

  /** Visual grid for the effort picker: top modes (Automatico / Predefinito) + intensity tiles. */
  function effortGrid(choices: { id: string; label: string; hint: string; on: boolean; pick: () => void }[]): HTMLElement {
    const modes = choices.filter((c) => !EFFORT_LEVELS[c.id]);
    const levels = choices.filter((c) => EFFORT_LEVELS[c.id]);
    const wrap = h("div", { class: "effort-block" });
    if (modes.length) {
      const row = h("div", { class: "effort-modes", "data-count": String(modes.length) });
      for (const c of modes) {
        const compact = modes.length > 1 && c.id === "";
        const text = compact ? t("Predefinito") : c.label;
        const title = compact ? `${c.label} — ${c.hint}` : c.hint;
        const ico = h("span", { class: "effort-ico" }, svg(c.id === "auto" ? ICONS.effortAuto : ICONS.sliders, 12));
        row.append(h("button", {
          type: "button",
          class: `effort-tile effort-mode${c.on ? " on" : ""}`,
          title,
          "aria-pressed": c.on ? "true" : "false",
          onclick: c.pick,
        }, ico, h("span", { class: "effort-lbl", text })));
      }
      wrap.append(row);
    }
    if (levels.length) {
      const grid = h("div", { class: "effort-levels", "data-count": String(levels.length) });
      for (const c of levels) {
        const level = EFFORT_LEVELS[c.id] ?? 1;
        grid.append(h("button", {
          type: "button",
          class: `effort-tile effort-lvl${c.on ? " on" : ""}`,
          "data-level": String(level),
          title: c.hint,
          "aria-pressed": c.on ? "true" : "false",
          onclick: c.pick,
        }, effortBars(level), h("span", { class: "effort-lbl", text: c.label })));
      }
      wrap.append(grid);
    }
    return wrap;
  }

  function efforts(): [string, string, string][] {
    return [
      ["", t("Predefinito di Claude Code"), t("Quello delle impostazioni di Claude Code o del modello")],
      ["low", t("Basso"), t("Veloce ed economico: domande semplici")],
      ["medium", t("Medio"), t("Il giusto per quasi tutto")],
      ["high", t("Alto"), t("Ragiona di più: lavori complessi")],
      ["xhigh", t("Molto alto"), t("Per i lavori lunghi e difficili")],
      ["max", t("Massimo"), t("Il più lento e costoso")],
    ];
  }

  /** A model picked for Claude Code, never the «Server» pick (`codex:…`, an engine name) left in the same chat. */
  function claudeModel(m: string | null | undefined): string | null {
    return m && !m.includes(":") && !["claude", "codex", "antigravity"].includes(m) ? m : null;
  }

  /** The chat's effort for that engine: Antigravity has its own, apart from Claude Code's. */
  function effortOf(c: ChatSessionState, engine = State.chatEngine): string {
    // Antigravity: a model with the level in its name has that one (agy drops `--effort`).
    if (engine === "antigravity") return splitAgy(c.agyModel ?? State.settings.engineModels?.antigravity ?? "")[1] || (c.agyEffort ?? State.settings.agyEffort ?? "");
    return c.effort ?? State.settings.cliEffort ?? "";
  }

  /** For this chat, and remembered for the next ones (each engine its own). */
  function pickEffort(id: string, engine = "subscription") {
    engineMenu.style.display = "none";
    if (engine === "antigravity") {
      State.chat.agyEffort = id;
      State.settings.agyEffort = id;
    } else {
      State.chat.effort = id;
      State.chat.autoEffort = null;
      // «Automatico» belongs to this conversation: the next ones keep the level picked before.
      if (id === "auto") {
        State.notify();
        return;
      }
      State.settings.cliEffort = id;
    }
    void Bridge.saveSettings(State.settings);
    State.notify();
  }

  /** «Progetto…»: where this conversation works; the default stays the folder of Impostazioni → Chat. */
  async function toggleFolderMenu() {
    if (engineMenu.style.display !== "none") {
      engineMenu.style.display = "none";
      return;
    }
    const recent = await Bridge.chatFolders().catch(() => [] as string[]);
    const own = State.chat.folder;
    const list = own && !recent.some((f) => f.toLowerCase() === own.toLowerCase()) ? [own, ...recent] : recent;
    clear(engineMenu);
    engineMenu.append(h("button", {
      class: `engine-item${own ? "" : " on"}`, title: State.settings.chatFolder || t("la tua cartella utente"), text: t("Cartella predefinita"),
      onclick: () => pickFolder(null),
    }));
    for (const f of list) {
      engineMenu.append(h("button", {
        class: `engine-item${f === own ? " on" : ""}`, title: f, text: folderName(f),
        onclick: () => pickFolder(f),
      }));
    }
    engineMenu.append(h("button", {
      class: "engine-item", text: t("Scegli una cartella…"),
      onclick: () => {
        engineMenu.style.display = "none";
        void Bridge.chatPickFolder(own ?? (State.settings.chatFolder || null))
          .then((f) => { if (f) pickFolder(f); })
          .catch((e) => flash(String(e).replace(/^Error:\s*/, "")));
      },
    }));
    // A git worktree on a branch of its own, as Claude Desktop gives a session: two chats never touch the same files.
    const base = own ?? (State.settings.chatFolder || null);
    if (base) {
      engineMenu.append(h("button", {
        class: "engine-item", title: t("Una copia del progetto con un suo branch (git worktree) in .claude\\worktrees: questa chat lavora lì senza toccare i file degli altri"),
        text: t("Copia separata (worktree) di {name}", { name: folderName(base) }),
        onclick: () => {
          engineMenu.style.display = "none";
          void Bridge.chatWorktree(base)
            .then((f) => { pickFolder(f); flash(t("Questa chat lavora in una copia separata: {path}", { path: f })); })
            .catch((e) => flash(String(e).replace(/^Error:\s*/, "")));
        },
      }));
    }
    engineMenu.append(h("div", { class: "engine-note", text: t("Vale per questa chat: legge le regole e il git del progetto. La predefinita: Impostazioni → Chat") }));
    engineMenu.style.display = "";
  }

  function folderName(path: string): string {
    return path.split(/[\\/]/).filter(Boolean).pop() ?? path;
  }

  function pickFolder(folder: string | null) {
    engineMenu.style.display = "none";
    if (folder === State.chat.folder || State.chat.sending) return;
    // Another folder is another conversation (Claude Code's sessions belong to theirs).
    if (State.chatHistory.length) startOver();
    State.chat.folder = folder;
    State.notify();
  }

  /** Only for the conversation in progress: the default stays in Impostazioni → Chat. */
  function pickEngine(id: ChatEngine) {
    engineMenu.style.display = "none";
    if (State.chat.onlyEasy && !State.chat.sending) {
      // Back to an engine: the conversation goes on (EasyIsland's answers ride in front of it).
      State.chat.onlyEasy = false;
      if (id === State.chatEngine) {
        State.notify();
        return;
      }
    }
    if (id === State.chatEngine || State.chat.sending) return;
    // Another engine is another conversation (the backend starts over too).
    if (State.chatHistory.length) startOver();
    State.chatEngineOverride = id === State.settings.chatEngine ? null : id;
    State.notify();
  }

  /** «Continua sul server»: a copy on the «Server» engine opens next to this one. */
  async function toServer() {
    engineMenu.style.display = "none";
    if (State.chat.sending) return;
    flash(`☁ ${t("Porto la conversazione sul server…")}`, true);
    try {
      const got = await Bridge.chatToServer(State.chat.sid);
      await reopen(got.id);
      flash(`☁ ${t("Continua qui con il motore Server, o dal pannello di easymemory, anche dal telefono.")} `, true);
      hintRow.append(h("button", {
        class: "chat-hint-link", text: t("Apri nel pannello"),
        onclick: () => void Bridge.easymemoryPanelAt(got.conv).catch((e) => flash(String(e))),
      }));
      window.setTimeout(() => flash(""), 12000);
    } catch (e) {
      flash(String(e), true);
    }
  }

  /** «Solo EasyIsland» for this conversation: it goes on, with no engine from now. */
  function pickOnlyEasy() {
    engineMenu.style.display = "none";
    if (State.chat.sending) return;
    State.chat.onlyEasy = !State.chat.onlyEasy;
    if (State.chat.onlyEasy) flash(`📒 ${t("Solo EasyIsland: nessun motore, zero token. Con 👍 e 👎 impara; «Chiedi al motore» per una risposta del motore.")}`);
    Sound.play("blip");
    State.notify();
    input.focus();
  }

  /** "14:30" today, "8 ott" this year, "8 ott 2025" before. */
  function when(ms: number): string {
    const d = new Date(ms);
    const now = new Date();
    if (d.toDateString() === now.toDateString()) return d.toLocaleTimeString(locale(), { hour: "2-digit", minute: "2-digit" });
    return d.toLocaleDateString(locale(), { day: "numeric", month: "short", ...(d.getFullYear() === now.getFullYear() ? {} : { year: "numeric" }) });
  }

  /** The sidebar shown or hidden (in a narrow island: over the conversation, not remembered). */
  function showSide(open: boolean) {
    if (narrow) overlay = open;
    else {
      sideOpen = open;
      saveSide(open);
    }
    applySide();
    if (open) void refreshHistory();
    else showSearch(false);
  }

  /**
   * The conversations as a panel of their own (island/dock.ts) while the
   * panels are showing, in the chat's layout otherwise.
   */
  function placeSide() {
    // Closing in a panel: left there until the panel has gone (island/dock.ts
    // sends «dock-left»), so the panel slides away with its content, not empty.
    if (!sideOpen && side.isConnected && side.parentElement?.hasAttribute("data-side-home")) return;
    const home = sideOpen ? layout.ownerDocument.querySelector<HTMLElement>("[data-side-home]") : null;
    if (home) {
      if (side.parentElement !== home) home.append(side);
    } else if (side.parentElement !== layout) layout.prepend(side);
  }
  /** In its own panel: never floating over the conversation. */
  const sideDocked = () => !!side.parentElement?.hasAttribute("data-side-home");
  // The ✕ of its tab (island/dock.ts).
  side.addEventListener("dock-close", () => showSide(false));
  side.addEventListener("dock-left", () => placeSide());
  // In a panel of the chat's window: taken home before that window goes (popout.ts rescue).
  side.dataset.followsView = "";

  let dockWaitTimer = 0;
  function applySide(quiet = false) {
    placeSide();
    const open = narrow ? overlay : sideOpen;
    layout.classList.toggle("side-open", open);
    // With the chat's panels on hand (island/dock.ts) the conversations wait for
    // theirs: shown in the layout first, they flashed there for a frame or two
    // before the panel took them (25/11/2026). Shown here after 400 ms if no panel does.
    window.clearTimeout(dockWaitTimer);
    const waits = sideOpen && !narrow && !sideDocked() && !!layout.ownerDocument.querySelector(".chat-dock");
    layout.classList.toggle("dock-waits", waits);
    if (waits) dockWaitTimer = window.setTimeout(() => layout.classList.remove("dock-waits"), 400);
    layout.classList.toggle("narrow", narrow);
    sideBtn.classList.toggle("on", open);
    // Asked even while it floats: the island grows as soon as the screen leaves room.
    State.chatSideOpen = sideOpen;
    if (quiet) return;
    State.notify();
    onHeightChange();
  }

  // The island grows by the sidebar (island.ts chatSideRoom); where it cannot
  // (the screen's edge, the bar's narrow island) the conversation would keep
  // less than 340 px beside it: then it floats over the conversation instead.
  // Judged once the island has finished growing (its animation), not on the way.
  let narrowTimer = 0;
  new ResizeObserver(() => {
    window.clearTimeout(narrowTimer);
    narrowTimer = window.setTimeout(() => {
      const w = layout.clientWidth;
      if (!w) return;
      const now = sideOpen && !sideDocked() && w < sideWidth + 340;
      if (now === narrow) return;
      narrow = now;
      overlay = false;
      applySide();
    }, 500);
  }).observe(layout);
  // Not yet in the island: only the classes.
  applySide(true);

  let searchTimer = 0;
  let searchSeq = 0;
  /** The history as last read: the sidebar is drawn again from it when a conversation changes state. */
  let lastList: ChatSummary[] = [];
  let lastQuery = "";
  /** Claude Code sessions of the terminal or Claude Desktop (read again at most every 60 s). */
  let outside: { id: string; title: string; folder: string; updated: number }[] = [];
  let outsideRead = 0;
  let historyRead = false;
  const closedProjects = readClosedProjects();

  async function loadHistory(query: string): Promise<ChatSummary[]> {
    const q = query.trim();
    const found = q ? await Bridge.chatHistorySearch(q) : await Bridge.chatHistoryList();
    // Titles a typo or another word order would have missed, after the ones with the words as typed (fuzzy.ts).
    if (found && q) {
      const all = await Bridge.chatHistoryList();
      return all ? withFuzzy(found, all, (c) => c.title, q, (c) => c.id, 200) : found;
    }
    if (found) return found;
    // The preview: the demo list, filtered by title.
    const words = q.toLowerCase().split(/\s+/).filter(Boolean);
    const exact = historyDemo.filter((c) => words.every((w) => c.title.toLowerCase().includes(w)));
    return (q ? withFuzzy(exact, historyDemo, (c) => c.title, q, (c) => c.id) : exact)
      .sort((a, b) => Number(!!b.pinned) - Number(!!a.pinned));
  }

  /** Fissate, Oggi, Ieri, Ultimi 7 giorni, Ultimi 30 giorni, then by month. */
  function groupOf(c: ChatSummary): string {
    if (c.pinned) return t("Fissate");
    const day = (ms: number) => { const d = new Date(ms); d.setHours(0, 0, 0, 0); return d.getTime(); };
    const days = Math.round((day(Date.now()) - day(c.updated)) / 86_400_000);
    if (days <= 0) return t("Oggi");
    if (days === 1) return t("Ieri");
    if (days < 7) return t("Ultimi 7 giorni");
    if (days < 30) return t("Ultimi 30 giorni");
    return new Date(c.updated).toLocaleDateString(locale(), { month: "long", year: "numeric" });
  }

  /** A conversation's state in the sidebar: working, answered while away, asking a permission. */
  function badge(c: ChatSessionState | undefined): HTMLElement | null {
    if (!c) return null;
    const all = panesOf(c);
    if (State.pendingApproval?.source === "chat" && all.some((x) => x.sid === State.pendingApproval?.chatSid)) {
      return h("span", { class: "side-badge ask", title: t("Chiede un permesso"), text: "!" });
    }
    if (all.some((x) => x.sending)) return h("span", { class: "side-badge busy", title: t("Sta rispondendo") });
    if (all.some((x) => x.unread)) return h("span", { class: "side-badge unread", title: t("Risposta nuova") });
    return null;
  }

  /** A conversation's name on its tab: its saved title, else its first question. */
  function tabTitle(c: ChatSessionState): string {
    const saved = c.logId ? lastList.find((x) => x.id === c.logId)?.title : "";
    const first = c.history.find((m) => m.role === "user")?.content ?? "";
    return (saved || first || t("Nuova chat")).replace(/\s+/g, " ").trim();
  }

  /** The tab's ✕ (or a middle click): the conversation closes, kept in the history. Not while it answers. */
  function closeTab(c: ChatSessionState) {
    if (panesOf(c).some((x) => x.sending)) {
      flash(t("Sta ancora rispondendo: fermala prima di chiuderla"));
      return;
    }
    const shown = panesOf(c).includes(State.chat);
    closeChat(c);
    if (shown) {
      const next = State.chats.filter((x) => !x.mateOf).sort((a, b) => b.at - a.at)[0];
      if (next) show(next);
      else {
        const n = newChatSession();
        State.chats.push(n);
        show(n);
      }
    } else {
      State.notify();
      renderSide();
    }
  }

  /**
   * Where the tabs go: in the chat panel's own tab when the panels show
   * (island/dock.ts, the bar that drags the panel), else over the head.
   */
  function placeTabs() {
    const dockHome = layout.ownerDocument.querySelector<HTMLElement>("[data-chat-tabs-home]");
    if (dockHome?.isConnected) {
      if (tabsRow.parentElement !== dockHome) dockHome.append(tabsRow);
      tabsRow.classList.add("in-dock");
    } else {
      if (tabsRow.nextElementSibling !== head && head.parentElement) head.parentElement.insertBefore(tabsRow, head);
      tabsRow.classList.remove("in-dock");
    }
  }

  let tabsDrawn = "";
  /** The tabs, drawn again only when what they show changes (a title, the one on screen, a state). */
  function renderTabs() {
    placeTabs();
    const list = State.chats.filter((c) => !c.mateOf);
    const here = leadOf(State.chat).sid;
    const state = (c: ChatSessionState) => [...(badge(c)?.classList ?? [])].join(" ");
    const key = list.map((c) => `${c.sid}|${tabTitle(c)}|${state(c)}|${c.sid === here ? 1 : 0}`).join("§");
    if (key === tabsDrawn) return;
    tabsDrawn = key;
    const tabs = list.map((c) => {
      const on = c.sid === here;
      const name = tabTitle(c);
      const x = h("span", { class: "chat-tab-x", title: t("Chiudi questa conversazione"), text: "✕" });
      const tab = h("button", { class: `chat-tab${on ? " on" : ""}`, role: "tab", "aria-selected": on ? "true" : "false", title: name },
        ...[badge(c)].filter((b): b is HTMLElement => !!b),
        h("span", { class: "chat-tab-name", text: name }),
        x) as HTMLButtonElement;
      tab.addEventListener("click", (e) => {
        if (x.contains(e.target as Node)) {
          e.stopPropagation();
          closeTab(c);
          return;
        }
        switchTo(c.sid);
      });
      // A double click on a conversation is not the panel's (that one makes it bigger).
      tab.addEventListener("dblclick", (e) => e.stopPropagation());
      // Middle click closes, as in a browser.
      tab.addEventListener("auxclick", (e) => {
        if (e.button !== 1) return;
        e.preventDefault();
        closeTab(c);
      });
      return tab;
    });
    const add = h("button", { class: "chat-tab-add", title: t("Nuova conversazione in una scheda"), text: "+" }) as HTMLButtonElement;
    add.addEventListener("click", () => {
      openNew();
      input.focus();
    });
    tabsRow.replaceChildren(...tabs, add);
    // The one on screen in view when the row scrolls.
    tabsRow.querySelector<HTMLElement>(".chat-tab.on")?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }

  /** The sidebar drawn again from the last list (a conversation started, answered, switched). */
  function renderSide() {
    renderHistory(lastList, lastQuery);
  }

  function renderHistory(rawList: ChatSummary[], query: string) {
    lastList = rawList;
    lastQuery = query;
    clear(historyRows);
    const activeChats = State.chats;
    // Working, answered, asking or on screen, in any of its panes.
    const live = (c: ChatSessionState) => panesOf(c).some((x) => x.sending || x.unread || State.pendingApproval?.chatSid === x.sid || x.sid === State.chatSid);
    const on = (c: ChatSessionState | undefined) => !!c && leadOf(State.chat) === c;
    const isActiveSummary = (c: ChatSummary) => {
      const open = activeChats.find((x) => x.logId === c.id);
      return !!open && live(open);
    };
    const list = sideTab === "pinned"
      ? rawList.filter((c) => c.pinned)
      : sideTab === "active"
      ? rawList.filter(isActiveSummary)
      : rawList;
    // Open conversations the history does not have yet (no answer saved): on top.
    const freshAll = query.trim() || sideTab === "pinned" ? [] : State.chats.filter((c) => (!c.logId || !rawList.some((x) => x.id === c.logId))
      && !c.mateOf && (c.history.length || c.sending || on(c)));
    const fresh = sideTab === "active"
      ? freshAll.filter(live)
      : freshAll;
    const freshRow = (c: ChatSessionState): HTMLElement => {
      const first = c.history.find((m) => m.role === "user")?.content ?? "";
      const name = CHAT_ENGINES.find((e) => e.id === engineOf(c))?.name ?? engineOf(c);
      return h("div", { class: `history-item${on(c) ? " on" : ""}`, title: name, onclick: () => switchTo(c.sid) },
        h("div", { class: "history-text" }, h("span", { class: "history-title", text: first || t("Nuova chat") })),
        ...[badge(c)].filter((b): b is HTMLElement => !!b));
    };
    const loose = fresh.filter((c) => !c.folder);
    if (loose.length) historyRows.append(h("div", { class: "side-group", text: t("Aperte") }));
    for (const c of loose) historyRows.append(freshRow(c));
    const activeCount = rawList.filter(isActiveSummary).length + freshAll.filter(live).length;
    tabBtns.active.textContent = activeCount > 0 ? `${t("Attive")} (${activeCount})` : t("Attive");
    if (!list.length && !fresh.length) {
      historyRows.append(h("div", { class: "engine-note", text: query.trim()
        ? t("Nessuna conversazione con queste parole.")
        : sideTab !== "all"
          ? t("Nessuna conversazione in questa vista.")
          : State.settings.chatHistory === false
            ? t("La cronologia è spenta: Impostazioni → Chat.")
            : t("Ancora nessuna conversazione. Restano qui, su questo PC.") }));
    }
    const savedRow = (c: ChatSummary): HTMLElement => {
      const engine = CHAT_ENGINES.find((e) => e.id === c.engine)?.name ?? c.engine;
      const open = State.chats.find((x) => x.logId === c.id);
      const del = h("button", { class: "history-del", title: t("Elimina"), text: "✕" });
      del.addEventListener("click", (e) => {
        e.stopPropagation();
        void Promise.resolve(Bridge.chatHistoryDelete(c.id)).then(() => refreshHistory());
        historyDemo = historyDemo.filter((x) => x.id !== c.id);
        // Open: it closes too (another one, or a new one, takes the screen).
        if (open && !panesOf(open).some((x) => x.sending)) {
          if (on(open)) {
            closeChat(open);
            const next = State.chats.find((x) => !x.mateOf);
            if (next) show(next);
            else show((() => { const n = newChatSession(); State.chats.push(n); return n; })());
          } else closeChat(open);
        }
        row.remove();
        onHeightChange();
      });
      const pin = h("button", { class: `history-pin${c.pinned ? " on" : ""}`, title: c.pinned ? t("Togli dai fissati") : t("Fissa in cima") }, svg(ICONS.pin, 11));
      pin.addEventListener("click", (e) => {
        e.stopPropagation();
        c.pinned = !c.pinned;
        void Bridge.chatHistoryPin(c.id, c.pinned);
        const demo = historyDemo.find((x) => x.id === c.id);
        if (demo) demo.pinned = c.pinned;
        void refreshHistory();
      });
      const titleEl = h("span", { class: "history-title", text: c.title });
      // ✎ or a double click on the title: a field in its place. Enter or
      // leaving it saves, Esc keeps the old one, empty = the first question.
      const rename = () => {
        if (row.querySelector(".history-rename")) return;
        const field = h("input", { class: "history-rename", type: "text", value: c.title, spellcheck: "false", maxlength: "80" }) as HTMLInputElement;
        let done = false;
        const finish = (keep: boolean) => {
          if (done) return;
          done = true;
          const next = field.value.trim();
          if (keep && next !== c.title) {
            void Bridge.chatHistoryRename(c.id, next);
            const demo = historyDemo.find((x) => x.id === c.id);
            if (demo && next) demo.title = next;
            void refreshHistory();
          } else {
            field.replaceWith(titleEl);
          }
        };
        field.addEventListener("click", (e) => e.stopPropagation());
        field.addEventListener("dblclick", (e) => e.stopPropagation());
        field.addEventListener("keydown", (e) => {
          e.stopPropagation();
          const key = (e as KeyboardEvent).key;
          if (key === "Enter") finish(true);
          else if (key === "Escape") finish(false);
        });
        field.addEventListener("blur", () => finish(true));
        titleEl.replaceWith(field);
        field.focus();
        field.select();
      };
      const edit = h("button", { class: "history-edit", title: t("Rinomina") }, svg(ICONS.pencil, 11));
      edit.addEventListener("click", (e) => {
        e.stopPropagation();
        rename();
      });
      titleEl.addEventListener("dblclick", (e) => {
        e.stopPropagation();
        rename();
      });
      const meta = `${when(c.updated)} · ${engine} · ${tn("{n} domanda", "{n} domande", c.turns)}`;
      const row = h("div", { class: `history-item${on(open) ? " on" : ""}`, title: meta, onclick: () => void reopen(c.id) },
        h("div", { class: "history-text" }, titleEl),
        ...[badge(open)].filter((b): b is HTMLElement => !!b),
        edit, pin, del);
      return row;
    };
    // Fissate on top, then the projects, then the rest by date. With no
    // project at all the list is the same as ever.
    let group = "";
    const dated = (c: ChatSummary) => {
      const g = groupOf(c);
      if (g !== group) {
        group = g;
        historyRows.append(h("div", { class: "side-group", text: g }));
      }
      historyRows.append(savedRow(c));
    };
    list.filter((c) => c.pinned).forEach(dated);
    for (const p of projectsOf(list.filter((c) => !c.pinned && c.folder), fresh.filter((c) => c.folder))) drawProject(p, query.trim() !== "", savedRow, freshRow);
    list.filter((c) => !c.pinned && !c.folder).forEach(dated);
    // Sessions of Claude Code started elsewhere: a click takes one in and resumes it here.
    const words = query.trim().toLowerCase().split(/\s+/).filter(Boolean);
    const exactOthers = outside.filter((s) => words.every((w) => s.title.toLowerCase().includes(w) || s.folder.toLowerCase().includes(w)));
    const others = words.length ? withFuzzy(exactOthers, outside, (s) => `${s.title} ${s.folder}`, query, (s) => s.id) : exactOthers;
    if (others.length) historyRows.append(h("div", { class: "side-group", text: t("Claude Code fuori da EasyIsland") }));
    for (const s of others) {
      historyRows.append(h("div", { class: "history-item", title: `${when(s.updated)} · ${s.folder}`, onclick: () => void takeSession(s.id) },
        h("div", { class: "history-text" }, h("span", { class: "history-title", text: s.title }))));
    }
    onHeightChange();
  }

  /** A session of the terminal or Claude Desktop: into the history, then reopened on that session. */
  async function takeSession(id: string) {
    try {
      const conv = await Bridge.chatClaudeSessionImport(id);
      outside = outside.filter((s) => s.id !== id);
      await reopen(conv);
      void refreshHistory();
    } catch (e) {
      flash(String(e).replace(/^Error:\s*/, ""));
    }
  }

  interface Project {
    folder: string;
    saved: ChatSummary[];
    fresh: ChatSessionState[];
    at: number;
  }

  /** The conversations by folder, the project used last first. */
  function projectsOf(saved: ChatSummary[], fresh: ChatSessionState[]): Project[] {
    const map = new Map<string, Project>();
    const of = (folder: string) => {
      const key = folder.toLowerCase();
      let p = map.get(key);
      if (!p) map.set(key, p = { folder, saved: [], fresh: [], at: 0 });
      return p;
    };
    for (const c of saved) {
      const p = of(c.folder!);
      p.saved.push(c);
      p.at = Math.max(p.at, c.updated);
    }
    for (const c of fresh) {
      const p = of(c.folder!);
      p.fresh.push(c);
      p.at = Math.max(p.at, c.at);
    }
    return [...map.values()].sort((a, b) => b.at - a.at);
  }

  /** A project: its head (closes it, «+» starts a chat in it) and its conversations. */
  function drawProject(p: Project, searching: boolean, savedRow: (c: ChatSummary) => HTMLElement, freshRow: (c: ChatSessionState) => HTMLElement) {
    const key = p.folder.toLowerCase();
    const opened = p.saved.map((c) => State.chats.find((x) => x.logId === c.id)).concat(p.fresh);
    // The conversation on screen is never hidden, nor is the search's result.
    const shut = closedProjects.has(key) && !searching && !opened.some((c) => !!c && panesOf(c).includes(State.chat));
    // Closed, it still says that something in it works or asks.
    const alert = shut ? opened.map((c) => badge(c)).find((b) => b) : null;
    const toggle = h("button", { class: "side-project-toggle", title: p.folder, onclick: () => {
      if (closedProjects.has(key)) closedProjects.delete(key);
      else closedProjects.add(key);
      saveClosedProjects(closedProjects);
      renderSide();
    } },
      h("span", { class: "side-project-arrow", text: shut ? "▸" : "▾" }),
      h("span", { class: "side-project-name", text: folderName(p.folder) }),
      h("span", { class: "side-project-count", text: String(p.saved.length + p.fresh.length) }));
    historyRows.append(h("div", { class: "side-project" }, toggle, alert ?? null,
      // A folder only counts in Modalità terminale.
      State.settings.chatTerminal === true && h("button", { class: "side-project-new", title: t("Nuova chat in questo progetto"), text: "+", onclick: () => newInProject(p.folder) })));
    if (shut) return;
    for (const c of p.fresh) historyRows.append(freshRow(c));
    for (const c of p.saved) historyRows.append(savedRow(c));
  }

  function newInProject(folder: string) {
    if (overlay) showSide(false);
    const c = !State.chat.history.length && !State.chat.sending && panesOf(State.chat).length === 1 ? State.chat : openNew();
    c.folder = folder;
    closedProjects.delete(folder.toLowerCase());
    saveClosedProjects(closedProjects);
    input.focus();
    State.notify();
  }

  async function refreshHistory() {
    const seq = ++searchSeq;
    const q = historySearch.value;
    if (Date.now() - outsideRead > 60_000) {
      outsideRead = Date.now();
      outside = (await Bridge.chatClaudeSessions()) ?? [];
    }
    const list = await loadHistory(q);
    if (seq === searchSeq) renderHistory(list, q);
  }

  historySearch.addEventListener("input", () => {
    window.clearTimeout(searchTimer);
    searchTimer = window.setTimeout(() => void refreshHistory(), 150);
  });
  historySearch.addEventListener("keydown", (e) => {
    e.stopPropagation();
    if ((e as KeyboardEvent).key === "Escape") {
      showSearch(false);
      if (overlay) showSide(false);
      input.focus();
    }
  });
  sideNew.addEventListener("click", startOver);

  /** «Cerca» opens the field; closing it drops the search and brings the whole list back. */
  function showSearch(on: boolean) {
    historySearch.style.display = on ? "" : "none";
    sideFind.classList.toggle("on", on);
    if (on) historySearch.focus();
    else if (historySearch.value) {
      historySearch.value = "";
      void refreshHistory();
    }
  }
  sideFind.addEventListener("click", () => showSearch(historySearch.style.display === "none"));
  (["all", "active", "pinned"] as const).forEach((tab) => {
    tabBtns[tab].addEventListener("click", () => {
      if (sideTab === tab) return;
      sideTab = tab;
      (["all", "active", "pinned"] as const).forEach((k) => tabBtns[k].classList.toggle("on", k === tab));
      renderSide();
    });
  });

  /** «/cronologia», «/cerca …»: the sidebar open, with the search when there is one. */
  async function toggleHistory(query?: string) {
    engineMenu.style.display = "none";
    historySearch.value = query ?? "";
    showSide(true);
    await refreshHistory();
    showSearch(true);
  }

  /**
   * A conversation of the history: on screen if it is open, else opened (in
   * the one on screen when that is empty, else in a new one); the others go on.
   */
  async function reopen(id: string) {
    const open = State.chats.find((x) => x.logId === id);
    if (open) {
      switchTo(open.sid);
      return;
    }
    if (overlay) showSide(false);
    const reuse = !State.chat.history.length && !State.chat.sending && panesOf(State.chat).length === 1;
    const c = reuse ? State.chat : openNew();
    try {
      const got = await Bridge.chatHistoryOpen(c.sid, id);
      c.history = toMessages(got.lines);
      c.alts = got.alts ?? [];
      // Left for hours: a card on where it was, under its last message.
      c.recap = recapFor(got.updated, got.engine, got.lines.length);
      c.logId = id;
      // What was being written in it, even before a restart.
      if (!c.draft.trim()) c.draft = draftsAll()[id] ?? "";
      // Claude Code's session resumed: its context at once, read from the session's file.
      c.context = got.context ?? null;
      c.text = null;
      c.window = null;
      c.attach = [];
      c.session = null;
      // A conversation of «Solo EasyIsland» reopens as such.
      c.onlyEasy = got.engine === "easyisland";
      c.engineOverride = got.engine === State.settings.chatEngine || c.onlyEasy || !CHAT_ENGINES.some((e) => e.id === got.engine) ? null : (got.engine as ChatEngine);
      c.folder = got.folder || null;
      c.auto = true;
      c.free = false;
      c.mode = "";
      c.model = null;
      c.fast = false;
      c.agents = false;
      c.heavyWarned = false;
      c.desktop = false;
      c.at = Date.now();
      if (c.assistant) {
        c.assistant = null;
        void Bridge.chatPersona(c.sid, null);
      }
      if (c === State.chat) {
        State.droppedFile = null;
        State.promptContext = null;
        editing = null;
        textAttach = null;
        flash("");
        renderedCount = -1;
        stick = true;
        chipRow.dataset.label = "";
        if (c.draft && !input.value.trim()) setInput(c.draft);
      }
      await reopenMates(c, id);
      Sound.play("blip");
      State.notify();
      renderSide();
      input.focus();
    } catch (err) {
      State.noteMessage = String(err).replace(/^Error:\s*/, "");
      State.view = "note";
      State.notify();
    }
  }

  /** The panes a conversation had, with what each engine said. */
  async function reopenMates(lead: ChatSessionState, id: string) {
    const saved = (await Promise.resolve(Bridge.chatHistoryMates(id)).catch(() => null)) ?? [];
    for (const [mate, engine, role] of saved.slice(-(MAX_MATES - 1))) {
      if (State.chats.some((x) => x.logId === mate)) continue;
      const c = addMate(lead, CHAT_ENGINES.some((e) => e.id === engine) ? (engine as ChatEngine) : State.settings.chatEngine, role);
      const got = await Bridge.chatHistoryOpen(c.sid, mate).catch(() => null);
      if (!got) {
        State.chats = State.chats.filter((x) => x !== c);
        continue;
      }
      c.history = toMessages(got.lines);
      c.logId = mate;
      c.context = got.context ?? null;
      c.folder = got.folder || null;
    }
    if (panesOf(lead).length > 1) await syncMates(lead);
  }

  engineBtn.addEventListener("click", () => void toggleEngineMenu());
  sideBtn.addEventListener("click", () => showSide(!(narrow ? overlay : sideOpen)));
  exportBtn.addEventListener("click", () => { closeMoreMenu(); void exportChat(); });
  desktopBtn.addEventListener("click", () => { closeMoreMenu(); void toDesktop(); });
  remoteBtn.addEventListener("click", async () => {
    const problem = await toggleRemoteLink();
    if (problem) {
      const before = input.placeholder;
      input.placeholder = problem;
      tip(remoteBtn, problem);
      window.setTimeout(() => { if (input.placeholder === problem) input.placeholder = before; }, 6000);
    }
    input.focus();
  });
  teamBtn.addEventListener("click", () => {
    mates.toggle();
    onHeightChange();
  });
  allBtn.addEventListener("click", () => {
    toAll = !toAll;
    Sound.play("blip");
    State.notify();
    input.focus();
  });
  autoBtn.addEventListener("click", () => {
    // Claude Code: Consenti / Nega → Accetta modifiche → Piano → Automatica (its own modes, as Claude Desktop offers them).
    const c = State.chat;
    // Then «Libera» (libera.rs), not for Antigravity: it decides by itself in its Turbo.
    const engine = engineOf(c);
    const tail = engine === "antigravity" || engine === "server" ? ["auto"] : ["auto", "free"];
    const order = hasModes(engine) ? ["", "acceptEdits", "plan", ...tail] : ["", ...tail];
    const now = c.auto ? (c.free && tail.includes("free") ? "free" : "auto") : (order.includes(c.mode) ? c.mode : "");
    const next = order[(order.indexOf(now) + 1) % order.length];
    c.auto = next === "auto" || next === "free";
    c.free = next === "free";
    c.mode = c.auto ? "" : next;
    Sound.play("blip");
    State.notify();
    input.focus();
  });
  // Drawn in the island (a native <select> menu would open behind it); a click elsewhere closes it.
  document.addEventListener("pointerdown", (e) => {
    const target = e.target as Node;
    if (engineMenu.style.display !== "none" && !composer.contains(target)) engineMenu.style.display = "none";
    if (ctxPanel.style.display !== "none" && !ctxPanel.contains(target) && !contextMeter.contains(target)) closeCtxPanel();
    if (moreMenu.style.display !== "none" && !moreMenu.contains(target) && !moreBtn.contains(target)) closeMoreMenu();
  });
  // The chat put something in the memory (easymemory_condivisa.rs saved): under the answer of the
  // conversation on screen that is answering, or that answered a moment ago.
  void onEvent<MemorySaved>("memory-saved", (p) => {
    const c = State.chat;
    const same = (x: MemorySaved) => x.kind === p.kind && x.key === p.key;
    if (c.sending) {
      if (!c.savedSoon?.some(same)) (c.savedSoon ??= []).push(p);
      return;
    }
    const last = c.history[c.history.length - 1];
    if (last?.role !== "assistant" || (c.savedUntil ?? 0) < Date.now()) return;
    if (last.saved?.some(same)) return;
    (last.saved ??= []).push(p);
    renderedCount = -1;
    State.notify();
  });
  void onEvent<{ sid?: string; text: string }>("chat-stream", (p) => {
    const c = State.chats.find((x) => x.sid === p.sid);
    if (!c?.sending) return;
    c.streamed = p.text;
    stepStart(c);
    if (c === State.chat) State.notify();
    else if (State.view === "prompt" || isPopped("chat")) panes.live(c);
  });
  /**
   * The terminal opens as the Anteprima does: in its panel beside the chat
   * (island.ts paneShown), under the page when that is open too. Closed, it
   * waits hidden in the view; it follows the chat into its own window.
   */
  function placeTerminal() {
    const set = terms.get(State.chat.sid);
    const open = !!set?.list.length;
    // Closing in a panel: left there until it has gone (as placeSide), but the
    // state and the button change now: the panel goes because of them.
    if (!open && termRow.isConnected && termRow.parentElement?.hasAttribute("data-term-home")) {
      termBtn.classList.remove("on");
      if (State.chatTermOpen) {
        State.chatTermOpen = false;
        State.notify();
        onHeightChange();
      }
      return;
    }
    termRow.style.display = open ? "" : "none";
    termBtn.classList.toggle("on", open);
    // The chat's panels (island/dock.ts): the terminal's own panel.
    const dockHome = layout.ownerDocument.querySelector<HTMLElement>("[data-term-home]");
    const pane = layout.ownerDocument.getElementById("preview-pane");
    const home = open ? dockHome ?? pane ?? layout : layout;
    if (termRow.parentElement !== home) home.append(termRow);
    drawTermTabs();
    // The conversation's terminal in front (another conversation, another window: chat-terminal.ts mount).
    const term = activeTerm();
    if (term) term.mount(termBox);
    else termBox.replaceChildren();
    if (State.chatTermOpen !== open) {
      State.chatTermOpen = open;
      // The panels (island/dock.ts) follow the state: the chat's window redraws only on a notify.
      State.notify();
      onHeightChange();
    }
  }
  /** The tabs of the conversation's terminals: name (numbered when two share it), ✕ on each. */
  function drawTermTabs() {
    const set = terms.get(State.chat.sid);
    const list = set?.list ?? [];
    termTabs.replaceChildren(...list.map((term, i) => {
      const same = list.filter((x) => x.name === term.name);
      const label = same.length > 1 ? `${term.name} ${same.indexOf(term) + 1}` : term.name;
      const x = h("span", { class: "chat-term-tab-x", title: t("Chiudi questo terminale"), text: "✕" });
      const tab = h("button", { class: `chat-term-tab${i === set?.on ? " on" : ""}${term.closed ? " ended" : ""}`, title: label }, h("span", { class: "chat-term-tab-name", text: label }), x) as HTMLButtonElement;
      tab.addEventListener("click", (e) => {
        if (x.contains(e.target as Node)) {
          closeTerminal(term);
          return;
        }
        if (!set || set.on === i) return;
        set.on = i;
        placeTerminal();
        term.focus();
      });
      return tab;
    }));
  }
  function drawTerminal() {
    placeTerminal();
    onHeightChange();
  }
  async function loadShells(): Promise<[string, string][]> {
    if (shells.length) return shells;
    const got = await Bridge.terminalShells().catch(() => null);
    shells = got?.length ? got : [["powershell", "PowerShell"], ["cmd", t("Prompt dei comandi")]];
    return shells;
  }
  /** A new terminal of the shell `shell` in the conversation, in front of the others (at `at` when given). */
  async function openTerminal(shell = "powershell", at?: number) {
    const c = State.chat;
    const list = await loadShells();
    const term: ChatTerm = new ChatTerm(
      (data) => { if (term.id) void Bridge.terminalWrite(term.id, data).catch(() => undefined); },
      (cols, rows) => { if (term.id) void Bridge.terminalResize(term.id, cols, rows); },
      // A web link printed in it: opened in the browser (never a file or a command).
      (url) => { if (/^https?:\/\//i.test(url)) void Bridge.openUrl(url).catch(() => undefined); },
      () => showTermFind(true),
    );
    term.shell = shell;
    term.name = list.find(([id]) => id === shell)?.[1] ?? "PowerShell";
    const set = terms.get(c.sid) ?? { list: [], on: 0 };
    if (at !== undefined && at <= set.list.length) set.list.splice(at, 0, term);
    else set.list.push(term);
    set.on = set.list.indexOf(term);
    terms.set(c.sid, set);
    drawTerminal();
    // Its size once the panel has made room for it.
    await new Promise((r) => window.setTimeout(r, 150));
    term.refit();
    const { cols, rows } = term.size();
    try {
      term.id = await Bridge.terminalOpen(c.folder ?? (State.settings.chatFolder || null), shell, cols, rows);
      const first = early.get(term.id);
      early.delete(term.id);
      if (first) term.output(first);
      term.refit();
      if (activeTerm() === term) term.focus();
    } catch (e) {
      drop(c.sid, term);
      drawTerminal();
      flash(String(e).replace(/^Error:\s*/, ""));
    }
  }
  /** `term` out of its conversation's list (the one in front moves to its neighbour). */
  function drop(sid: string, term: ChatTerm) {
    const set = terms.get(sid);
    if (!set) return;
    const i = set.list.indexOf(term);
    if (i < 0) return;
    set.list.splice(i, 1);
    if (set.on > i || set.on >= set.list.length) set.on = Math.max(0, set.on - 1);
    if (!set.list.length) terms.delete(sid);
    term.unmount();
  }
  /** One terminal closed (its tab's ✕); the panel goes with the last. */
  function closeTerminal(term = activeTerm()) {
    if (!term) return;
    if (term.id) void Bridge.terminalClose(term.id);
    drop(State.chat.sid, term);
    drawTerminal();
    if (!terms.has(State.chat.sid)) input.focus();
    else activeTerm()?.focus();
  }
  /** All the conversation's terminals closed (the panel's ✕, the head's ✕, the chat's button). */
  function closeAllTerminals() {
    for (const term of [...(terms.get(State.chat.sid)?.list ?? [])]) {
      if (term.id) void Bridge.terminalClose(term.id);
      term.unmount();
    }
    terms.delete(State.chat.sid);
    showTermFind(false);
    drawTerminal();
    input.focus();
  }
  /** The one in front closed and opened again: the same shell in the same place. */
  async function restartTerminal() {
    const term = activeTerm();
    if (!term) return;
    const at = terms.get(State.chat.sid)?.on ?? 0;
    if (term.id) void Bridge.terminalClose(term.id);
    drop(State.chat.sid, term);
    await openTerminal(term.shell, at);
  }
  function showTermFind(on: boolean) {
    termFind.style.display = on ? "" : "none";
    termFindBtn.classList.toggle("on", on);
    if (on) {
      termFind.focus();
      termFind.select();
      return;
    }
    termFind.classList.remove("miss");
    activeTerm()?.clearFind();
    activeTerm()?.focus();
  }
  termFindBtn.addEventListener("click", () => showTermFind(termFind.style.display === "none"));
  termFind.addEventListener("keydown", (e) => {
    // Its keys are its own (Esc closes the field, not the island).
    e.stopPropagation();
    if (e.key === "Escape") {
      e.preventDefault();
      showTermFind(false);
    } else if (e.key === "Enter") {
      e.preventDefault();
      const found = activeTerm()?.find(termFind.value, e.shiftKey) ?? false;
      termFind.classList.toggle("miss", !found && !!termFind.value);
    }
  });
  termFind.addEventListener("input", () => {
    const found = activeTerm()?.find(termFind.value) ?? false;
    termFind.classList.toggle("miss", !found && !!termFind.value);
  });
  // «+»: which shell, in a menu drawn in the panel (a native one would open behind the Anteprima's page).
  termAdd.addEventListener("click", async () => {
    if (termMenu.style.display !== "none") {
      termMenu.style.display = "none";
      return;
    }
    const list = await loadShells();
    termMenu.replaceChildren(...list.map(([id, name]) => {
      const b = h("button", { class: "chat-term-menu-item", text: name }) as HTMLButtonElement;
      b.addEventListener("click", () => {
        termMenu.style.display = "none";
        void openTerminal(id);
      });
      return b;
    }));
    termMenu.style.display = "";
  });
  termRow.addEventListener("pointerdown", (e) => {
    const at = e.target as Node;
    if (termMenu.style.display !== "none" && !termMenu.contains(at) && !termAdd.contains(at)) termMenu.style.display = "none";
  });
  // The ✕ of its tab in the chat's panels (island/dock.ts).
  termRow.addEventListener("dock-close", () => {
    if (terms.has(State.chat.sid)) closeAllTerminals();
  });
  termBtn.addEventListener("click", () => {
    if (terms.has(State.chat.sid)) closeAllTerminals();
    else void openTerminal();
  });
  // «Documenti» (chat-docs.ts, 24 Nov 2026): the conversation's files in a panel beside the chat.
  docs.el.addEventListener("dock-close", () => setDocs(false));
  docsBtn.addEventListener("click", () => setDocs(!State.chatDocsOpen));
  function setDocs(open: boolean) {
    State.chatDocsOpen = open;
    try {
      localStorage.setItem("easyisland.chatDocs", open ? "1" : "");
    } catch {
      /* no storage */
    }
    placeDocs();
    State.notify();
    onHeightChange();
  }
  /** Where the documents' panel goes: its own panel of the dock, else beside the chat as the terminal. */
  function placeDocs() {
    const open = State.chatDocsOpen;
    // Closing in a panel: left there until it has gone (as placeSide).
    if (!open && docs.el.isConnected && docs.el.parentElement?.hasAttribute("data-docs-home")) {
      docsBtn.classList.remove("on");
      return;
    }
    docs.el.style.display = open ? "" : "none";
    docsBtn.classList.toggle("on", open);
    const dockHome = layout.ownerDocument.querySelector<HTMLElement>("[data-docs-home]");
    const pane = layout.ownerDocument.getElementById("preview-pane");
    const home = open ? dockHome ?? pane ?? layout : layout;
    if (docs.el.parentElement !== home) home.append(docs.el);
    if (open) docs.draw();
  }
  // «▶ Nel terminale» under a block of code: a terminal of its shell, the code written in, Enter left to the user.
  codeHooks.run = (code, lang) => void codeToTerminal(code, lang);
  // A step asked about, a procedure to save (core/md-interactive.ts): in the field, its {{…}} selected.
  codeHooks.ask = (text) => useTip({ label: "", prompt: text });
  // A button of a question's options: that answer, sent as if typed.
  codeHooks.reply = (text) => {
    const c = State.chat;
    if (c.sending) c.queue.push(text);
    else void submit(text, c);
    State.notify();
  };
  codeHooks.save = (code, lang) => {
    void Bridge.saveCodeAs(codeFileName(lang), code)
      .then((path) => { if (path) flash(t("Salvato in {path}", { path })); })
      .catch((e) => flash(String(e).replace(/^Error:\s*/, "")));
  };
  // WSL only when Windows has it: then bash code goes there too.
  void loadShells().then((list) => { codeHooks.wsl = list.some(([id]) => id === "wsl"); });
  async function codeToTerminal(code: string, lang: string) {
    const shell = codeShell(lang) ?? "powershell";
    const sid = State.chat.sid;
    const set = terms.get(sid);
    const i = set ? set.list.findIndex((x) => x.shell === shell && !x.closed && x.id) : -1;
    if (set && i >= 0) {
      set.on = i;
      placeTerminal();
    } else {
      await openTerminal(shell);
      // Its prompt first: what is written before it would be shown before it.
      await new Promise((r) => window.setTimeout(r, 600));
    }
    const term = activeTerm(sid);
    if (!term?.id) return;
    term.focus();
    if (term.insert(code)) {
      flash(t("Scritto nel terminale: premi Invio per eseguirlo."));
      return;
    }
    // More lines and a shell that would run each at once: the user pastes them, knowing it.
    await navigator.clipboard.writeText(code).catch(() => undefined);
    flash(t("{n} righe copiate: nel terminale Ctrl+V le incolla e le esegue una dopo l'altra.", { n: code.split("\n").length }));
  }
  void onEvent<{ id: number; data: string; closed?: boolean }>("terminal-out", (p) => {
    const term = [...terms.values()].flatMap((s) => s.list).find((x) => x.id === p.id);
    if (!term) {
      // Before terminal_open answered: kept for it (a little, never forever).
      if (early.size < 8) early.set(p.id, (early.get(p.id) ?? "") + p.data);
      return;
    }
    term.output(p.data);
    if (p.closed && !term.closed) {
      term.closed = true;
      drawTermTabs();
    }
  });
  // A piece of work Claude proposed and the user allowed (agent.rs chat_start): a conversation of its own, beside this one.
  void onEvent<{ title: string; prompt: string; folder?: string | null }>("chat-new", (p) => {
    if (!p.prompt?.trim()) return;
    const here = State.chat;
    const c = newChatSession();
    c.folder = p.folder || here.folder;
    c.engineOverride = here.engineOverride;
    c.onlyEasy = here.onlyEasy;
    State.chats.push(c);
    void submit(p.prompt, c);
    flash(t("Nuova conversazione a parte: «{title}». La trovi nella barra laterale.", { title: p.title || p.prompt.slice(0, 40) }));
    State.notify();
  });
  // Comments on the lines of «Modifiche» (preview window): a message of the chat on screen.
  void onEvent<{ text: string }>("preview-chat", (p) => {
    if (!p.text?.trim()) return;
    const c = State.chat;
    if (c.sending) {
      setInput(p.text);
      enqueue();
    } else void submit(p.text, c);
  });
  // The list of the work left in the background, as it changes.
  void onEvent<{ sid?: string; tasks: BgTask[] }>("chat-background", (p) => {
    const c = State.chats.find((x) => x.sid === p.sid);
    if (!c) return;
    c.background = p.tasks ?? [];
    if (c === State.chat) State.notify();
  });
  // A turn the engine started by itself (background work ended): at work like a turn, until its answer.
  // «Automatico»: the level picked for the turn, beside the engine's name.
  void onEvent<{ sid: string; effort: string; agents: boolean }>("chat-auto", (p) => {
    const c = State.chats.find((x) => x.sid === p.sid);
    if (!c) return;
    c.autoEffort = p.effort;
    State.notify();
  });
  void onEvent<{ sid?: string; text: string | null }>("chat-working", (p) => {
    const c = State.chats.find((x) => x.sid === p.sid);
    if (!c || c.sending) return;
    c.working = p.text != null;
    c.streamed = p.text ?? "";
    stepStart(c);
    if (c.working) State.stateOverride = "thinking";
    else if (!State.chats.some((x) => x.sending || x.working)) State.stateOverride = null;
    if (!c.working) renderedCount = -1;
    if (c === State.chat) State.notify();
  });
  // An answer written after the turn, when background work ended: in the conversation, with a sound.
  void onEvent<{ sid?: string; text: string }>("chat-later", (p) => {
    const c = State.chats.find((x) => x.sid === p.sid);
    if (!c || !p.text.trim()) return;
    if (!c.sending) {
      c.working = false;
      c.streamed = "";
    }
    c.history.push({ id: nextId++, role: "assistant", content: p.text, engine: engineOf(c) });
    c.at = Date.now();
    if (c !== State.chat || State.mode !== "expanded") c.unread = true;
    Sound.play("finish");
    renderedCount = -1;
    State.notify();
    void refreshHistory();
  });
  // The first engine has another one work (team.rs team_call): its pane opens and it starts.
  void onEvent<{ lead: string; sid: string; engine: string; role: string; task: string }>("chat-mate", (p) => {
    const lead = State.chats.find((x) => x.sid === p.lead);
    if (!lead) return;
    const c = State.chats.find((x) => x.sid === p.sid) ?? addMate(lead, p.engine as ChatEngine, p.role, p.sid);
    if (p.role && !c.role) {
      c.role = p.role;
      void syncMates(lead);
    }
    if (c.sending) {
      engineAsks.add(p.task);
      c.queue.push(p.task);
    }
    else void submit(p.task, c, paneName(lead));
    State.notify();
    onHeightChange();
  });
  // What it asked for is there and it had finished: it goes on.
  void onEvent<{ sid: string; text: string }>("chat-mate-done", (p) => {
    const c = State.chats.find((x) => x.sid === p.sid);
    if (c && !c.sending) void submit(p.text, c, "EasyIsland");
  });

  log.addEventListener("scroll", () => {
    const was = lastTop;
    lastTop = log.scrollTop;
    if (glide.gliding) return;
    const near = log.scrollHeight - log.scrollTop - log.clientHeight < 40;
    // Away from the bottom without having gone up: the conversation grew, it
    // was not the user. Only going up stops following the reply.
    if (stick && !near && log.scrollTop >= was - 1) {
      log.scrollTop = log.scrollHeight;
      return;
    }
    stick = near;
    jumpBtn.style.display = stick ? "none" : "";
  });
  // A photo of a message has its height only once loaded ("load" does not bubble).
  log.addEventListener("load", () => { if (stick && !glide.gliding) log.scrollTop = log.scrollHeight; }, true);
  // A diagram drawn after its answer was laid (core/diagram.ts).
  log.addEventListener("md-grew", () => { if (stick) log.scrollTop = log.scrollHeight; });
  jumpBtn.addEventListener("click", () => {
    stick = true;
    log.scrollTop = log.scrollHeight;
    jumpBtn.style.display = "none";
    input.focus();
  });
  function toBottom() {
    if (stick) glide.to(State.chat.sending);
    else jumpBtn.style.display = "";
  }
  const lineShows = () => State.mode === "expanded" || isPopped("chat");
  const typeLine = new TypeLine(lineShows, toBottom);
  folderBtn.addEventListener("click", () => void toggleFolderMenu());
  mic.addEventListener("click", () => void dictate());
  // 📎: the same menu as «@», with File… and Cartella…
  clip.addEventListener("click", () => {
    subMenu = [
      { name: "file", hint: t("Uno o più file dal PC"), run: () => void pick(false) },
      { name: "cartella", hint: t("Un'intera cartella"), run: () => void pick(true) },
    ];
    slashSel = 0;
    menuPrefix = "@";
    renderMenu();
    input.focus();
  });
  externalSend = (q) => void submit(q);
  externalFill = (text) => {
    setInput(text);
    input.focus();
    input.setSelectionRange(input.value.length, input.value.length);
  };
  externalReopen = (id) => void reopen(id);
  externalResume = async (id, query) => {
    await reopen(id);
    if (State.chat.logId === id && !State.chat.sending) void submit(query);
  };
  externalFresh = () => {
    if (State.chat.history.length || State.chat.sending || panesOf(State.chat).length > 1) openNew();
    else void Bridge.chatReset(State.chatSid);
  };
  fresh.addEventListener("click", startOver);
  send.addEventListener("click", () => {
    // While a reply is written the button is "Ferma" (not for "Chiedi a questa sessione").
    const c = State.chat;
    // Writing on its own after background work: «Ferma» stops it (a message goes in as usual).
    if (c.working && !c.sending && !input.value.trim() && !c.attach.length) {
      c.working = false;
      c.streamed = "";
      c.background = [];
      void Bridge.chatStop(c.sid);
      State.notify();
      return;
    }
    if (c.sending) {
      if (input.value.trim()) {
        enqueue();
        return;
      }
      if (!c.session && !c.stopping) {
        takeBackUnread(c);
        c.stopping = true;
        void Bridge.chatStop(c.sid);
      }
      return;
    }
    void submit();
  });
  input.addEventListener("input", () => {
    updateSendBtn();
    updateCalc();
    fit();
    saveDraft(input.value);
    keepDraft(State.chat, input.value);
    slashSel = 0;
    updateSlash();
    refreshTips(true);
    onHeightChange();
  });
  input.addEventListener("paste", (e) => {
    const items = Array.from((e as ClipboardEvent).clipboardData?.items ?? []);
    // Text pastes as text; files or a picture join the question.
    if (!items.some((i) => i.kind === "file")) return;
    e.preventDefault();
    void pasteFile();
  });
  input.addEventListener("keydown", (e) => {
    const k = e as KeyboardEvent;
    e.stopPropagation(); // Escape closes the island, not the chat
    if (k.ctrlKey && !k.altKey && k.key.toLowerCase() === "f") {
      e.preventDefault();
      finder.open();
      return;
    }
    if (k.ctrlKey && !k.altKey && k.key.toLowerCase() === "b") {
      e.preventDefault();
      showSide(!(narrow ? overlay : sideOpen));
      return;
    }
    if (k.ctrlKey && !k.altKey && k.key.toLowerCase() === "n") {
      e.preventDefault();
      startOver();
      return;
    }
    if (slashItems.length) {
      if (k.key === "ArrowDown" || k.key === "ArrowUp") {
        e.preventDefault();
        slashSel = (slashSel + (k.key === "ArrowDown" ? 1 : slashItems.length - 1)) % slashItems.length;
        updateSlash();
        return;
      }
      if (k.key === "Tab" || (k.key === "Enter" && !k.shiftKey)) {
        e.preventDefault();
        pickSlash(slashSel);
        return;
      }
      if (k.key === "Escape") {
        // Esc closes the menu; the field keeps what was written (or gets back what «/» set aside).
        if (slashStash != null) {
          setInput(slashStash);
          slashStash = null;
        } else {
          subMenu = null;
          slashItems = [];
          renderMenu();
        }
        return;
      }
    }
    if (k.key === "Tab" && !k.shiftKey && PLACEHOLDER.test(input.value)) {
      e.preventDefault();
      selectPlaceholder(input);
      return;
    }
    if (k.key === "Escape" && editing != null) {
      cancelEdit();
      return;
    }
    // ↑ in the empty field: the last question back, to change and send again.
    if (k.key === "ArrowUp" && input.value === "" && !State.chat.sending) {
      const last = [...State.chatHistory].reverse().find((m) => m.role === "user");
      if (last) {
        e.preventDefault();
        setInput(last.content);
      }
      return;
    }
    if (k.key === "Enter" && !k.shiftKey && !k.isComposing) {
      e.preventDefault();
      // While it answers: in the queue (a command still runs); Ctrl+Enter stops the reply and sends this at once.
      const typed = input.value.trim();
      if (State.chat.sending && typed && !(typed.startsWith("/") && runSlash(typed))) {
        enqueue();
        if (k.ctrlKey) sendNow(State.chat.queue.length - 1);
        return;
      }
      // Empty field under a command the chat offered: Enter is «▶ Esegui» (Edoardo,
      // 16 Nov 2026). Still a gesture of the user's, on that one button.
      if (!typed && !State.chat.sending && !State.chat.attach.length) {
        const run = log.querySelector<HTMLButtonElement>(".msg-actions.last .msg-run");
        if (run && !run.disabled) {
          run.click();
          return;
        }
      }
      // A calculation: Enter copies the result, Ctrl+Enter still asks Claude.
      if (calcResult != null && !k.ctrlKey) void copyCalc();
      else void submit();
    }
  });

  return {
    el,
    sync() {
      placeTerminal();
      placeDocs();
      renderTabs();
      const file = State.droppedFile;
      const text = State.chatText;
      const win = State.chatWindow;
      const asked = State.chatSession;
      const pick = State.windowPick;
      const attach = State.chatAttach;
      const wantChip = pick
        ? (pick.over ? t("Lascia per allegare: {name}", { name: pick.over }) : t("Lascia il personaggio su una finestra"))
        : asked
        ? t("Sessione {name} · copia in sola lettura", { name: asked.name })
        : text
        ? `${text.label} · ${t("{n} caratteri", { n: text.text.length.toLocaleString(locale()) })}`
        : win
        ? windowLabel(win)
        : file?.name ?? "";
      const assistant = State.chat.assistant;
      const sending = State.chat.sending || State.chat.working;
      const streamed = State.chat.streamed;
      const ownFolder = State.chat.folder;
      folderBtn.style.display = State.settings.chatTerminal === true && !asked ? "" : "none";
      // The project's branch: read again when the conversation or the project change and when a reply ends (an agent may have moved it).
      const branchKey = ownFolder && !sending ? `${State.chatSid}|${ownFolder}` : "";
      if (ownFolder && branchKey && branchKey !== branchRead) {
        const folder = ownFolder;
        void Bridge.chatBranch(folder).then((b) => {
          if ((branches.get(folder) ?? "") === (b ?? "")) return;
          branches.set(folder, b ?? "");
          State.notify();
        });
      }
      branchRead = branchKey;
      // Its pull request: when a reply ends and the project shows, at most every 60 s.
      if (ownFolder && !sending && State.settings.chatTerminal === true && Date.now() - (prs.get(ownFolder)?.at ?? 0) > 60_000) {
        const folder = ownFolder;
        prs.set(folder, { pr: prs.get(folder)?.pr ?? null, at: Date.now() });
        void Promise.resolve(Bridge.chatPullRequest(folder)).then((pr) => {
          prs.set(folder, { pr: pr && pr.state === "OPEN" ? pr : null, at: Date.now() });
          State.notify();
        });
      }
      const pr = ownFolder && State.settings.chatTerminal === true ? prs.get(ownFolder)?.pr ?? null : null;
      prBtn.style.display = pr ? "" : "none";
      if (pr) {
        const mark = pr.failed.length ? `✗ ${pr.failed.length}` : pr.pending ? "…" : "✓";
        const label = `#${pr.number} ${mark}`;
        if (prBtn.textContent !== label) prBtn.textContent = label;
        prBtn.classList.toggle("failed", pr.failed.length > 0);
        prBtn.title = `${pr.title}\n${t("Controlli: {ok} riusciti, {ko} non riusciti, {wait} in corso.", { ok: pr.passed, ko: pr.failed.length, wait: pr.pending })}`;
      }
      const branch = ownFolder ? branches.get(ownFolder) ?? "" : "";
      const [ctxUsed, ctxSize] = State.chat.context ?? [0, 0];
      const ctxShare = ctxSize ? Math.min(100, Math.round(ctxUsed / ctxSize * 100)) : 0;
      contextMeter.style.display = ctxUsed ? "" : "none";
      // Another conversation, or one emptied: the panel spoke of the old one.
      if (ctxPanel.style.display !== "none" && (!ctxUsed || State.chat.sid !== ctxSid)) closeCtxPanel();
      const heavy = ctxUsed >= HEAVY_CONTEXT;
      contextMeter.classList.toggle("full", ctxShare >= 80 || heavy);
      contextMeter.classList.toggle("heavy", heavy);
      contextMeter.classList.toggle("sized", ctxSize > 0);
      contextMeter.style.setProperty("--p", `${ctxShare}%`);
      contextPct.textContent = ctxSize ? `${ctxShare}%` : `${Math.round(ctxUsed / 1000)}k`;
      contextMeter.title = ctxSize
        ? t("Contesto: {used} di {size} token", { used: ctxUsed.toLocaleString(locale()), size: ctxSize.toLocaleString(locale()) })
        : t("Contesto: {used} token", { used: ctxUsed.toLocaleString(locale()) });
      contextMeter.title += `
${heavy ? t("Ogni passo rilegge tutto il contesto: clic per vedere cosa lo riempie e compattarlo.") : t("Clic per vedere cosa lo riempie.")}`;
      drawTotals();
      // The panel open: fresh numbers when a turn ends.
      if (ctxPanel.style.display !== "none" && ctxWasSending && !State.chat.sending) loadCtxUsage();
      ctxWasSending = State.chat.sending;
      const folderLabel = ownFolder ? folderName(ownFolder) : t("Progetto…");
      const folderKey = `${folderLabel}|${branch}`;
      if (folderBtn.dataset.label !== folderKey) {
        folderBtn.dataset.label = folderKey;
        folderBtn.replaceChildren(folderLabel, ...(branch ? [h("span", { class: "folder-branch", text: ` · ${branch}` })] : []));
      }
      headCrumb.style.display = ownFolder ? "" : "none";
      if (ownFolder && headCrumb.dataset.label !== folderKey) {
        headCrumb.dataset.label = folderKey;
        headCrumb.replaceChildren(h("span", { class: "chat-crumb-name", text: `📁 ${folderLabel}` }), ...(branch ? [h("span", { class: "chat-crumb-branch", text: ` · ${branch}` })] : []));
      }
      tip(folderBtn, ownFolder
        ? [ownFolder, branch && t("Branch: {name}", { name: branch })].filter(Boolean).join("\n")
        : t("Scegli la cartella del progetto per questa chat"));
      const chipKey = `${pick ? "pick" : ""}${wantChip}${win && !pick ? win.path : ""}|${assistant?.id ?? ""}`;
      if (chipRow.dataset.label !== chipKey) {
        chipRow.dataset.label = chipKey;
        clear(chipRow);
        // The window can be taken away until the first question goes.
        const removable = !pick && !asked && !text && win && State.chatHistory.length === 0;
        const removeWin = () => {
          State.chatWindow = null;
          Sound.play("blip");
          State.notify();
          input.focus();
        };
        if (wantChip) {
          const chip = contextChip(wantChip, !pick && !asked && !text && win ? win.thumb : undefined, removable ? removeWin : undefined);
          if (pick) chip.classList.add("pick");
          chipRow.append(chip);
        }
        if (assistant && !pick) {
          // The assistant can be taken away until the first question goes.
          const removable = State.chatHistory.length === 0;
          chipRow.append(contextChip(`${assistant.icon || "🤖"} ${assistant.name}`, undefined, removable ? () => { dropAssistant(); input.focus(); } : undefined, t("Togli l'assistente")));
        }
      }
      const attachKey = `${attach.map((a) => a.path).join("|")}|${textAttach?.text.length ?? ""}`;
      if (attachRow.dataset.key !== attachKey) {
        attachRow.dataset.key = attachKey;
        clear(attachRow);
        if (textAttach) {
          attachRow.append(attachChip("📋", `${textAttach.label} · ${t("{n} caratteri", { n: textAttach.text.length.toLocaleString(locale()) })}`, textAttach.label, t("Togli il testo"), () => {
            textAttach = null;
            attachRow.dataset.key = "";
            State.notify();
            input.focus();
          }));
        }
        for (const a of attach) {
          const chip = attachChip(a.folder ? "📁" : "📄", a.name, a.path, a.folder ? t("Togli la cartella") : t("Togli il file"), () => {
            State.chatAttach = State.chatAttach.filter((x) => x !== a);
            Sound.play("blip");
            State.notify();
            input.focus();
          });
          if (markable(a)) dressPicture(chip, a);
          attachRow.append(chip);
        }
        onHeightChange();
      }

      const picked = hasModes(State.chatEngine) ? effortOf(State.chat) : "";
      const effort = picked === "auto"
        ? `${t("Automatico")}${State.chat.autoEffort ? `: ${efforts().find(([id]) => id === State.chat.autoEffort)?.[1] ?? State.chat.autoEffort}` : ""}`
        : hasModes(State.chatEngine) ? efforts().find(([id]) => id && id === picked)?.[1] : undefined;
      engineBtn.textContent = State.chat.onlyEasy
        ? `📒 ${t("Solo EasyIsland")} ▾`
        : `${engineLabel({ ...State.settings, chatEngine: State.chatEngine })}${effort ? ` · ${effort.toLowerCase()}` : ""} ▾`;
      // Asking a session: Claude Code answers, whatever the chat's engine.
      engineBtn.style.display = asked ? "none" : "";
      folderBtn.style.display = asked ? "none" : "";
      slashQuickBtn.style.display = asked ? "none" : "";
      atQuickBtn.style.display = asked ? "none" : "";
      exportBtn.style.display = State.chatHistory.length ? "" : "none";
      // ↗: only for a Claude Code conversation that has started, never on a session copy.
      desktopBtn.style.display = State.chatEngine === "subscription" && State.chatHistory.length && !asked ? "" : "none";
      desktopBtn.classList.toggle("on", State.chatDesktop);
      const deskSpan = desktopBtn.querySelector("span");
      if (deskSpan) deskSpan.textContent = State.chatDesktop ? t("Aperta in Claude Desktop") : t("Continua in Claude Desktop");
      tip(desktopBtn, State.chatDesktop
        ? t("La conversazione è proseguita in Claude Desktop: ciò che scrivi lì torna qui. Clic per riaprirla lì")
        : t("Continua in Claude Desktop, con tutta la conversazione"));
      if (State.chatDesktop && !sending && Date.now() - pulledAt > 4000) void pullDesktop(State.chat, false);
      // 🔌: only while a remote connection is open, never on a session copy.
      const remote = remoteData();
      remoteBtn.style.display = remote.connected && !asked ? "" : "none";
      remoteBtn.classList.toggle("on", !!remote.linked);
      remoteBtn.querySelector<HTMLElement>(".remote-name")!.textContent = remote.name || remote.host || "";
      tip(remoteBtn, remote.linked
        ? t("La chat lavora su {n}: ogni comando lì chiede Consenti / Nega. Clic per scollegarla", { n: remote.name || remote.host || "" })
        : t("Collega la chat a {n}, il PC aperto in Accesso remoto", { n: remote.name || remote.host || "" }));
      el.querySelector(".chat-card")?.classList.toggle("remote", !!remote.linked && !asked);
      // "Automatica": only with Modalità terminale, never on a session copy.
      // The «Server» engine (easymemory) always has its modes: they act on the server.
      const terminal = (State.settings.chatTerminal === true || engineOf(State.chat) === "server") && !asked;
      const auto = terminal && State.chatAuto;
      const free = auto && !!State.chat.free && State.chatEngine !== "antigravity";
      autoBtn.style.display = terminal ? "" : "none";
      const group = panesOf(State.chat);
      teamBtn.style.display = !asked && !State.chat.onlyEasy && group.length < MAX_MATES ? "" : "none";
      tip(teamBtn, t("Fai entrare un altro motore: lavora in un riquadro accanto e il primo gli affida la sua parte"));
      if (group.length < 2) toAll = false;
      allBtn.style.display = group.length > 1 ? "" : "none";
      allBtn.classList.toggle("on", toAll);
      allBtn.setAttribute("aria-pressed", String(toAll));
      tip(allBtn, toAll ? t("Ciò che scrivi va a tutti i motori. Clic: solo a quello scelto") : t("Ciò che scrivi va solo al motore scelto. Clic: a tutti"));
      previewBtn.style.display = terminal && State.settings.chatPreview !== false ? "" : "none";
      const away = isPopped("chat");
      if (away !== popShown) {
        popShown = away;
        popBtn.replaceChildren(svg(away ? ICONS.popIn : ICONS.popOut, 12), h("span", { text: away ? t("Rimetti nell'isola") : t("Apri in una finestra") }));
        tip(popBtn, away ? t("Rimetti la chat nell'isola") : t("Apri la chat in una finestra"));
      }
      moreBtn.classList.toggle("on", State.chatDesktop || away);
      previewBtn.classList.toggle("on", State.previewOpen);
      tip(previewBtn, State.previewOpen ? t("Chiudi l'Anteprima") : t("Anteprima: file e pagine web accanto alla chat"));
      autoBtn.classList.toggle("on", auto);
      autoBtn.classList.toggle("free", free);
      const claudeMode = terminal && !auto && hasModes(engineOf(State.chat)) ? State.chat.mode : "";
      autoBtn.classList.toggle("mode", !!claudeMode);
      const modeLabel = free ? t("Libera") : auto ? t("Automatica") : claudeMode === "plan" ? t("Piano") : claudeMode === "acceptEdits" ? t("Accetta modifiche") : t("Manuale");
      const labelEl = autoBtn.querySelector("span");
      if (labelEl && labelEl.textContent !== modeLabel) labelEl.textContent = modeLabel;
      el.querySelector(".chat-card")?.classList.toggle("auto", auto);
      el.querySelector(".chat-card")?.classList.toggle("free", free);
      const agy = State.chatEngine === "antigravity";
      tip(autoBtn, free
        ? t("Libera: comandi e modifiche nella cartella vanno senza chiedere; prima del primo comando di ogni domanda EasyIsland salva la cartella e «⟲ File» rimette com'era. Chiedono sempre: pubblicare, inviare, il sistema, cancellare fuori dalla cartella, le password. Clic per tornare a Consenti / Nega")
        : claudeMode === "plan"
        ? (agy ? t("Piano: Antigravity legge e prepara un piano senza cambiare niente; lo approvi dalla card e poi lavora. Clic: Automatica")
          : t("Piano: Claude Code legge e prepara un piano senza cambiare niente; lo approvi dalla card e poi lavora. Clic: Automatica"))
        : claudeMode === "acceptEdits"
        ? t("Accetta modifiche: le modifiche ai file vanno senza chiedere, i comandi chiedono ancora. Clic: Piano")
        : agy
        ? (auto ? t("Automatica: Antigravity decide da solo quali comandi eseguire, come nella sua modalità Turbo. Clic per tornare a Consenti / Nega")
          : t("Manuale: ogni comando chiede Consenti / Nega. Clic: Accetta modifiche, poi Piano, poi Automatica"))
        : State.chatEngine === "subscription"
        ? (auto ? t("Automatica: Claude Code decide da solo e blocca le azioni rischiose. Clic: Libera")
          : t("Manuale: ogni comando e modifica chiede Consenti / Nega. Clic: Accetta modifiche, poi Piano, poi Automatica"))
        : (auto ? t("Automatica: comandi e modifiche normali vanno da soli; cancellare, pubblicare, installare o cambiare il sistema chiede ancora. Clic: Libera")
          : t("Manuale: ogni comando e modifica chiede Consenti / Nega. Clic: Automatica, comandi e modifiche normali vanno da soli")));
      // The conversation's title: as the history has it, else its first question.
      const lead = leadOf(State.chat);
      const known = lastList.find((x) => x.id === lead.logId)?.title;
      const fullTitle = known ?? lead.history.find((m) => m.role === "user")?.content ?? "";
      titleEl.textContent = shortTitle(fullTitle);
      titleEl.title = fullTitle;
      // The history, read the first time the chat shows with its sidebar open.
      if (!historyRead && layout.classList.contains("side-open") && State.view === "prompt") {
        historyRead = true;
        void refreshHistory();
      }
      // The sidebar follows the conversations' states (working, answered, asking).
      const sideKey = `${State.chatSid}|${State.pendingApproval?.chatSid ?? ""}|${State.chats.map((c) => `${c.sid}${c.sending ? "s" : ""}${c.unread ? "u" : ""}${c.logId ?? ""}${c.history.length ? "h" : ""}${c.folder ?? ""}${c.mateOf ?? ""}`).join(",")}`;
      if (sideKey !== side.dataset.key) {
        side.dataset.key = sideKey;
        renderSide();
      }
      panes.draw(State.chat);
      const thinking = sending;
      const count = State.chatHistory.length + (thinking ? 0.5 : 0) + (streamed ? 0.25 : 0) + (sending ? 0.125 : 0) + State.chats.indexOf(State.chat) * 1000;
      if (count !== renderedCount) {
        renderedCount = count;
        const restore = drawnSid === State.chat.sid ? keepPlace(log) : null;
        drawnSid = State.chat.sid;
        clear(log);
        streamEl = null;
        const list = State.chatHistory;
        list.forEach((m, i) => {
          const row = withActions(bubble(m), m, i, i === list.length - 1);
          // Options to answer with: only under the last reply; under the others the one picked.
          row.querySelectorAll<HTMLButtonElement>(".md-choice").forEach((b) => {
            const next = list[i + 1];
            b.disabled = i !== list.length - 1 || sending || !!asked;
            b.classList.toggle("picked", next?.role === "user" && next.content.trim() === b.dataset.choice);
          });
          if (entering.delete(m)) row.classList.add("enter");
          log.append(row);
        });
        const recap = !thinking && !sending ? recapCard(State.chat, MD_HOOKS, () => {
          renderedCount = -1;
          State.notify();
        }) : null;
        if (recap) log.append(recap);
        if (!thinking && !sending && !asked && reviewable()) log.append(secondRow());
        if (thinking && streamed) {
          streamEl = h("div", { class: "chat-row" });
          log.append(streamEl);
        }
        if (thinking) log.append(h("div", { class: "chat-row" }, typeLine.el));
        restore?.();
        lastTop = log.scrollTop;
        toBottom();
        convMap.refresh();
      }
      // The growing reply: only its bubble is redrawn.
      const split = splitStatus(streamed);
      const status = split.status;
      const body = afterCut(split.body, State.chat.streamCut);
      if (streamEl && streamEl.dataset.len !== String(body.length)) {
        streamEl.dataset.len = String(body.length);
        streamEl.style.display = body ? "" : "none";
        streamEl.replaceChildren(...(body ? [bubble({ id: 0, role: "assistant", content: body }, true).firstChild!] : []));
        flowIn.drawn(streamEl);
        toBottom();
        convMap.refresh();
      }
      if (!thinking) flowIn.reset();
      // What it is doing now types itself under the reply.
      if (thinking) typeLine.set(streamed ? status : null, stepStart(State.chat));
      else typeLine.reset();
      // The waiting permission, always the last thing in the conversation.
      const req = State.pendingApproval?.source === "chat" && (!State.pendingApproval.chatSid || State.pendingApproval.chatSid === State.chatSid)
        ? State.pendingApproval : null;
      // Another engine of the conversation asks: the card is in its pane, when that is in sight.
      const asker = !req && State.pendingApproval?.source === "chat" ? State.pendingApproval : null;
      const there = panes.home(asker?.chatSid);
      if (asker && there) {
        const key = `${asker.requestId}|${asker.command}|${asker.always ?? ""}`;
        if (askKey !== key) {
          askKey = key;
          fillAsk(asker);
        }
        if (there.lastChild !== askEl) {
          there.append(askEl);
          panes.bottom(asker.chatSid!);
        }
      } else if (req) {
        const key = `${req.requestId}|${req.command}|${req.always ?? ""}`;
        if (askKey !== key) {
          askKey = key;
          fillAsk(req);
        }
        if (log.lastChild !== askEl) {
          log.append(askEl);
          toBottom();
        }
      } else if (chatCard()) {
        const card = chatCard()!;
        const key = `card|${card.id}`;
        if (askKey !== key) {
          askKey = key;
          fillCard(card);
        }
        if (log.lastChild !== askEl) {
          log.append(askEl);
          toBottom();
        }
      } else if (State.chat.plan && !sending && State.chat.mode === "plan") {
        const key = `plan|${State.chat.sid}|${State.chat.plan.length}`;
        if (askKey !== key) {
          askKey = key;
          fillAgyPlan(State.chat);
        }
        if (log.lastChild !== askEl) {
          log.append(askEl);
          toBottom();
        }
      } else if (askKey) {
        askKey = "";
        askEl.remove();
      }
      // An empty conversation: its quiet picture (Impostazioni → Chat → «Chat vuota»).
      const blank = !State.chatHistory.length && !sending && !req && !asked && group.length < 2;
      empty.show(blank ? emptyArt(State.settings.chatEmptyArt, State.chat.sid) : null);
      showRecent(blank);
      refreshTips();
      const elsewhere = !there && State.pendingApproval?.source === "chat" && State.pendingApproval.chatSid && State.pendingApproval.chatSid !== State.chatSid
        ? State.chats.find((c) => c.sid === State.pendingApproval?.chatSid) : undefined;
      const otherText = elsewhere
        ? t("«{name}» chiede un permesso: apri", { name: elsewhere.mateOf ? paneName(elsewhere) : elsewhere.history.find((m) => m.role === "user")?.content.slice(0, 50) || t("Nuova chat") })
        : "";
      if (otherAsk.textContent !== otherText) {
        otherAsk.textContent = otherText;
        otherAsk.style.display = otherText ? "" : "none";
        onHeightChange();
      }

      if (State.chatDraft != null) {
        setInput(State.chatDraft);
        State.chatDraft = null;
        drafted = true;
      }
      if (State.chatInsert != null) {
        const before = input.value.trimEnd();
        setInput(`${before}${before ? " " : ""}${State.chatInsert} `);
        State.chatInsert = null;
        drafted = true;
      }
      input.placeholder = asked
        ? t("Chiedi alla sessione {name}…", { name: asked.name })
        : toAll ? t("Scrivi a tutti i motori…")
        : group.length > 1 ? t("Scrivi a {who}…", { who: paneName(State.chat) })
        : State.chatHistory.length === 0 ? t("Chiedimi qualsiasi cosa… / comandi · @ allegati") : t("Continua…");

      // The field stays on while it answers: what is written waits in the queue.
      input.disabled = false;
      updateSendBtn();
      renderQueue();
      renderBackground();
      // Only when there is something to forget.
      // In the sidebar when it is open; here only when there is something to leave.
      fresh.style.display = !layout.classList.contains("side-open") && (State.chatHistory.length > 0 || file || text || win || asked || attach.length || assistant || textAttach) ? "" : "none";
      mic.disabled = sending;
      clip.disabled = sending || !!asked;
    },
    // The sidebar open in an empty chat: the island tall enough for a few conversations.
    fitHeight() {
      if (!layout.classList.contains("side-open") || State.chatHistory.length) return 0;
      return Math.min(26 + historyRows.scrollHeight + 90, 460);
    },
    focus() {
      input.focus();
      fit();
      // A drafted question keeps its text: the cursor goes after it.
      if (drafted) input.setSelectionRange(input.value.length, input.value.length);
      else input.select();
      drafted = false;
    },
  };
}
