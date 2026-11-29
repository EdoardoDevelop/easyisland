// Impostazioni → Integrazioni → «Importa un artefatto» (src-tauri/src/artifacts.rs):
// Claude's artifacts found on the PC, a file picked by hand or code pasted;
// for the one chosen what it loads and what is adapted, the page as it will be,
// name and icon, then «Crea l'integrazione».

import { Bridge, type ArtifactAnalysis, type ArtifactFound } from "../core/bridge";
import type { Custom } from "../core/state";
import { t, locale } from "../core/i18n";
import { h, clear } from "../views/dom";

const errText = (err: unknown) => String(err).replace(/^Error:\s*/, "");

interface Picked { source: string; kind: "html" | "jsx"; title: string; from: string; analysis: ArtifactAnalysis }

/** The box under «Create da te»; `created` gets the new integration. */
export function artifactImport(created: (c: Custom) => void): HTMLElement {
  const box = h("div", { class: "qa-edit", style: "display:none;flex-direction:column;gap:10px" });
  const open = h("button", { text: t("Importa un artefatto…") }) as HTMLButtonElement;
  const wrap = h("div", { style: "display:flex;flex-direction:column;gap:8px" },
    h("div", { class: "row" }, open, h("span", { class: "hint", text: t("Le pagine e le app fatte da Claude (scaricate da claude.ai o scritte da Claude Code) come integrazioni con i loro dati.") })),
    box);
  let shown = false;
  open.addEventListener("click", () => {
    shown = !shown;
    box.style.display = shown ? "flex" : "none";
    open.textContent = shown ? t("Chiudi l'importazione") : t("Importa un artefatto…");
    if (shown) start();
  });

  const list = h("div", { class: "tasks", style: "max-height:260px;overflow:auto" });
  const chosen = h("div", { style: "display:flex;flex-direction:column;gap:10px" });
  const feedback = h("div", {});

  function start() {
    clear(box);
    clear(chosen);
    clear(feedback);
    const pick = h("button", { text: t("Scegli un file…") }) as HTMLButtonElement;
    pick.addEventListener("click", async () => {
      try {
        const path = await Bridge.artifactPick();
        if (path) await fromFile(path);
      } catch (e) {
        say(errText(e));
      }
    });
    const pasteBtn = h("button", { text: t("Incolla il codice") }) as HTMLButtonElement;
    pasteBtn.addEventListener("click", () => showPaste());
    // The account's artifacts are only on claude.ai: download one there (⋯ → Scarica),
    // back here the list is read again and it shows (Downloads is searched).
    const site = h("button", { text: t("I miei artefatti su claude.ai") }) as HTMLButtonElement;
    site.addEventListener("click", () => void Bridge.openUrl("https://claude.ai/artifacts"));
    const again = h("button", { text: t("Cerca di nuovo") }) as HTMLButtonElement;
    again.addEventListener("click", () => void scan());
    // Said plainly (Edoardo, 29 Nov 2026: «altrimenti è fuorviante e sembra che non funzioni»):
    // the account's artifacts are not seen until downloaded.
    const steps = h("ol", { style: "margin:4px 0 0 18px;padding:0;display:flex;flex-direction:column;gap:3px" },
      h("li", { text: t("Apri i tuoi artefatti su claude.ai (pulsante qui sotto).") }),
      h("li", { text: t("Apri quello che vuoi e scegli ⋯ → Scarica: il file va in Download.") }),
      h("li", { text: t("Torna qui: compare da solo nell'elenco. In alternativa copia il codice e usa «Incolla il codice».") }));
    box.append(
      h("div", { class: "notice", style: "border:1px solid var(--line, rgba(127,127,127,.3));display:flex;flex-direction:column;gap:6px" },
        h("b", { text: t("Gli artefatti del tuo account claude.ai vanno prima scaricati") }),
        h("span", { text: t("EasyIsland non può leggere il tuo account claude.ai: vede solo i file sul PC.") }),
        steps,
        h("span", { class: "hint", text: t("Si convertono le pagine HTML e le app React; documenti, presentazioni e fogli di calcolo di claude.ai no.") }),
        h("div", { class: "row" }, site)),
      h("div", { class: "row" }, h("b", { text: t("Trovati su questo PC"), style: "flex:0 0 auto" }), h("span", { class: "hint", text: t("Download, Desktop, Documenti, cartella di lavoro, pagine di Claude Code") }), h("span", { class: "spacer" }), again),
      h("div", { class: "row" }, pick, pasteBtn),
      list, feedback, chosen);
    void scan();
  }

  // Back on the window (an artifact just downloaded or written by Claude Code): the list read again.
  let scannedAt = 0;
  addEventListener("focus", () => {
    if (shown && wrap.isConnected && Date.now() - scannedAt > 2000) void scan();
  });

  async function scan() {
    scannedAt = Date.now();
    clear(list);
    list.append(h("div", { class: "hint", text: t("Cerco sul PC…") }));
    const found = (await Bridge.artifactScan()) ?? [];
    clear(list);
    if (!found.length) {
      list.append(h("div", { class: "empty-hint", text: t("Nessun artefatto sul PC: scaricane uno da claude.ai (vedi sopra), sceglilo o incolla il codice.") }));
      return;
    }
    for (const f of found) list.append(row(f));
  }

  function row(f: ArtifactFound): HTMLElement {
    const when = new Date(f.modified).toLocaleDateString(locale(), { day: "numeric", month: "short", year: "numeric" });
    const use = h("button", { text: t("Scegli") }) as HTMLButtonElement;
    use.addEventListener("click", () => void fromFile(f.path));
    return h("div", { class: "row", title: f.path },
      h("b", { text: f.title, style: "flex:0 1 auto;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap" }),
      h("span", { class: "hint", text: `${f.kind === "html" ? "HTML" : "React"} · ${f.place} · ${f.name} · ${when}`, style: "flex:1 1 auto;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap" }),
      use);
  }

  function say(text: string) {
    clear(feedback);
    if (text) feedback.append(h("div", { class: "notice err", text }));
  }

  async function fromFile(path: string) {
    say("");
    try {
      const r = await Bridge.artifactRead(path);
      show({ source: r.source, kind: r.kind, title: r.title, from: path, analysis: r.analysis });
    } catch (e) {
      say(errText(e));
    }
  }

  function showPaste() {
    clear(chosen);
    const area = h("textarea", { rows: "10", spellcheck: "false", placeholder: t("Il codice dell'artefatto: una pagina HTML o un componente React (JSX)."), style: "width:100%;font:12px/1.4 ui-monospace,Consolas,monospace" }) as HTMLTextAreaElement;
    const go = h("button", { class: "primary", text: t("Avanti") }) as HTMLButtonElement;
    go.addEventListener("click", async () => {
      const source = area.value;
      if (!source.trim()) return;
      try {
        const analysis = await Bridge.artifactAnalyse(source, "", "");
        show({ source, kind: analysis.kind, title: analysis.title, from: "", analysis });
      } catch (e) {
        say(errText(e));
      }
    });
    chosen.append(area, h("div", { class: "row" }, go));
    area.focus();
  }

  function show(p: Picked) {
    clear(chosen);
    const a = p.analysis;
    const lines = (label: string, items: string[], cls = "") => (items.length
      ? h("div", { class: `hint ${cls}` }, h("b", { text: `${label}: ` }), h("span", { text: items.join(" · ") }))
      : null);
    const name = h("input", { type: "text", value: p.title, style: "flex:1 1 220px;min-width:0" }) as HTMLInputElement;
    const icon = h("input", { type: "text", value: "✨", maxlength: "4", style: "width:4em;text-align:center" }) as HTMLInputElement;
    const frame = h("iframe", { sandbox: "allow-scripts allow-forms", title: t("Anteprima"), style: "width:100%;height:440px;border:1px solid var(--line, rgba(127,127,127,.3));border-radius:10px;background:#fff" }) as HTMLIFrameElement;
    const previewBtn = h("button", { text: t("Anteprima") }) as HTMLButtonElement;
    const previewBox = h("div", {});
    previewBtn.addEventListener("click", async () => {
      if (previewBox.childElementCount) {
        clear(previewBox);
        previewBtn.textContent = t("Anteprima");
        return;
      }
      try {
        frame.src = await Bridge.artifactPreview(p.source, p.kind, name.value || p.title);
        previewBox.append(frame, h("div", { class: "hint", text: t("Nell'anteprima i dati non si salvano e le domande a Claude non rispondono.") }));
        previewBtn.textContent = t("Chiudi l'anteprima");
      } catch (e) {
        say(errText(e));
      }
    });
    const create = h("button", { class: "primary", text: t("Crea l'integrazione") }) as HTMLButtonElement;
    create.addEventListener("click", async () => {
      create.disabled = true;
      try {
        const c = await Bridge.artifactImport(p.source, p.kind, name.value.trim() || p.title, icon.value.trim(), p.from);
        clear(chosen);
        const openIt = h("button", { class: "primary", text: t("Apri") }) as HTMLButtonElement;
        openIt.addEventListener("click", () => void Bridge.customOpenWindow(c.id));
        chosen.append(h("div", { class: "notice ok", text: t("Creata «{name}»: è nel menu dell'isola e nello Start. I dati che salva stanno nelle sue schede.", { name: c.name }) }), h("div", { class: "row" }, openIt));
        created(c);
      } catch (e) {
        create.disabled = false;
        say(errText(e));
      }
    });
    chosen.append(
      h("h3", { text: a.title }),
      h("div", { class: "hint", text: t("{kind} · {kb} KB{from}", { kind: a.kind === "html" ? t("Pagina HTML") : t("Componente React"), kb: Math.max(1, Math.round(a.size / 1024)), from: p.from ? ` · ${p.from}` : "" }) }),
      ...[lines(t("Librerie"), a.libraries), lines(t("Legge da internet"), a.network), lines(t("Adattato"), a.adapted), lines(t("Non funziona"), a.missing, "warn")].filter((x): x is HTMLDivElement => !!x),
      h("div", { class: "row" }, h("label", { text: t("Nome") }), name, h("label", { text: t("Icona") }), icon),
      h("div", { class: "row" }, previewBtn, h("span", { class: "spacer" }), create),
      previewBox);
  }

  return wrap;
}
