// Several engines in one conversation, each in its pane (15 Dec 2026, Edoardo:
// «voglio che ci siano entrambi i motori, anche divisi in riquadri, e mi faccia
// vedere il loro lavoro»). docs/chat.md → Più motori; Rust side in team.rs.
//
// Every pane is a conversation of its own (State.chats), tied to the first one
// by `mateOf`. The pane on screen (State.chat) is the chat's usual log, with the
// field under it; the others are drawn here, live, and a click puts them on
// screen. Alone, the panes are not there: the log lays out as it always did.

import { h, svg, tip } from "./dom";
import { ICONS } from "./icons";
import { Bridge } from "../core/bridge";
import { t } from "../core/i18n";
import { CHAT_ENGINES, State, type ChatEngine, type ChatMessage, type ChatSessionState } from "../core/state";
import { TypeLine, splitStatus, stepStart } from "./typeline";
import { ReplyBlocks } from "./chat-live";
import type { MarkdownHooks } from "../core/markdown";
import "./chat-panes.css";

/** Engines in one conversation, the first included (team.rs MAX_MATES). */
export const MAX_MATES = 9;
/** A pane narrower than this is no use: when not even two fit side by side they stack, only the one on screen open. */
const MIN_PANE = 250;
/** Lower than this the grid scrolls instead of squeezing them. */
const MIN_ROW = 160;
const GAP = 8;

/**
 * How `n` panes stand in `w`×`h`: side by side while they are wide enough, then
 * in a grid (23 Dec 2026, Edoardo: «le colonne si possono mettere in riquadri»).
 * 0 = stacked.
 */
export function paneColumns(n: number, w: number, h: number): number {
  let best = 0;
  let score = -1;
  for (let cols = n; cols >= 2; cols--) {
    const rows = Math.ceil(n / cols);
    const cw = (w - GAP * (cols - 1)) / cols;
    if (cw < MIN_PANE) continue;
    const ch = Math.max(MIN_ROW, (h - GAP * (rows - 1)) / rows);
    const over = rows * ch + GAP * (rows - 1) > h + 1;
    // Wide and tall enough is enough; full rows before a lone pane in the last
    // one; to scroll only when nothing holds them all, and then with as many
    // columns as fit.
    const s = over ? -1 : Math.min(1, cw / 420, ch / 280) - 0.15 * ((rows * cols - n) / n);
    if (best === 0 || s > score + 0.001) { score = s; best = cols; }
  }
  return best;
}
/** Messages drawn in a pane that is not on screen. */
const LAST = 30;

/** The conversation a pane belongs to (itself, when it is the first or alone). */
export function leadOf(c: ChatSessionState): ChatSessionState {
  return c.mateOf ? State.chats.find((x) => x.sid === c.mateOf) ?? c : c;
}

/** All the panes of `c`'s conversation, the first engine first. */
export function panesOf(c: ChatSessionState): ChatSessionState[] {
  const lead = leadOf(c);
  return [lead, ...State.chats.filter((x) => x.mateOf === lead.sid)];
}

export const engineFor = (c: ChatSessionState): ChatEngine => c.engineOverride ?? State.settings.chatEngine;

/** "Claude", "Antigravity": the engine's name without what is in brackets. */
export function engineName(id: string): string {
  return (CHAT_ENGINES.find((e) => e.id === id)?.name ?? id).replace(/\s*\(.*\)$/, "");
}

/** "Antigravity · grafica". */
export function paneName(c: ChatSessionState): string {
  return c.role ? `${engineName(engineFor(c))} · ${c.role}` : engineName(engineFor(c));
}

export interface PanesHost {
  /** A message drawn as in the log; the pane's own blocks (the log's hold one reply at a time). */
  row(m: ChatMessage, live: boolean, blocks: ReplyBlocks): HTMLElement;
  hooks(): MarkdownHooks;
  shows(): boolean;
  select(c: ChatSessionState): void;
  stop(c: ChatSessionState): void;
  close(c: ChatSessionState): void;
  /** A role written by hand in a pane's head. */
  renamed(c: ChatSessionState): void;
}

interface Pane {
  el: HTMLElement;
  head: HTMLElement;
  dot: HTMLElement;
  name: HTMLElement;
  role: HTMLElement;
  note: HTMLElement;
  stop: HTMLButtonElement;
  close: HTMLButtonElement;
  body: HTMLElement;
  stream: HTMLElement;
  line: TypeLine;
  blocks: ReplyBlocks;
  stick: boolean;
  drawn: string;
  len: number;
}

export class ChatPanes {
  readonly el: HTMLElement;
  /** Stacked: the island is too narrow for them side by side. */
  narrow = false;
  private main: HTMLElement;
  private panes = new Map<string, Pane>();
  /** The pane last brought in sight. */
  private seen = "";

  constructor(private readonly log: HTMLElement, private readonly host: PanesHost) {
    this.main = h("div", { class: "chat-pane on" }, log);
    this.el = h("div", { class: "chat-panes" }, this.main);
    new ResizeObserver(() => {
      if (this.split && this.arrange(this.el.childElementCount)) State.notify();
    }).observe(this.el);
  }

  get split(): boolean {
    return this.el.classList.contains("split");
  }

  /** The grid for `n` panes; true when they go from stacked to grid or back. */
  private arrange(n: number): boolean {
    const { clientWidth: w, clientHeight: hh } = this.el;
    if (!w) return false;
    const cols = paneColumns(n, w, hh);
    const narrow = cols === 0;
    const was = this.narrow;
    this.narrow = narrow;
    this.el.classList.toggle("narrow", narrow);
    // The last row may hold fewer: they share it all (tracks divisible by both).
    const last = cols ? n - cols * (Math.ceil(n / cols) - 1) : 1;
    this.el.style.gridTemplateColumns = narrow ? "" : `repeat(${cols * last}, minmax(0, 1fr))`;
    for (const el of this.el.children as HTMLCollectionOf<HTMLElement>) {
      const i = Number(el.style.order) || 0;
      el.style.gridColumn = narrow ? "" : `span ${i >= n - last ? cols : last}`;
    }
    return was !== narrow;
  }

  /** The panes as the conversations are now. */
  draw(active: ChatSessionState): void {
    const group = panesOf(active);
    const split = group.length > 1;
    if (this.el.classList.toggle("split", split) !== split || !split) {
      if (this.panes.size) {
        for (const p of this.panes.values()) p.line.reset();
        this.panes.clear();
        this.main.replaceChildren(this.log);
        this.el.replaceChildren(this.main);
      }
      if (!split) {
        this.el.classList.remove("narrow");
        this.el.style.gridTemplateColumns = "";
        this.main.style.gridColumn = "";
        this.narrow = false;
        return;
      }
    }
    for (const [sid, p] of this.panes) {
      if (group.some((c) => c.sid === sid)) continue;
      p.line.reset();
      p.el.remove();
      this.panes.delete(sid);
    }
    group.forEach((c, i) => {
      const on = c === active;
      const p = this.panes.get(c.sid) ?? this.make(c);
      if (on) {
        // Its head goes over the log, its own body waits.
        if (p.head.parentElement !== this.main) {
          for (const x of this.panes.values()) if (x.head.parentElement === this.main) x.el.prepend(x.head);
          this.main.prepend(p.head);
        }
        this.main.style.order = String(i);
        p.el.remove();
        p.line.reset();
      } else {
        if (p.el.parentElement !== this.el) this.el.append(p.el);
        p.el.style.order = String(i);
      }
    });
    this.arrange(group.length);
    if (this.seen !== active.sid) {
      this.seen = active.sid;
      if (!this.narrow && this.el.scrollHeight > this.el.clientHeight + 1) this.main.scrollIntoView({ block: "nearest" });
    }
    group.forEach((c, i) => {
      const p = this.panes.get(c.sid);
      if (!p) return;
      this.state(c, p, c === active, i === 0);
      if (c !== active) this.messages(c, p);
    });
  }

  /** Where the question of the pane `sid` goes; null when it is not in sight. */
  home(sid: string | undefined): HTMLElement | null {
    if (!sid || this.narrow || !this.split) return null;
    const p = this.panes.get(sid);
    return p?.el.isConnected ? p.body : null;
  }

  bottom(sid: string): void {
    const p = this.panes.get(sid);
    if (p) p.body.scrollTop = p.body.scrollHeight;
  }

  /** A piece of the reply of a pane that is not on screen: only it is drawn. */
  live(c: ChatSessionState): void {
    const p = this.panes.get(c.sid);
    if (!p?.el.isConnected) return;
    this.state(c, p, false, !c.mateOf);
    this.reply(c, p);
  }

  private make(c: ChatSessionState): Pane {
    const dot = h("span", { class: "pane-dot" });
    const name = h("span", { class: "pane-name" });
    const role = h("span", { class: "pane-role" });
    const note = h("span", { class: "pane-note" });
    const stop = h("button", { class: "pane-btn", title: t("Ferma solo questo motore") }, svg(ICONS.stop, 10)) as HTMLButtonElement;
    const close = h("button", { class: "pane-btn", title: t("Togli questo motore dalla conversazione"), text: "✕" }) as HTMLButtonElement;
    const head = h("div", { class: "pane-head" }, dot, name, role, note, stop, close);
    const body = h("div", { class: "pane-body" });
    const el = h("div", { class: "chat-pane" }, head, body);
    const pane: Pane = {
      el, head, dot, name, role, note, stop, close, body,
      stream: h("div", { class: "chat-row" }),
      line: new TypeLine(() => this.host.shows(), () => { if (pane.stick) body.scrollTop = body.scrollHeight; }),
      blocks: new ReplyBlocks(() => this.host.hooks()),
      stick: true, drawn: "", len: -1,
    };
    const now = () => State.chats.find((x) => x.sid === c.sid) ?? c;
    body.addEventListener("scroll", () => { pane.stick = body.scrollHeight - body.scrollTop - body.clientHeight < 40; });
    stop.addEventListener("click", (e) => { e.stopPropagation(); this.host.stop(now()); });
    close.addEventListener("click", (e) => { e.stopPropagation(); this.host.close(now()); });
    head.addEventListener("click", () => { if (State.chat.sid !== c.sid) this.host.select(now()); });
    // The messages too, but not for a link, a button or words being selected.
    body.addEventListener("click", (e) => {
      if ((e.target as Element).closest("a, button, summary, input, textarea, .md-path, .chat-ask")) return;
      const sel = body.ownerDocument.getSelection();
      if (sel && !sel.isCollapsed) return;
      this.host.select(now());
    });
    role.addEventListener("dblclick", (e) => { e.stopPropagation(); this.rename(now(), role); });
    tip(role, t("Doppio clic per cambiare la sua parte"));
    this.panes.set(c.sid, pane);
    return pane;
  }

  private rename(c: ChatSessionState, at: HTMLElement): void {
    const field = h("input", { class: "pane-rename", type: "text", value: c.role, maxlength: "40", spellcheck: "false", placeholder: t("la sua parte") }) as HTMLInputElement;
    let done = false;
    const end = (keep: boolean) => {
      if (done) return;
      done = true;
      field.replaceWith(at);
      if (keep && field.value.trim() !== c.role) {
        c.role = field.value.trim();
        this.host.renamed(c);
      }
    };
    field.addEventListener("click", (e) => e.stopPropagation());
    field.addEventListener("keydown", (e) => {
      e.stopPropagation();
      if ((e as KeyboardEvent).key === "Enter") end(true);
      else if ((e as KeyboardEvent).key === "Escape") end(false);
    });
    field.addEventListener("blur", () => end(true));
    at.replaceWith(field);
    field.focus();
    field.select();
  }

  private state(c: ChatSessionState, p: Pane, on: boolean, first: boolean): void {
    const req = State.pendingApproval;
    const asks = req?.source === "chat" && req.chatSid === c.sid;
    const busy = c.sending || c.working;
    const state = asks ? "ask" : busy ? "busy" : c.unread ? "unread" : "still";
    p.dot.dataset.state = state;
    set(p.name, engineName(engineFor(c)));
    set(p.role, c.role || (first ? "" : "…"));
    p.role.style.display = p.role.textContent ? "" : "none";
    // Stacked, the head is all one sees of it: what it is doing now.
    const doing = busy ? splitStatus(c.streamed).status : "";
    set(p.note, asks ? t("chiede un permesso")
      : !busy ? (c.history.length ? t("ha finito") : t("in attesa"))
      : this.narrow && !on && doing ? doing.replace(/[*_`>⚙]|💭/gu, "").trim()
      : t("al lavoro"));
    p.stop.style.display = c.sending && !c.stopping ? "" : "none";
    p.close.style.display = first ? "none" : "";
  }

  private messages(c: ChatSessionState, p: Pane): void {
    const last = c.history[c.history.length - 1];
    const key = `${c.history.length}|${last?.id ?? ""}|${last?.content.length ?? 0}|${c.sending || c.working ? 1 : 0}`;
    if (key !== p.drawn) {
      p.drawn = key;
      p.len = -1;
      const rows = c.history.slice(-LAST).map((m) => this.host.row(m, false, p.blocks));
      if (!rows.length && !c.sending) rows.push(h("div", { class: "pane-empty", text: t("Aspetta la sua parte dal primo motore. Se vuoi, clic qui e scrivigli tu.") }));
      if (c.sending || c.working) rows.push(p.stream, h("div", { class: "chat-row" }, p.line.el));
      p.body.replaceChildren(...rows);
    }
    this.reply(c, p);
    if (p.stick) p.body.scrollTop = p.body.scrollHeight;
  }

  private reply(c: ChatSessionState, p: Pane): void {
    if (!c.sending && !c.working) {
      p.line.reset();
      return;
    }
    const { body, status } = splitStatus(c.streamed);
    if (body.length !== p.len) {
      p.len = body.length;
      p.stream.style.display = body ? "" : "none";
      p.stream.replaceChildren(...(body ? [...this.host.row({ id: 0, role: "assistant", content: body }, true, p.blocks).childNodes] : []));
      if (p.stick) p.body.scrollTop = p.body.scrollHeight;
    }
    p.line.set(c.streamed ? status : null, stepStart(c));
  }
}

function set(el: HTMLElement, text: string): void {
  if (el.textContent !== text) el.textContent = text;
}

/**
 * «+ Motore»: the engines chosen in Impostazioni, those already here too (two
 * Claudes on two parts). One only: it comes in at once; more: a row of names, a click and it is in.
 * No form (Edoardo, 15 Dec 2026): what it does is told by the first engine.
 */
export function mateMenu(engines: () => Promise<ChatEngine[]>, here: () => ChatEngine[], join: (engine: ChatEngine) => void): { el: HTMLElement; toggle(): void } {
  const picks = h("div", { class: "mate-picks" });
  const el = h("div", { class: "mate-form" }, picks);
  el.style.display = "none";
  const close = () => { el.style.display = "none"; };
  const setup = () => h("button", { class: "mate-pick", text: t("Scegli i motori…"), onclick: () => { close(); void Bridge.openSettingsAt("chat", "multi-motore"); } });
  const toggle = () => {
    if (el.style.display !== "none") return close();
    void engines().then((list) => {
      if (list.length === 1) return join(list[0]!);
      picks.replaceChildren(
        h("span", { class: "engine-note", text: list.length ? t("Chi lavora con te?") : t("Nessun altro motore scelto in Impostazioni → Chat → Più motori.") }),
        ...list.map((id) => h("button", { class: "mate-pick", text: here().includes(id) ? t("Un altro {name}", { name: engineName(id) }) : CHAT_ENGINES.find((x) => x.id === id)?.name ?? id, onclick: () => { close(); join(id); } })),
        setup());
      el.style.display = "";
    });
  };
  el.addEventListener("keydown", (e) => { if ((e as KeyboardEvent).key === "Escape") { e.stopPropagation(); close(); } });
  return { el, toggle };
}
