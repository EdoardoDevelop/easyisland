// Claude Code hook events → island state; also Codex, Cursor, Copilot, Antigravity and any tool
// that sends `easyisland_agent` (the relay adds it: hook/src/agents.rs), each
// with a pill of its own (`agent:<id>`).
// Port of HookServer.processEvent / processPermissionRequest from the macOS app.
// Difference from macOS: no terminal filter. On Windows the hook fires from any
// terminal (Windows Terminal, VS Code, PowerShell…) and all of them are handled.

import { Bridge, onEvent } from "../core/bridge";
import { Sound } from "../core/sound";
import { State, type AskQuestion, type IslandLayout, type SessionHost } from "../core/state";
import type { Island } from "./island";
import { applyPlanTool, planStep } from "./plan";
import { Recap } from "./recap";
import { Daily } from "./daily";
import { risksOf } from "./risk";
import { t, tn } from "../core/i18n";
import { plainText } from "../core/markdown";
import { quickApproval } from "../views/strip";
import { isReversible, toolWords } from "../core/permits";
import * as Notices from "../notices/notices";
import { editJson } from "../core/md-diff";

const CLAUDE_ID = "integration_claude";

/** Clears the approval card if no decision was made before the hook gave up. */
let pendingTimeout: number | null = null;

interface HookPayload {
  hook_event_name?: string;
  request_id?: string;
  session_id?: string;
  /** The conversation of the chat that asks (its sid). */
  conv?: string;
  cwd?: string;
  message?: string;
  /** Notification: "idle_prompt" when Claude Code has been waiting for input for a minute. */
  notification_type?: string;
  /** UserPromptSubmit carries `prompt`; `message` belongs to Notification/Stop. */
  prompt?: string;
  tool_name?: string;
  tool_input?: Record<string, unknown>;
  /** Set by easyisland-hook.exe --chat: a connector call from the character's own chat. */
  easyisland_chat?: boolean;
  /** How long the app waits for the click, in seconds (pipe.rs); absent = DECISION_MS. */
  easyisland_wait_secs?: number;
  /** The chat engine asking (opencode.rs sends "opencode"); absent = Claude Code. */
  easyisland_engine?: string;
  /** A click in EasyIsland's preview: the site «Sempre» would allow for the conversation (permits.rs). */
  easyisland_site?: string;
  /** PermissionRequest: the rules Claude Code offers to remember ("Sempre"). */
  permission_suggestions?: unknown;
  /** Added by the relay (hook/src/diff.rs) to Edit / MultiEdit / Write. */
  easyisland_diff?: {
    file?: string; added?: number; removed?: number; too_big?: boolean;
    hunks?: { old: number; new: number; lines: string[] }[];
  };
  /** Codex's apply_patch: one diff per file. */
  easyisland_diffs?: HookPayload["easyisland_diff"][];
  /** Added by the relay to Stop: Claude's last message. */
  easyisland_last_message?: string;
  /** Added by the relay (hook/src/testrun.rs) to a test run: what its output said. */
  easyisland_tests?: TestVerdict;
  /** Another agent (Codex, Antigravity, any tool): its pill. */
  easyisland_agent?: { id?: string; name?: string; color?: string };
  /** The app to bring back on "Apri" when the agent says so (opencode_agent.rs: "opencode"). */
  easyisland_host?: string;
  /** The agent waits for an answer elsewhere (opencode forms, tasks): the island can only say so. */
  easyisland_waiting?: boolean;
  /** Cursor, Copilot CLI: a tool reported only after it ran, with no PreToolUse before it. */
  easyisland_after_only?: boolean;
  /** Claude Code's permission mode, on every event. */
  permission_mode?: string;
  /** PostToolUseFailure: why the tool failed (opencode_agent.rs puts opencode's message here too). */
  error?: string;
  /** PostToolUseFailure: the user stopped it. */
  is_interrupt?: boolean;
  /** PreCompact: "manual" (/compact) or "auto" (context full). */
  trigger?: string;
  /** Added by the relay: the agent's own process (hook/src/win.rs → agent_process). */
  easyisland_pid?: { pid?: number; exe?: string };
  /** Claude Code started in Cursor's terminal. */
  cursor?: boolean;
  /** Added by the relay from the session's environment. */
  entrypoint?: string;
  term_program?: string;
  wt_session?: string;
  vscode_pid?: string;
}

interface TestVerdict {
  status?: "passed" | "failed";
  passed?: number;
  failed?: number;
  skipped?: number;
  /** False: no summary in the output, only the failed exit status. */
  known?: boolean;
  unit?: string;
  reason?: string;
}

/**
 * "✓ Test · 12 superati", "✗ Test · 1 fallito su 13 · math › adds — Expected: 3…".
 * The ✓ / ✗ in front is what the ticker colours (views/ticker.ts).
 */
export function testStep(v: TestVerdict): string {
  const n = (x: number | undefined) => x ?? 0;
  const pkg = v.unit === "pacchetti";
  const skipped = n(v.skipped) ? t(", {n} saltati", { n: n(v.skipped) }) : "";
  if (v.status === "passed") {
    const ok = pkg ? tn("{n} pacchetto superato", "{n} pacchetti superati", n(v.passed)) : tn("{n} superato", "{n} superati", n(v.passed));
    return `✓ Test · ${ok}${skipped}`;
  }
  const total = n(v.passed) + n(v.failed);
  const failed = pkg ? tn("{n} pacchetto fallito su {total}", "{n} pacchetti falliti su {total}", n(v.failed), { total })
    : tn("{n} fallito su {total}", "{n} falliti su {total}", n(v.failed), { total });
  const head = v.known === false ? t("✗ Test falliti") : `✗ Test · ${failed}`;
  return v.reason ? `${head} · ${v.reason}` : head;
}

/** Where the session runs, from what the relay saw in its environment. */
/** The pill an event belongs to: Claude Code's, or the agent's (made on its first event). */
function taskFor(p: HookPayload): string {
  const a = p.easyisland_agent;
  if (!a?.id) {
    // Hooks not known as installed (a project's own settings.json can have
    // them): it shows for the session, a permission must never wait unseen.
    State.ensureClaudeTask();
    return CLAUDE_ID;
  }
  const id = `agent:${a.id}`;
  State.ensureAgentTask(id, a.name || a.id, a.color || "#8E939C");
  return id;
}

function sessionHost(p: HookPayload): SessionHost {
  if (p.easyisland_host === "opencode") return "opencode";
  // Antigravity (its Desktop app, or agy in a terminal): its own window, never
  // «a terminal» (17 Nov 2026: the island opened at the end of a command while
  // Edoardo was in Antigravity Desktop, and «Apri terminale» did nothing).
  if (p.easyisland_agent?.id === "antigravity") return "antigravity";
  // A task of EasyIsland (tasks.rs): "Apri" goes to Impostazioni → Flussi.
  if (p.easyisland_host === "compiti") return "compiti";
  // CLAUDE_CODE_ENTRYPOINT describes Claude Code; another agent may only have
  // inherited it from a terminal the Claude app opened.
  if (p.entrypoint === "claude-desktop" && !p.easyisland_agent) return "desktop";
  if (p.cursor) return "cursor";
  if (p.entrypoint === "claude-vscode" || p.term_program === "vscode" || p.vscode_pid) return "vscode";
  if (p.wt_session) return "wt";
  return "terminal";
}

/** The preview of an automation Claude wants to create: "Quando… / Allora…". */
function describeAutomation(input: Record<string, unknown>): string {
  const trig = (input.trigger ?? {}) as Record<string, unknown>;
  const str = (o: Record<string, unknown>, k: string) => String(o[k] ?? "").trim();
  const names = ["", t("lun"), t("mar"), t("mer"), t("gio"), t("ven"), t("sab"), t("dom")];
  const days = Array.isArray(trig.days) && trig.days.length && trig.days.length < 7
    ? (trig.days as number[]).map((d) => names[d] ?? d).join(", ")
    : t("ogni giorno");
  const src = (State.settings.widgets ?? []).find((w) => w.id === str(trig, "source"))?.name
    ?? State.tasks.find((x) => x.id === str(trig, "source"))?.name ?? str(trig, "source");
  const what_ = str(trig, "when") === "event" ? t("una novità") : str(trig, "when") === "any" ? t("un problema o una novità") : t("un problema");
  const when: Record<string, string> = {
    time: t("alle {time}, {days}", { time: str(trig, "time"), days }),
    startup: t("{n} secondi dopo l'avvio del PC", { n: Number(trig.delay ?? 30) || 30 }),
    unlock: t("quando sblocchi il PC"),
    wifi: t("quando ti colleghi alla rete {ssid}", { ssid: str(trig, "ssid") }),
    app: t("quando parte {exe}", { exe: str(trig, "exe") }),
    drive: t("quando colleghi una chiavetta o un disco"),
    folder: t("quando arriva un file in {folder}", { folder: str(trig, "folder") }),
    integration: t("quando {src} segnala {what}", { src, what: what_ }),
    foreground: t("quando passi a {exe}", { exe: str(trig, "exe") }),
    download: t("quando finisce un download"),
    call: t("quando arriva una chiamata"),
    agent: str(trig, "when") === "permission" ? t("quando un agente aspetta un permesso")
      : str(trig, "when") === "any" ? t("quando un agente finisce o aspetta un permesso") : t("quando un agente ha finito"),
    server: t("quando parte un server di sviluppo"),
    back: t("quando torni dopo {n} minuti di assenza", { n: Number(trig.minutes ?? 15) || 15 }),
    teams: str(trig, "when") === "end" ? t("quando finisce una riunione Teams") : t("quando inizia una riunione Teams"),
  };
  const filter = str(trig, "filter");
  const conds = (Array.isArray(input.conditions) ? input.conditions : []) as Record<string, unknown>[];
  const ifs = conds.map((c) => {
    const cdays = Array.isArray(c.days) && c.days.length && c.days.length < 7
      ? (c.days as number[]).map((d) => names[d] ?? d).join(", ") : t("ogni giorno");
    const what: Record<string, string> = {
      hours: t("tra le {from} e le {to}, {days}", { from: str(c, "from"), to: str(c, "to"), days: cdays }),
      wifi: t("sulla rete {ssid}", { ssid: str(c, "ssid") }),
      app: t("con {exe} aperto", { exe: str(c, "exe") }),
      foreground: t("con {exe} in primo piano", { exe: str(c, "exe") }),
      meeting: t("in riunione"),
      client: t("davanti al cliente"),
      idle: t("assente da {n} minuti", { n: Number(c.minutes ?? 10) || 10 }),
      battery: Number(c.percent ?? 0) > 0 ? t("con la batteria sotto il {n}%", { n: Number(c.percent) }) : t("a batteria"),
    };
    const w = what[str(c, "kind")] ?? str(c, "kind");
    return c.not === true ? t("non {what}", { what: w }) : w;
  });
  if (str(input, "repeat") === "every") ifs.push(t("al massimo ogni {n} minuti", { n: Number(input.every ?? 60) || 60 }));
  if (str(input, "repeat") === "day") ifs.push(t("una volta al giorno"));
  const actions = State.settings.actions ?? [];
  const steps = (Array.isArray(input.steps) ? input.steps : []) as Record<string, unknown>[];
  const what = steps.map((st) => {
    switch (str(st, "kind")) {
      case "quick": return t("esegue «{name}»", { name: actions.find((a) => a.id === str(st, "id"))?.name ?? str(st, "id") });
      case "notice": return t("mostra l'avviso «{title}»", { title: str(st, "title") || str(st, "text") });
      case "app": return t("apre {target}", { target: `${str(st, "target")}${str(st, "args") ? ` ${str(st, "args")}` : ""}` });
      case "url": return t("apre {target}", { target: str(st, "url") });
      case "chat": return t("chiede alla chat «{text}»", { text: str(st, "text") });
      case "task": return t("avvia il compito «{text}»", { text: str(st, "title") || str(st, "text") });
      case "wait": return t("aspetta {n} minuti", { n: Number(st.minutes ?? 5) || 5 });
      case "confirm": return t("chiede prima di continuare");
      case "agent": return t("fa lavorare l'agente su «{text}»", { text: str(st, "title") || str(st, "text") });
      case "ask": return t("ti chiede «{text}»", { text: str(st, "title") || str(st, "text") });
      case "decide": return t("sceglie la strada");
      case "foreach": return t("ripete per ogni voce di «{text}»", { text: str(st, "text") });
      default: return str(st, "kind");
    }
  });
  // A flow with links (flows.rs): one numbered line per step, with where it goes.
  const linked = steps.some((st) => str(st, "next") || str(st, "onError") || str(st, "kind") === "decide" || str(st, "kind") === "foreach");
  if (linked) {
    const nameOf = (st: Record<string, unknown>, i: number) => str(st, "node") || `s${i + 1}`;
    const label = (to: string) => (to === "end" ? t("fine") : to || t("il passo seguente"));
    const ops: Record<string, string> = { contains: t("contiene"), equals: t("è"), empty: t("è vuoto"), filled: t("non è vuoto"), else: t("altrimenti"), model: t("secondo il modello:") };
    what.forEach((w, i) => {
      const st = steps[i];
      const branches = (Array.isArray(st.branches) ? st.branches : []) as Record<string, unknown>[];
      const ways = branches.map((b) => str(b, "op") === "else"
        ? `${ops.else} → ${label(str(b, "to"))}`
        : `${str(b, "value")} ${ops[str(b, "op")] ?? str(b, "op")} ${str(b, "toMatch")}`.trim() + ` → ${label(str(b, "to"))}`);
      const next = str(st, "next");
      if (str(st, "onError")) ways.push(`${t("se non riesce")} → ${label(str(st, "onError"))}`);
      if (Number(st.retries ?? 0) > 0) ways.push(t("riprova {n} volte", { n: Number(st.retries) }));
      if (str(st, "kind") === "foreach") ways.push(`${t("ogni voce")} → ${label(str(st, "body"))}`);
      what[i] = `
  ${i + 1}. [${nameOf(st, i)}] ${w}` + (ways.length ? ` (${ways.join("; ")})` : next ? ` → ${label(next)}` : "");
    });
  }
  return [
    t("Creare l'automazione «{name}»", { name: str(input, "name") }),
    t("Quando: {when}", { when: (when[str(trig, "kind")] ?? str(trig, "kind")) + (filter ? t(" (solo «{filter}»)", { filter }) : "") }),
    ...(ifs.length ? [t("Se: {ifs}", { ifs: ifs.join(t(" e ")) })] : []),
    t("Allora: {what}", { what: (linked ? what.join("") : what.join(t(", poi "))) || t("niente") }),
  ].join("\n");
}

/** Fields given to a tool ({"Stato": "Fatto", "Scadenza": {…}}), as "Stato: Fatto, Scadenza: …". */
function fieldsText(v: unknown): string {
  if (!v || typeof v !== "object") return "";
  return Object.entries(v as Record<string, unknown>)
    .map(([k, x]) => `${k}: ${typeof x === "string" ? x : JSON.stringify(x)}`)
    .join(", ");
}

/** EasyIsland's own tools (agent.rs) in words, for the Consenti / Nega card. */
function easyislandTarget(name: string, input: Record<string, unknown>): string | null {
  const s = (k: string) => String(input[k] ?? "").trim();
  const short = (x: string, n = 160) => (x.length > n ? `${x.slice(0, n)}…` : x);
  switch (name) {
    // With what the user wrote in the chat (chat_login.rs): the site and the user, never the password.
    case "preview_login":
      if (input.from_chat !== true) return null;
      return s("user")
        ? t("Entrare in {site} con l'utente «{user}» e la password che hai scritto in chat", { site: s("site"), user: s("user") })
        : t("Entrare in {site} con la password che hai scritto in chat", { site: s("site") });
    case "open_app":
      return t("Aprire {target}", { target: `${s("target")}${s("args") ? ` ${s("args")}` : ""}` });
    case "open_url":
      return t("Aprire {target}", { target: s("url") });
    case "run_quick_action": {
      const a = (State.settings.actions ?? []).find((x) => x.id === s("id"));
      if (!a) return t("Eseguire l'azione rapida {id}", { id: s("id") });
      return a.kind === "script"
        ? t("Eseguire lo script «{name}»:", { name: a.name }) + `\n${a.script}`
        : t("Eseguire l'azione «{name}»", { name: a.name });
    }
    case "quick_action_create":
    case "quick_action_update": {
      const old = (State.settings.actions ?? []).find((x) => x.id === s("id"));
      const head = name === "quick_action_create"
        ? t("Creare l'azione rapida «{name}»", { name: s("name") })
        : t("Cambiare l'azione rapida «{name}»", { name: s("name") || old?.name || s("id") });
      // Whole: what the user approves is the code that will run.
      return [head, ...["target", "args", "script", "prompt", "keys"].filter(s).map(s)].join("\n");
    }
    case "quick_action_delete": {
      const a = (State.settings.actions ?? []).find((x) => x.id === s("id"));
      return t("Eliminare l'azione rapida «{name}»", { name: a?.name ?? s("id") });
    }
    case "island_layout_set":
    case "island_layout_undo": {
      const changes = Array.isArray(input._changes) ? (input._changes as unknown[]).map(String) : [];
      const head = name === "island_layout_undo" ? t("Rimettere l'isola com'era prima dell'ultima modifica") : t("Cambiare i pulsanti e le schede dell'isola");
      return [head, ...changes.map((c) => (c.startsWith("  ") ? c : `• ${c}`)), t("Nell'isola vedi già com'è; con Nega torna come prima.")].join("\n");
    }
    case "custom_create":
    case "custom_update": {
      let def = input.definition as { name?: string; actions?: { kind?: string; label?: string; script?: string }[] } | string | undefined;
      if (typeof def === "string") {
        try {
          def = JSON.parse(def) as { name?: string };
        } catch {
          def = undefined;
        }
      }
      // An update: what it changes, worked out by custom.rs on the real description and records (`annotate`).
      const changes = Array.isArray(input._changes) ? (input._changes as unknown[]).map(String) : null;
      const scripts = (def as { actions?: { kind?: string; label?: string; script?: string }[] } | undefined)?.actions?.filter((a) => a.kind === "script") ?? [];
      if (!scripts.length && !changes) return null;
      const label = String(input._name ?? "") || ((def as { name?: string } | undefined)?.name ?? s("id"));
      const head = name === "custom_create" ? t("Creare l'integrazione «{name}»", { name: label }) : t("Cambiare l'integrazione «{name}»", { name: label });
      const said = changes
        ? [changes.length ? t("Cosa cambia:") : t("Nessun campo tolto o cambiato."), ...changes.map((c) => `• ${c}`),
          t("Le schede salvate restano; la versione di prima viene copiata in integrazioni\\versioni.")]
        : [];
      return [head, ...said, ...scripts.map((a) => `${t("Con lo script «{name}»:", { name: a.label ?? "" })}\n${a.script ?? ""}`)].join("\n");
    }
    case "document_create": {
      const rows = Array.isArray(input.rows) ? input.rows.length : 0;
      const name = s("filename") || s("title") || s("template") || t("documento");
      return [
        t("Creare il documento Word «{name}»", { name }),
        ...(s("template") ? [t("Dal modello «{name}»", { name: s("template") })] : []),
        ...(rows ? [t("Con {n} righe: totali e IVA li calcola EasyIsland", { n: rows })] : []),
        ...(input.pdf ? [t("Anche in PDF, con Word")] : []),
        ...(s("folder") ? [t("Copia in {folder}", { folder: s("folder") })] : []),
        ...(s("body") ? [short(s("body"), 300)] : []),
      ].join("\n");
    }
    case "sheet_create": {
      const sheets = Array.isArray(input.sheets) ? (input.sheets as Record<string, unknown>[]) : [];
      const rows = sheets.reduce((n, sh) => n + (Array.isArray(sh?.rows) ? (sh.rows as unknown[]).length : 0), 0);
      return [
        t("Creare il foglio Excel «{name}»", { name: s("filename") || t("foglio") }),
        t("{n} fogli, {rows} righe", { n: sheets.length, rows }),
        ...sheets.slice(0, 6).map((sh) => `• ${short(String(sh?.name ?? ""), 60)}`),
        ...(s("folder") ? [t("Copia in {folder}", { folder: s("folder") })] : []),
      ].join("\n");
    }
    case "sheet_edit": {
      const cells = input.cells && typeof input.cells === "object" ? Object.entries(input.cells as Record<string, unknown>) : [];
      const append = Array.isArray(input.append) ? input.append.length : 0;
      return [
        t("Aggiornare una copia di {path}", { path: s("path") }),
        ...(s("sheet") ? [t("Foglio «{name}»", { name: s("sheet") })] : []),
        ...cells.slice(0, 12).map(([k, v]) => `• ${k} = ${short(typeof v === "string" ? v : JSON.stringify(v), 80)}`),
        ...(cells.length > 12 ? [t("…e altre {n} celle", { n: cells.length - 12 })] : []),
        ...(append ? [t("{n} righe aggiunte in fondo", { n: append })] : []),
        t("L'originale resta com'è"),
      ].join("\n");
    }
    case "document_pdf":
      return t("Fare il PDF di {path} con Word", { path: s("path") }) + (s("folder") ? `\n${t("Copia in {folder}", { folder: s("folder") })}` : "");
    case "pdf_merge": {
      const files = Array.isArray(input.files) ? input.files : [];
      const names = files.map((f) => (typeof f === "string" ? f : `${String((f as Record<string, unknown>)?.path ?? "")}${(f as Record<string, unknown>)?.pages ? ` (${String((f as Record<string, unknown>).pages)})` : ""}`));
      return [
        files.length === 1 ? t("Estrarre pagine in un PDF nuovo") : t("Unire {n} file in un PDF nuovo", { n: files.length }),
        ...names.slice(0, 12).map((n) => `• ${short(n, 120)}`),
        ...(s("folder") ? [t("Copia in {folder}", { folder: s("folder") })] : []),
      ].join("\n");
    }
    case "pdf_split": {
      const ranges = Array.isArray(input.ranges) ? input.ranges.map(String) : [];
      return [
        t("Dividere {path} in PDF nuovi", { path: s("path") }),
        ranges.length ? t("Pagine: {ranges}", { ranges: short(ranges.join(" · "), 200) }) : t("Un file per pagina"),
        ...(s("folder") ? [t("Copia in {folder}", { folder: s("folder") })] : []),
      ].join("\n");
    }
    case "document_template_add":
      return t("Aggiungere il modello di documento {path}", { path: s("path") }) + (s("name") ? ` → «${s("name")}»` : "");
    case "read_clipboard":
      return t("Leggere il testo negli appunti");
    case "write_clipboard":
      return t("Mettere negli appunti: {text}", { text: short(s("text")) });
    case "create_automation":
      return describeAutomation(input);
    case "notion_add_row":
      return t("Aggiungere a Notion ({db}): {values}", { db: s("database"), values: short(fieldsText(input.properties), 300) });
    case "notion_update_row":
      return t("Cambiare una riga di Notion: {values}", { values: short(fieldsText(input.properties), 300) });
    case "todo_add":
      return t("Aggiungere a To Do «{title}»", { title: s("title") }) + (s("due") ? t(", scade il {due}", { due: s("due") }) : "");
    case "todo_update": {
      const { id: _id, ...changes } = input;
      return t("Cambiare un'attività di To Do: {values}", { values: short(fieldsText(changes), 300) });
    }
    case "add_to_tray":
      return t("Mettere nel Vassoio {path}", { path: s("path") });
    case "move_to_work_folder": {
      const what = input.copy ? t("Copiare «{name}» nella cartella di lavoro", { name: s("name") }) : t("Spostare «{name}» nella cartella di lavoro", { name: s("name") });
      return s("folder") ? `${what} → ${s("folder")}` : what;
    }
    case "task_create": {
      const may = Array.isArray(input.may) ? input.may.map(String).filter(isReversible) : [];
      return [
        t("Creare il compito «{title}»", { title: s("title") || short(s("goal"), 60) }),
        short(s("goal"), 400),
        ...(s("when") ? [t("Quando: {when}", { when: s("when") })] : []),
        ...(may.length ? [t("Senza chiedere potrà: {list}", { list: may.map(toolWords).join(", ") })] : []),
      ].join("\n");
    }
    case "set_automation_enabled": {
      const a = (State.settings.automations ?? []).find((x) => x.id === s("id"));
      return input.enabled
        ? t("Accendere l'automazione «{name}»", { name: a?.name ?? s("id") })
        : t("Spegnere l'automazione «{name}»", { name: a?.name ?? s("id") });
    }
    default:
      return null;
  }
}

/** "mcp__agenda__create_event" + input → "agenda › create_event · {…}". */
function connectorTarget(tool: string, input: Record<string, unknown>): string {
  const own = /^mcp__easyisland__(.+)$/.exec(tool);
  if (own) {
    const said = easyislandTarget(own[1], input);
    if (said) return said;
  }
  const m = /^mcp__(.+?)__(.+)$/.exec(tool);
  const name = m ? `${m[1]} › ${m[2]}` : tool;
  const args = JSON.stringify(input);
  return args && args !== "{}" ? `${name} · ${args.length > 220 ? `${args.slice(0, 220)}…` : args}` : name;
}

/**
 * A connector call from the chat asks for a click. It is the user's own chat,
 * already on screen, so the card simply takes over and hands back to the chat.
 */
/** How long the app waits for a click before the relay gives up (pipe.rs, DECISION_TIMEOUT). */
const DECISION_MS = 108_000;
const waitMs = (p: HookPayload): number =>
  typeof p.easyisland_wait_secs === "number" && p.easyisland_wait_secs > 0 ? p.easyisland_wait_secs * 1000 : DECISION_MS;

/**
 * Requests of the chat that came while another was on screen (several engines
 * of Agent Chat at once): they wait in line, acknowledged so the relay keeps
 * waiting, and show one after the other. Before (1 Nov 2026) they were refused
 * at once and opencode stopped with «Permesso negato».
 */
const chatQueue: { island: Island; payload: HookPayload; at: number }[] = [];
let queueTimer: number | null = null;

function nextInLine() {
  if (State.pendingApproval) return;
  for (;;) {
    const next = chatQueue.shift();
    if (!next) {
      if (queueTimer != null) window.clearInterval(queueTimer);
      queueTimer = null;
      return;
    }
    // Too late for a click: the relay is about to give up on it anyway.
    if (Date.now() - next.at > waitMs(next.payload) - 5_000) {
      if (next.payload.request_id) void Bridge.approvalDecline(next.payload.request_id);
      continue;
    }
    showChatPermission(next.island, next.payload, next.at);
    return;
  }
}

function handleChatPermission(island: Island, payload: HookPayload) {
  const requestId = payload.request_id ?? "";
  if (State.pendingApproval && State.pendingApproval.requestId !== requestId) {
    if (!requestId) return;
    void Bridge.approvalAck(requestId);
    chatQueue.push({ island, payload, at: Date.now() });
    queueTimer ??= window.setInterval(nextInLine, 400);
    return;
  }
  showChatPermission(island, payload, Date.now());
}

function showChatPermission(island: Island, payload: HookPayload, at: number) {
  const requestId = payload.request_id ?? "";
  const raw = payload.tool_name ?? t("Connettore");
  const tool = raw.startsWith("mcp__easyisland__") ? "EasyIsland" : raw;
  const input = payload.tool_input ?? {};
  // opencode's own tools (a command, a file): shown as they are, and "Sempre"
  // when opencode.rs offers it (read-only commands only).
  const opencode = payload.easyisland_engine === "opencode";
  // "Modalità terminale": Claude Code's own tools ask here too, with "Sempre"
  // as in a terminal (its proposal, or this very thing for the session).
  const terminal = State.settings.chatTerminal === true && !opencode;
  const own = terminal && !raw.startsWith("mcp__");
  const str = (k: string) => (typeof input[k] === "string" ? (input[k] as string) : null);
  const plain = str("command") ?? str("path") ?? str("file_path") ?? str("url");
  // EasyIsland's own reversible tool: "Sempre" means «don't ask again» (permits.rs).
  const ownTool = /^(?:mcp__easyisland__|easyisland_)(.+)$/.exec(raw)?.[1] ?? "";
  const permit = isReversible(ownTool) ? ownTool : undefined;
  const conv = State.chats.some((c) => c.sid === payload.conv) ? payload.conv : undefined;
  State.pendingApproval = {
    requestId,
    sessionId: payload.session_id ?? "",
    tool,
    command: (opencode || own) && plain != null ? `${tool} · ${plain}` : connectorTarget(raw, input),
    source: "chat",
    always: permit
      ? t("«{what}» senza chiedere più (si toglie in Impostazioni → Chat)", { what: toolWords(permit) })
      : payload.easyisland_site
        ? t("clic, tasti e scrittura su {site} in questa conversazione (mai acquisti e ordini)", { site: payload.easyisland_site })
      : opencode
        ? alwaysLabel(payload.permission_suggestions) ?? undefined
        : terminal ? alwaysLabel(payload.permission_suggestions) ?? sessionAlways(raw, input) ?? undefined : undefined,
    permit,
    deadline: at + waitMs(payload),
    // Which open conversation asks: the one working when only one is, then by its engine session.
    // Its hook or its turn says which (`conv`).
    chatSid: conv ?? (State.chats.filter((c) => c.sending).length === 1 ? State.chats.find((c) => c.sending)?.sid : undefined),
  };
  // A change to the island's buttons and tabs: the island shows it while the card is up (island_layout.rs annotate).
  if ((ownTool === "island_layout_set" || ownTool === "island_layout_undo") && input._draft && typeof input._draft === "object") {
    State.pendingApproval.layoutDraft = input._draft as IslandLayout;
  }
  // Claude Code's questions and plans (its control channel, claude_cli.rs on_control): no «Sempre».
  const questions = raw === "AskUserQuestion" ? askQuestions(input) : null;
  const plan = raw === "ExitPlanMode" && typeof input.plan === "string" && input.plan.trim() ? input.plan : null;
  // They wait for the answer, no countdown (claude_cli.rs: up to the turn's limit).
  if (questions) Object.assign(State.pendingApproval, { questions, always: undefined, permit: undefined, deadline: undefined, command: t("Domanda") });
  else if (plan) Object.assign(State.pendingApproval, { plan, always: undefined, permit: undefined, deadline: undefined, command: t("Piano pronto: Consenti per iniziare a lavorarci") });
  const session = payload.session_id ?? "";
  if (session && !conv) {
    void Bridge.chatSessionOf(session).then((sid) => {
      const req = State.pendingApproval;
      if (req?.requestId !== requestId) return;
      req.chatSid = sid ?? undefined;
      State.notify();
    });
  }
  if (requestId) void Bridge.approvalAck(requestId);
  State.isPinned = true;
  Sound.play("approval");
  // The request shows inside the chat, under its last step (chat.ts). With the
  // island open it goes to the chat whatever «Permessi e chiamate» says: before,
  // with that off, peek() did nothing on an open island and the request waited
  // unseen, only in the top bubble (27 Oct 2026).
  if (State.mode === "expanded") {
    if (State.view !== "prompt") island.setView("prompt");
  } else if (!(quickApproval(State.pendingApproval) && island.showInStrip())) {
    if (island.alertsOpen()) island.alert("prompt");
    else island.peek();
  }
  State.notify();
  // Then the app gives up and the call is refused; the card must not outlive it.
  window.setTimeout(() => {
    const req = State.pendingApproval;
    if (req?.requestId !== requestId) return;
    island.settleApproval(req);
    State.notify();
  }, Math.max(1_000, at + waitMs(payload) + 2_000 - Date.now()));
}

const PROJECT_ALIASES: Record<string, string> = {
  "notch-buddy": "Notch Buddy",
  notchbuddy: "Notch Buddy",
  notch_buddy: "Notch Buddy",
};

/**
 * Only permission requests may take the screen: over a full-screen app, or with
 * «Solo richieste di permesso» (also «Non disturbare» in the tray menu).
 */
function quietNow(): boolean {
  return State.quiet ||
    State.settings.notify === "permissions";
}

function aliasProjectName(name: string): string {
  return PROJECT_ALIASES[name.toLowerCase()] ?? name;
}

function lastPathComponent(p: string): string {
  const cleaned = p.replace(/[\\/]+$/, "");
  const idx = Math.max(cleaned.lastIndexOf("\\"), cleaned.lastIndexOf("/"));
  return idx >= 0 ? cleaned.slice(idx + 1) : cleaned;
}

/** Step labels shown in the ticker (frenchStep() in the macOS app, now in Italian). */
const TOOL_LABELS: Record<string, string> = {
  Bash: t("Esegue"),
  Read: t("Legge"),
  Write: t("Scrive"),
  Edit: t("Modifica"),
  Glob: t("Cerca"),
  Grep: t("Ricerca"),
  WebSearch: t("Ricerca web"),
  WebFetch: t("Scarica"),
  TodoWrite: t("Attività"),
  Task: "Agent",
  LS: t("Elenca"),
  MultiEdit: t("Modifica"),
  NotebookEdit: "Notebook",
  PowerShell: t("Esegue"),
  AskUserQuestion: t("Domanda"),
};

/**
 * "Sempre", in words: what Claude Code proposed in permission_suggestions,
 * picked exactly as the relay picks it (always_rules in hook/src/main.rs).
 * Null when nothing usable was proposed — then there is no "Sempre" button.
 */
function alwaysLabel(suggestions: unknown): string | null {
  if (!Array.isArray(suggestions)) return null;
  const where = (d: unknown) =>
    d === "session" ? t("in questa sessione") : d === "projectSettings" ? t("in questo progetto") : t("in questo progetto, solo per te");
  const parts: string[] = [];
  for (const s of suggestions as Record<string, unknown>[]) {
    if (!s || typeof s !== "object") continue;
    const type = typeof s.type === "string" ? s.type : "addRules";
    if (type === "addRules" && s.behavior === "allow" && Array.isArray(s.rules) && s.rules.length) {
      const rules = (s.rules as Record<string, unknown>[]).map((r) =>
        typeof r.ruleContent === "string" && r.ruleContent ? `${r.toolName}(${r.ruleContent})` : String(r.toolName ?? ""));
      parts.push(`${rules.join(", ")} ${where(s.destination)}`);
    } else if (type === "addDirectories" && Array.isArray(s.directories) && s.directories.length) {
      parts.push(t("accesso a {dirs} {where}", { dirs: (s.directories as string[]).join(", "), where: where(s.destination) }));
    } else if (type === "setMode" && s.mode === "acceptEdits") {
      parts.push(t("tutte le modifiche ai file in questa sessione"));
    }
  }
  return parts.length ? parts.join("; ") : null;
}

/**
 * "Sempre" when Claude Code proposed nothing, in words: the same choice as the
 * relay's session_rule (hook/src/main.rs) — this command, this domain, all file
 * edits or this tool, for this session only. Null where there is no "Sempre".
 */
function sessionAlways(tool: string, input: Record<string, unknown>): string | null {
  const text = (k: string) => (typeof input[k] === "string" ? (input[k] as string).trim() : "");
  const session = t("in questa sessione");
  switch (tool) {
    case "AskUserQuestion":
    case "ExitPlanMode":
    // It asks every time (CLAUDE.md).
    case "mcp__easyisland__preview_login":
      return null;
    case "Bash":
    case "PowerShell": {
      const cmd = text("command");
      return cmd && !cmd.includes("\n") ? `${tool}(${cmd}) ${session}` : null;
    }
    case "Edit":
    case "Write":
    case "MultiEdit":
    case "NotebookEdit":
      return t("tutte le modifiche ai file in questa sessione");
    case "WebFetch": {
      const host = text("url").replace(/^[a-z]+:\/\//i, "").split(/[/?#]/)[0].split("@").pop()!.split(":")[0].toLowerCase();
      return host ? `WebFetch(domain:${host}) ${session}` : null;
    }
    default:
      return tool ? `${tool} ${session}` : null;
  }
}

/** " +12 −3": the edit's balance, as the ticker colours it (views/ticker.ts). */
export function diffCounts(added: number, removed: number): string {
  return `  +${added} −${removed}`;
}

/** The first non-empty line, cut to `n` characters. */
function firstLine(text: string, n: number): string {
  const line = text.split(/\r?\n/).map((l) => l.trim()).find((l) => l) ?? "";
  return line.length > n ? `${line.slice(0, n - 1)}…` : line;
}

function stepLabel(tool: string, input: Record<string, unknown>): string {
  const label = TOOL_LABELS[tool] ?? tool;
  const str = (k: string) => (typeof input[k] === "string" ? (input[k] as string) : null);
  // A step of an EasyIsland task (tasks.rs): its own words.
  const step = str("step");
  if (tool === "Compito" && step) return step.slice(0, 70);
  const cmd = str("command");
  if (cmd) return `${label} · ${cmd.slice(0, 40)}`;
  const path = str("path");
  if (path) return `${label} · ${lastPathComponent(path)}`;
  const file = str("file_path");
  if (file) return `${label} · ${lastPathComponent(file)}`;
  const query = str("query");
  if (query) return `${label} · ${query.slice(0, 40)}`;
  return label;
}

/**
 * A failed tool, said so it can be understood: "⚠ Domanda · Invalid arguments
 * for tool…", "⚠ Legge · a.ts · errore". The agent usually retries by itself;
 * the reason tells whether that was the model's mistake or something to look at.
 */
function failStep(p: HookPayload): string {
  if (p.is_interrupt) return t("⏹ interrotto");
  const what = p.tool_name ? stepLabel(p.tool_name, p.tool_input ?? {}) : t("Strumento");
  const why = typeof p.error === "string" ? firstLine(p.error, 60) : "";
  return `⚠ ${what} · ${why || t("errore")}`;
}

/**
 * What the Allow button actually authorises. Approving "Write" tells you nothing
 * — approving `Write · C:\…\.env` tells you everything, and the difference is
 * the whole point of approving from the island rather than blind.
 *
 * Ordered by how specific the field is, so an unfamiliar tool still shows
 * whatever identifying string it carries instead of falling back to its name.
 */
const APPROVAL_FIELDS = [
  "command", // Bash, PowerShell
  "file_path", // Write, Edit, MultiEdit, NotebookEdit
  "path", // Read, LS
  "url", // WebFetch
  "query", // WebSearch
  "pattern", // Glob, Grep
  "prompt", // Task
] as const;

/** AskUserQuestion's questions, or null when the input is not what we expect. */
function askQuestions(input: Record<string, unknown>): AskQuestion[] | null {
  const raw = input.questions;
  if (!Array.isArray(raw) || raw.length === 0) return null;
  const out: AskQuestion[] = [];
  for (const q of raw) {
    if (!q || typeof q !== "object") return null;
    const r = q as Record<string, unknown>;
    if (typeof r.question !== "string" || !Array.isArray(r.options)) return null;
    out.push({
      question: r.question,
      header: typeof r.header === "string" ? r.header : "",
      multiSelect: r.multiSelect === true,
      items: Array.isArray(r.items) ? r.items.filter((x): x is string => typeof x === "string" && !!x.trim()).slice(0, 40) : undefined,
      options: r.options
        .filter((o): o is Record<string, unknown> => !!o && typeof o === "object" && typeof (o as Record<string, unknown>).label === "string")
        .map((o) => ({ label: o.label as string, description: typeof o.description === "string" ? o.description : "" })),
    });
  }
  return out;
}

function approvalTarget(tool: string, input: Record<string, unknown>): string {
  for (const field of APPROVAL_FIELDS) {
    const value = input[field];
    if (typeof value === "string" && value.trim()) {
      return `${tool} · ${value.trim()}`;
    }
  }
  return tool;
}

function upsert(tid: string, projectName: string, cwd: string, host?: SessionHost) {
  const t = State.tasks.find((x) => x.id === tid);
  if (!t) return;
  t.name = projectName;
  if (cwd) t.sessionCwd = cwd;
  if (host) t.sessionHost = host;
}

function clearSession(tid: string) {
  const t = State.tasks.find((x) => x.id === tid);
  if (!t) return;
  t.plan = undefined;
  t.permissionMode = null;
  t.sessionPid = null;
  t.sessionId = null;
  t.sessionEntry = null;
  t.steps = [];
  t.stepIndex = 0;
  t.stepSeq = 0;
  t.lastMessage = null;
  t.name = t.agentName ?? "Claude Code";
  t.pillBadge = null;
}

/**
 * A session that went quiet while it looked busy (interrupted with Esc, a turn
 * that ended without Stop, an agent that never says it is done): after this
 * long without an event its character goes back to its own colour. A long
 * tool or answer still at work puts it back on the next event.
 */
const STALE_MS = 5 * 60_000;
const BUSY = new Set(["thinking", "working", "question", "approval"]);
const staleTimers = new Map<string, number>();

function armStale(tid: string) {
  const old = staleTimers.get(tid);
  if (old != null) window.clearTimeout(old);
  staleTimers.delete(tid);
  const t = State.tasks.find((x) => x.id === tid);
  if (!t || !BUSY.has(t.state)) return;
  staleTimers.set(tid, window.setTimeout(() => {
    staleTimers.delete(tid);
    // A card still waiting for an answer keeps its colour (it has its own timeout).
    if (State.pendingApproval != null && (State.pendingApproval.taskId ?? CLAUDE_ID) === tid) return armStale(tid);
    goIdle(tid);
  }, STALE_MS));
}

/** Back to the character's own colour, unless a permission still waits for this session. */
function goIdle(tid: string) {
  const t = State.tasks.find((x) => x.id === tid);
  const waiting = State.pendingApproval != null && (State.pendingApproval.taskId ?? CLAUDE_ID) === tid;
  if (!t || !BUSY.has(t.state) || waiting) return;
  State.updateTask(tid, "idle");
}

export function registerHookHandlers(island: Island) {
  void onEvent<HookPayload>("hook", (payload) => handleHook(island, payload));
  // The turn that asked is over (opencode.rs): its card, or its place in line, goes.
  void onEvent<string>("hook-released", (id) => {
    const i = chatQueue.findIndex((q) => q.payload.request_id === id);
    if (i >= 0) chatQueue.splice(i, 1);
    const req = State.pendingApproval;
    if (req?.requestId === id) {
      island.settleApproval(req);
      State.notify();
    }
  });
}

/** A session that is over: steps, plan and diffs go; another agent's pill goes too. */
function endSession(tid: string) {
  State.updateTask(tid, "idle");
  clearSession(tid);
  // The diffs live as long as the session (or an hour, see State.addDiff).
  State.diffs = State.diffs.filter((d) => d.task !== tid);
  // Another agent's pill lasts as long as its session; the Agenti tab's own stays.
  if (tid !== State.homeAgentId) State.removeTask(tid);
}

/**
 * The permission card is up, and an event shows the request was answered
 * somewhere else (in the terminal): the same tool ran or failed, a new prompt
 * came, the turn or the session ended. The card goes, and the relay is let go.
 * Another tool's PostToolUse does not count: tools can run in parallel.
 */
function answeredElsewhere(island: Island, tid: string, name: string, payload: HookPayload) {
  const req = State.pendingApproval;
  if (!req || req.source === "chat" || (req.taskId ?? CLAUDE_ID) !== tid) return;
  if (req.sessionId && payload.session_id && req.sessionId !== payload.session_id) return;
  const over = name === "UserPromptSubmit" || name === "Stop" || name === "StopFailure" || name === "SessionEnd";
  const sameTool = (name === "PostToolUse" || name === "PostToolUseFailure")
    && payload.tool_name === req.tool && approvalTarget(req.tool, payload.tool_input ?? {}) === (req.target ?? req.command);
  if (!over && !sameTool) return;
  if (req.requestId) void Bridge.approvalDecline(req.requestId);
  island.settleApproval(req);
  // Unpinned with the mouse away: let the island close on its own again.
  island.setPinned(false);
}

/** The apps each session host runs in (SessionHost → executables). */
const HOST_APPS: Record<SessionHost, string[]> = {
  desktop: ["claude.exe"],
  vscode: ["code.exe", "code - insiders.exe"],
  cursor: ["cursor.exe"],
  wt: ["windowsterminal.exe"],
  terminal: ["windowsterminal.exe", "conhost.exe", "openconsole.exe", "powershell.exe", "pwsh.exe", "cmd.exe",
    "wezterm-gui.exe", "alacritty.exe", "mintty.exe"],
  // opencode Desktop, or its TUI in a terminal.
  opencode: ["opencode.exe", "windowsterminal.exe", "conhost.exe", "openconsole.exe", "pwsh.exe", "powershell.exe", "cmd.exe"],
  // Antigravity Desktop, or agy in a terminal.
  antigravity: ["antigravity.exe", "agy.exe", "windowsterminal.exe", "conhost.exe", "openconsole.exe", "pwsh.exe", "powershell.exe", "cmd.exe"],
  // A task of EasyIsland runs in no app: the user never "watches" it elsewhere.
  compiti: [],
};

/** True when the session's own app is in front: the user is already looking at it. */
async function watchingSession(tid: string): Promise<boolean> {
  const host = State.tasks.find((x) => x.id === tid)?.sessionHost;
  if (!host) return false;
  const fg = await Bridge.foregroundApp();
  return !!fg && HOST_APPS[host].includes(fg.exe.toLowerCase());
}

// ── Sessions whose process is gone ─────────────────────────────────────────────

let watchdog: number | null = null;

/**
 * A terminal closed without SessionEnd leaves its pill "at work" for ever. While
 * any session has a known process, check every 30 s that it is still there.
 * Nothing runs when no session is open.
 */
function watchSessions(island: Island) {
  if (watchdog != null) return;
  watchdog = window.setInterval(async () => {
    const watched = State.tasks.filter((t) => t.sessionPid);
    if (!watched.length) {
      window.clearInterval(watchdog!);
      watchdog = null;
      return;
    }
    for (const t of watched) {
      const p = t.sessionPid!;
      if (await Bridge.processAlive(p.pid, p.exe)) continue;
      if (t.sessionPid !== p) continue; // a new session took the pill meanwhile
      const req = State.pendingApproval;
      if (req && (req.taskId ?? CLAUDE_ID) === t.id && req.source !== "chat") {
        if (req.requestId) void Bridge.approvalDecline(req.requestId);
        island.settleApproval(req);
        island.setPinned(false);
      }
      endSession(t.id);
      State.notify();
    }
  }, 30_000);
}

/** Claude Code's permission mode for the session card: a word, and what it means; null for the default. */
export function permissionModeLabel(mode: string | null | undefined): { text: string; tip: string; warn: boolean } | null {
  switch (mode) {
    case "plan": return { text: t("piano"), tip: t("Modalità piano: Claude prepara un piano, non modifica nulla"), warn: false };
    case "acceptEdits": return { text: "auto", tip: t("Le modifiche ai file vengono accettate senza chiedere"), warn: false };
    case "bypassPermissions": return { text: t("libero"), tip: t("Nessuna conferma: Claude esegue tutto senza chiedere"), warn: true };
    case "dontAsk": return { text: t("non chiede"), tip: t("Non chiede: ciò che non è già consentito viene rifiutato"), warn: true };
    default: return null;
  }
}

/** Fields of a hook payload by type: anything else in them is dropped by `sanitize`. */
const STRING_FIELDS = [
  "hook_event_name", "request_id", "session_id", "cwd", "message", "notification_type", "prompt", "tool_name",
  "easyisland_engine", "easyisland_last_message", "easyisland_host", "permission_mode", "error", "trigger",
  "entrypoint", "term_program", "wt_session", "vscode_pid",
] as const;
const BOOL_FIELDS = ["easyisland_chat", "easyisland_waiting", "easyisland_after_only", "is_interrupt", "cursor"] as const;
const OBJECT_FIELDS = ["tool_input", "easyisland_agent", "easyisland_diff", "easyisland_pid", "easyisland_tests"] as const;

/**
 * A payload as the handlers expect it. Events come from every agent and from
 * any program through the relay (`easyisland_agent`), so a field may hold
 * anything: one of the wrong type is dropped, as if it were not there, instead
 * of throwing half-way through an event (a permission whose card never showed
 * kept the agent waiting). Unknown fields stay (EasyIslandNotify reads its own).
 */
export function sanitize(raw: unknown): HookPayload {
  const p: Record<string, unknown> = raw && typeof raw === "object" && !Array.isArray(raw) ? { ...(raw as object) } : {};
  const isObject = (v: unknown) => v !== null && typeof v === "object" && !Array.isArray(v);
  for (const k of STRING_FIELDS) if (k in p && typeof p[k] !== "string") delete p[k];
  for (const k of BOOL_FIELDS) if (k in p && typeof p[k] !== "boolean") delete p[k];
  for (const k of OBJECT_FIELDS) if (k in p && !isObject(p[k])) delete p[k];
  if ("easyisland_diffs" in p && !Array.isArray(p.easyisland_diffs)) delete p.easyisland_diffs;
  if (Array.isArray(p.easyisland_diffs)) p.easyisland_diffs = p.easyisland_diffs.filter(isObject);
  if (isObject(p.easyisland_agent)) {
    const a = p.easyisland_agent as Record<string, unknown>;
    const str = (v: unknown) => (typeof v === "string" ? v : undefined);
    p.easyisland_agent = { id: str(a.id), name: str(a.name), color: str(a.color) };
  }
  return p as HookPayload;
}

export function handleHook(island: Island, raw: HookPayload) {
  const payload = sanitize(raw);
  try {
    handle(island, payload);
  } catch (e) {
    // A bug here must not leave an agent waiting on a card that never showed:
    // its question goes back to the terminal at once.
    const id = payload.request_id;
    if (payload.hook_event_name === "PermissionRequest" && id && State.pendingApproval?.requestId !== id) {
      void Bridge.approvalDecline(id);
    }
    void Bridge.log(`hook ${payload.hook_event_name ?? "?"}: ${(e as Error)?.stack ?? e}`).catch(() => {});
    console.error(e);
  }
}

function handle(island: Island, payload: HookPayload) {
  if (State.paused) {
    // Silence here used to cost Claude Code nearly two minutes: the relay waited
    // for a decision from an island that had already decided not to look. Say so,
    // and the terminal takes the question immediately.
    if (payload.request_id) void Bridge.approvalDecline(payload.request_id);
    return;
  }

  const name = payload.hook_event_name ?? "";
  // Not Claude Code: a message from `easyisland-hook notify`.
  if (name === "EasyIslandNotify") {
    const p = payload as unknown as Record<string, unknown>;
    const str = (k: string) => (typeof p[k] === "string" ? (p[k] as string) : "");
    const level = str("level");
    island.showNotice({
      title: str("title"),
      text: str("text"),
      level: level === "ok" || level === "warn" || level === "error" ? level : "info",
      url: str("url"),
      test: p.test === true,
    });
    return;
  }
  if (payload.easyisland_chat) {
    if (name === "PermissionRequest") handleChatPermission(island, payload);
    return;
  }
  const tid = taskFor(payload);
  {
    const t = State.tasks.find((x) => x.id === tid);
    if (t) t.lastActive = Date.now();
  }
  const cwd = payload.cwd ?? "";
  const raw = lastPathComponent(cwd);
  // No folder (an Antigravity conversation outside a project): the agent's name.
  const projectName = aliasProjectName(raw || payload.easyisland_agent?.name || "Session");
  const host = sessionHost(payload);
  const focused = State.focusId === tid;

  answeredElsewhere(island, tid, name, payload);
  {
    const t = State.tasks.find((x) => x.id === tid);
    if (t && payload.permission_mode !== undefined) t.permissionMode = payload.permission_mode || null;
    if (t && name !== "SessionEnd" && payload.session_id) t.sessionId = payload.session_id;
    if (t && payload.entrypoint) t.sessionEntry = payload.entrypoint;
    const pid = payload.easyisland_pid;
    if (t && name !== "SessionEnd" && typeof pid?.pid === "number" && pid.pid > 0 && pid.exe) {
      if (t.sessionPid?.pid !== pid.pid) t.sessionPid = { pid: pid.pid, exe: pid.exe };
      watchSessions(island);
    }
  }

  /** Alerts force the island open; work events only reveal the compact island. */
  const surface = (view: Parameters<Island["alert"]>[0], isAlert: boolean) => {
    // Over a full-screen app only a permission request may take the screen;
    // anything else waits as a badge for the next time the island is opened.
    if (quietNow() && view !== "approval") {
      if (view === "finished" || view === "error" || view === "question") {
        State.setPillBadge(tid, view === "question" ? "approval" : view);
      }
      return;
    }
    if (State.mode === "expanded") {
      if (isAlert) island.setView(view);
    } else if (isAlert) {
      island.alert(view);
    } else if (State.mode === "hidden") {
      island.reveal();
    }
  };

  // Monday from 8:00: an agent starting work may open last week's recap.
  if (name === "SessionStart" || name === "UserPromptSubmit") {
    void Recap.check(island);
    // The morning and end-of-day recap, once a day each (src/island/daily.ts).
    void Daily.check(island);
  }

  switch (name) {
    case "SessionStart":
      upsert(tid, projectName, cwd, host);
      surface("overview", false);
      Sound.play("work");
      break;

    case "UserPromptSubmit": {
      upsert(tid, projectName, cwd, host);
      State.updateTask(tid, "thinking");
      const t = State.tasks.find((x) => x.id === tid);
      if (t) t.lastMessage = null;
      // The field is `prompt`; reading `message` meant this step was always blank.
      const asked = payload.prompt ?? payload.message;
      if (asked) State.appendStep(tid, asked.slice(0, 60));
      surface("overview", false);
      break;
    }

    case "PreToolUse": {
      upsert(tid, projectName, cwd, host);
      State.updateTask(tid, "working");
      const tool = payload.tool_name ?? t("Strumento");
      const task = State.tasks.find((x) => x.id === tid);
      // A plan tool: the plan, and "Piano · <what is being done>" as the step.
      const plan = applyPlanTool(task?.plan, tool, payload.tool_input ?? {});
      if (task && plan) {
        task.plan = plan;
        State.appendStep(tid, planStep(plan));
      } else {
        State.appendStep(tid, stepLabel(tool, payload.tool_input ?? {}));
      }
      surface("overview", false);
      break;
    }

    case "PostToolUse": {
      if (payload.easyisland_after_only) {
        upsert(tid, projectName, cwd, host);
        State.appendStep(tid, stepLabel(payload.tool_name ?? t("Strumento"), payload.tool_input ?? {}));
        surface("overview", false);
      }
      State.updateTask(tid, "working");
      const d = payload.easyisland_diff;
      for (const x of [d, ...(payload.easyisland_diffs ?? [])]) {
        if (!x?.file) continue;
        State.addDiff({
          task: tid, file: x.file, added: x.added ?? 0, removed: x.removed ?? 0,
          tooBig: x.too_big === true, hunks: Array.isArray(x.hunks) ? x.hunks : [],
        });
      }
      if (d?.file) {
        // "Modifica · island.ts" becomes "Modifica · island.ts +12 −3".
        const step = stepLabel(payload.tool_name ?? "", payload.tool_input ?? {});
        State.replaceStep(tid, step, `${step}${diffCounts(d.added ?? 0, d.removed ?? 0)}`);
      } else if (payload.easyisland_diffs?.length) {
        // Codex's patch: one step with every file it touched.
        const all = payload.easyisland_diffs.filter((x) => x?.file);
        const add = all.reduce((n, x) => n + (x?.added ?? 0), 0);
        const del = all.reduce((n, x) => n + (x?.removed ?? 0), 0);
        const names = all.map((x) => lastPathComponent(x!.file!)).join(", ");
        State.appendStep(tid, `${t("Modifica")} · ${names}${diffCounts(add, del)}`);
      }
      if (payload.easyisland_tests) {
        // "Esegue · npm test" becomes what the run really said.
        const step = stepLabel(payload.tool_name ?? "", payload.tool_input ?? {});
        State.replaceStep(tid, step, testStep(payload.easyisland_tests));
      }
      break;
    }

    case "PostToolUseFailure":
      if (payload.easyisland_after_only) {
        upsert(tid, projectName, cwd, host);
        State.appendStep(tid, stepLabel(payload.tool_name ?? t("Strumento"), payload.tool_input ?? {}));
      }
      State.updateTask(tid, "working");
      if (payload.easyisland_tests) {
        const step = stepLabel(payload.tool_name ?? "", payload.tool_input ?? {});
        const text = testStep(payload.easyisland_tests);
        const t = State.tasks.find((x) => x.id === tid);
        if (t?.steps.includes(step)) State.replaceStep(tid, step, text);
        else State.appendStep(tid, text);
      } else {
        State.appendStep(tid, failStep(payload));
      }
      break;

    case "Notification": {
      const message = payload.message ?? "";
      if (payload.easyisland_waiting) {
        // The agent waits for an answer elsewhere: say so, loudly enough to be seen.
        upsert(tid, projectName, cwd, host);
        State.updateTask(tid, "question");
        State.appendStep(tid, message.slice(0, 80));
        Sound.play("question");
        // Like a permission card: it blocks the agent, so it shows (a badge only
        // over a full-screen app or in front of a client).
        if (quietNow()) State.setPillBadge(tid, "approval");
        else if (!island.alertsOpen()) {
          State.setPillBadge(tid, "approval");
          island.peek();
        } else {
          State.setFocus(tid);
          island.alert("question");
        }
        break;
      }
      const lower = message.toLowerCase();
      // Claude Code waiting for the next prompt (Esc, or a turn over without Stop).
      if (payload.notification_type === "idle_prompt" || lower.includes("waiting for your input")) {
        goIdle(tid);
      } else if (lower.includes("rate limit") || lower.includes("limite d")) {
        State.updateTask(tid, "ratelimit");
        if (State.reaction("agentLimit") === "show") Sound.play("rate");
      } else if (message.endsWith("?")) {
        State.updateTask(tid, "question");
        State.appendStep(tid, message);
      }
      break;
    }

    case "Stop":
      State.updateTask(tid, "finished");
      {
        // Claude's last words replace the last step as what the session ended on.
        const said = payload.easyisland_last_message?.trim() || payload.message?.trim() || "";
        const t = State.tasks.find((x) => x.id === tid);
        if (t) t.lastMessage = said || null;
        // As text: the row has no room for "**" and backticks.
        if (said) State.appendStep(tid, firstLine(plainText(said), 80));
      }
      // Already looking at the session's terminal or editor: no sound, no card.
      // In any other app the island opens on the session to say it is done,
      // whatever tab it was showing.
      void watchingSession(tid).then((watching) => {
        if (watching) return;
        // "Cambia faccia, in silenzio" / "Resta tranquillo": no sound, no card; the pill says it.
        if (State.reaction("agentFinished") !== "show") {
          if (State.focusId !== tid) State.setPillBadge(tid, "finished");
          State.notify();
          return;
        }
        Sound.play("finish");
        // In the notices' window: a toast, the island stays on what it shows (notices.ts).
        if (Notices.windowed() && !quietNow()) {
          const name = State.tasks.find((x) => x.id === tid)?.name ?? projectName;
          Notices.push({ key: `finished:${tid}`, icon: "✅", title: t("{name} ha finito.", { name }), level: "ok",
            open: () => { State.setFocus(tid); island.alert("finished"); } });
          if (State.focusId !== tid) State.setPillBadge(tid, "finished");
          State.notify();
          return;
        }
        if (!quietNow()) State.setFocus(tid);
        surface("finished", true);
        State.notify();
      });
      window.setTimeout(() => {
        // A new prompt meanwhile keeps its own state.
        if (State.tasks.find((x) => x.id === tid)?.state === "finished") State.updateTask(tid, "idle");
        State.setPillBadge(tid, null);
      }, 5200);
      break;

    case "StopFailure":
      State.updateTask(tid, "error");
      if (State.reaction("agentError") !== "show") State.setPillBadge(tid, "error");
      else {
        Sound.play("error");
        if (Notices.windowed() && !quietNow()) {
          const name = State.tasks.find((x) => x.id === tid)?.name ?? projectName;
          Notices.push({ key: `error:${tid}`, icon: "⛔", title: t("{name} si è fermato con un errore.", { name }), level: "error",
            open: () => { State.setFocus(tid); island.alert("error"); } });
          State.setPillBadge(tid, "error");
        } else if (focused) surface("error", true);
        else State.setPillBadge(tid, "error");
      }
      break;

    case "SessionEnd":
      endSession(tid);
      break;

    case "PreCompact":
      // Claude summarises the conversation: it takes a while and looks stuck.
      State.updateTask(tid, "thinking");
      State.appendStep(tid, payload.trigger === "auto" ? t("Riassume la conversazione (contesto pieno)") : t("Riassume la conversazione"));
      surface("overview", false);
      break;

    case "SubagentStart":
      State.appendStep(tid, t("+ sub-agente"));
      break;

    case "SubagentStop":
      State.appendStep(tid, t("• sub-agente finito"));
      break;

    case "PermissionRequest": {
      const requestId = payload.request_id ?? "";
      // One card, one request. A second one must never quietly replace the first
      // — that would leave a human staring at request B while request A waits for
      // a decision nobody can give. Hand it straight back to the terminal.
      if (State.pendingApproval && State.pendingApproval.requestId !== requestId) {
        if (requestId) void Bridge.approvalDecline(requestId);
        break;
      }
      upsert(tid, projectName, cwd, host);
      if (pendingTimeout != null) window.clearTimeout(pendingTimeout);
      const tool = payload.tool_name ?? t("Strumento");
      const input = payload.tool_input ?? {};
      const questions = tool === "AskUserQuestion" ? askQuestions(input) : null;
      // Claude Code's own proposal, else (Claude Code only) this very thing for the session.
      const always = questions ? null
        : alwaysLabel(payload.permission_suggestions) ?? (payload.easyisland_agent ? null : sessionAlways(tool, input));
      const risks = questions ? [] : risksOf(tool, input);
      // ExitPlanMode: the plan itself is what is being approved.
      const plan = tool === "ExitPlanMode" && typeof input.plan === "string" && input.plan.trim() ? input.plan : null;
      const change = questions ? null : editJson(tool, input as Record<string, unknown>);
      State.pendingApproval = {
        requestId,
        taskId: tid,
        sessionId: payload.session_id ?? "",
        tool,
        command: approvalTarget(tool, input),
        target: approvalTarget(tool, input),
        deadline: Date.now() + DECISION_MS,
        ...(questions ? { questions } : {}),
        ...(always ? { always } : {}),
        ...(risks.length ? { risks } : {}),
        ...(plan ? { plan, command: t("Piano pronto: Consenti per iniziare a lavorarci") } : {}),
        ...(change ? { change } : {}),
      };
      const card = questions ? "ask" : "approval";
      // The relay's short ack window closes in 800 ms; everything below this
      // line is synchronous, so the card really is up by the time it lands.
      if (requestId) void Bridge.approvalAck(requestId);
      State.updateTask(tid, "approval");
      State.isPinned = true;
      Sound.play("approval");
      // Claude Code is stopped until someone answers, so the card always shows,
      // even over another pill or view; answering goes back there.
      island.rememberBeforeCard();
      State.setFocus(tid);
      // A plain allow / deny with the island closed: answered from the strip
      // beside the character (src/views/strip.ts), the island stays closed.
      if (!(card === "approval" && quickApproval(State.pendingApproval) && island.showInStrip())) {
        // «Permessi e chiamate» off: it waits as a badge (the "pending" shortcut opens it).
        if (island.alertsOpen()) island.alert(card);
        else {
          State.setPillBadge(tid, "approval");
          island.peek();
        }
      }
      // EasyIsland answers within 108 s or not at all; after that the terminal has
      // taken over and the card would be lying.
      pendingTimeout = window.setTimeout(() => {
        pendingTimeout = null;
        const req = State.pendingApproval;
        if (!req || req.requestId !== requestId) return;
        island.settleApproval(req);
        State.notify();
      }, 110_000);
      break;
    }

    default:
      break;
  }
  armStale(tid);
  State.notify();
}
