// «Condividi con il gruppo» (Edoardo, 28 Nov 2026): its own window, opened by
// every «Condividi…» (memory window, chat; lib.rs open_share_window). It shows
// the summary of what goes up, the pages the entry links to with EasyIsland's
// suggestion already ticked, the text of each one to change before it goes,
// and nothing leaves before «Conferma e condividi».
// A text changed here is shared as written and no longer follows the page
// (easymemory_condivisa.rs `a_mano`), until it is shared again unchanged.

import "../settings/settings.css";
import "../settings/settings-windows.css";
import "../settings/settings-light.css";
import "./share-window.css";
import { Bridge, IS_TAURI, onEvent, type EasymemoryPlan, type EasymemoryPlanItem } from "../core/bridge";
import { syncLanguage, t, tn } from "../core/i18n";
import { applyUiStyle } from "../core/uistyle";
import { applyFonts } from "../core/fonts";
import { h, clear } from "../views/dom";
import { DEFAULT_SETTINGS, type Settings } from "../core/state";

const root = document.getElementById("share-root")!;
const errText = (err: unknown) => String(err).replace(/^Error:\s*/, "");

type Kind = "pagina" | "nota";

/** One entry on screen: what share takes, whether it goes, its text as the user left it. */
interface Row {
  item: EasymemoryPlanItem;
  kind: Kind;
  key: string;
  on: boolean;
  text: string;
  open: boolean;
  editing: boolean;
}

/** Loaded: the entries chosen (several from the «Condivisione» view), the pages they name. */
let plan: { mancanti: string[] } | null = null;
let mains: Row[] = [];
let linked: Row[] = [];
let busy = false;
/** After «Conferma»: each entry and how it went. */
let results: { title: string; ok: boolean; text: string }[] | null = null;

function rowOf(item: EasymemoryPlanItem, on: boolean, kind: Kind, key: string): Row {
  return { item, kind, key, on, text: item.testo, open: false, editing: false };
}

const changed = (r: Row) => r.text.trim() !== r.item.testo.trim();

async function load(items: [Kind, string][]) {
  plan = null;
  mains = [];
  linked = [];
  results = null;
  draw();
  try {
    const plans: EasymemoryPlan[] = IS_TAURI ? await Promise.all(items.map(([k, key]) => Bridge.easymemorySharePlan(k, key))) : items.map(() => demoPlan());
    mains = plans.map((p, i) => rowOf(p.principale, true, items[i][0], items[i][1]));
    // One entry: its text open; many: closed, a click opens each.
    if (mains.length === 1) mains[0].open = true;
    const chosenPages = new Set(mains.filter((m) => m.kind === "pagina").map((m) => m.item.fonte));
    const byFonte = new Map<string, Row>();
    for (const p of plans) {
      for (const c of p.collegate) {
        if (chosenPages.has(c.fonte)) continue;
        const had = byFonte.get(c.fonte);
        if (had) {
          // Suggested by any of them: suggested.
          if (c.suggerita && !had.item.suggerita) had.item = { ...had.item, suggerita: true, motivo: c.motivo };
          had.on = had.item.suggerita;
        } else byFonte.set(c.fonte, rowOf(c, c.suggerita, "pagina", c.fonte));
      }
    }
    linked = [...byFonte.values()].sort((a, b) => Number(b.item.suggerita) - Number(a.item.suggerita) || a.item.titolo.localeCompare(b.item.titolo));
    plan = { mancanti: [...new Set(plans.flatMap((p) => p.mancanti))] };
  } catch (err) {
    clear(root);
    root.append(head(), h("div", { class: "sw-body" }, h("div", { class: "notice err", text: errText(err) })));
    return;
  }
  draw();
}

function head(): HTMLElement {
  return h("div", { class: "sw-head" },
    h("div", {},
      h("h1", { text: t("Condividi con il gruppo") }),
      h("p", { text: t("Controlla cosa vedranno i collaboratori, scegli le pagine collegate e conferma: prima non parte niente.") })));
}

/** The text of an entry: read only until «Modifica», then a field; «Ripristina» goes back to the page's. */
function textBox(r: Row): HTMLElement {
  const box = h("div", { class: "sw-text" });
  if (r.item.nuove?.length) {
    box.append(h("div", { class: "sw-warn" },
      h("b", { text: t("Righe nuove da quando l'hai condivisa (le vedranno i collaboratori):") }),
      h("ul", {}, ...r.item.nuove.slice(0, 40).map((l) => h("li", { text: l })))));
  }
  if (r.item.tolte.length) {
    box.append(h("div", { class: "sw-warn", text: t("Tolte {n} righe che sembrano password o chiavi (righe {list}): restano solo su questo PC.", { n: r.item.tolte.length, list: r.item.tolte.join(", ") }) }));
  }
  if (r.editing) {
    const area = h("textarea", { class: "sw-area", spellcheck: "false", "aria-label": t("Testo da condividere") }) as HTMLTextAreaElement;
    area.value = r.text;
    area.addEventListener("input", () => {
      r.text = area.value;
      drawFoot();
      mark.hidden = !changed(r);
    });
    const mark = h("div", { class: "sw-note", text: t("Modificata qui: si condivide così e non segue più la pagina, finché non la condividi di nuovo senza modifiche.") });
    mark.hidden = !changed(r);
    box.append(area, mark);
    queueMicrotask(() => area.focus());
  } else {
    box.append(h("pre", { class: "sw-pre", text: r.text }));
    if (changed(r)) box.append(h("div", { class: "sw-note", text: t("Modificata qui: si condivide così e non segue più la pagina, finché non la condividi di nuovo senza modifiche.") }));
  }
  const edit = h("button", { text: r.editing ? t("Fatto") : t("Modifica") }) as HTMLButtonElement;
  edit.addEventListener("click", () => {
    r.editing = !r.editing;
    draw();
  });
  const row = h("div", { class: "sw-actions" }, edit);
  if (changed(r)) {
    const back = h("button", { text: t("Ripristina il testo della pagina") }) as HTMLButtonElement;
    back.addEventListener("click", () => {
      r.text = r.item.testo;
      r.editing = false;
      draw();
    });
    row.append(back);
  }
  box.append(row);
  return box;
}

function state(r: Row): string {
  if (r.item.condivisa) return r.item.aMano ? t("già condivisa · scritta a mano") : t("già condivisa · si aggiorna da sola");
  return t("nuova");
}

function mainCard(r: Row): HTMLElement {
  const card = h("div", { class: "sw-card main" },
    h("div", { class: "sw-card-head" },
      h("span", { class: "sw-tag", text: r.item.tipo === "nota" ? t("nota") : t("pagina") }),
      h("b", { text: r.item.titolo }),
      h("span", { class: "sw-state", text: state(r) })),
    r.item.riassunto ? h("div", { class: "sw-dim", text: r.item.riassunto }) : "");
  if (mains.length > 1) {
    const show = h("button", { class: "sw-link", text: r.open ? t("Nascondi il testo") : t("Vedi e modifica") }) as HTMLButtonElement;
    show.addEventListener("click", () => {
      r.open = !r.open;
      draw();
    });
    const out = h("button", { class: "sw-link", text: t("Togli da questa condivisione") }) as HTMLButtonElement;
    out.addEventListener("click", () => {
      mains = mains.filter((m) => m !== r);
      draw();
    });
    card.append(h("div", { class: "sw-actions" }, show, out));
  }
  if (r.open) card.append(textBox(r));
  return card;
}

function linkRow(r: Row): HTMLElement {
  const shared = r.item.condivisa && !changed(r);
  const box = h("input", { type: "checkbox", "aria-label": r.item.titolo }) as HTMLInputElement;
  box.checked = r.on;
  box.addEventListener("change", () => {
    r.on = box.checked;
    card.classList.toggle("off", !r.on);
    drawFoot();
  });
  const show = h("button", { class: "sw-link", text: r.open ? t("Nascondi il testo") : t("Vedi e modifica") }) as HTMLButtonElement;
  show.addEventListener("click", () => {
    r.open = !r.open;
    draw();
  });
  const card = h("div", { class: `sw-card ${r.on ? "" : "off"}` },
    h("label", { class: "sw-card-head" },
      box,
      h("b", { text: r.item.titolo }),
      h("span", { class: `sw-why ${r.item.suggerita ? "yes" : ""}`, text: r.item.suggerita ? `${t("suggerita")} · ${r.item.motivo}` : r.item.motivo })),
    h("div", { class: "sw-row" }, r.item.riassunto ? h("span", { class: "sw-dim", text: r.item.riassunto }) : h("span"), show));
  if (shared) card.append(h("div", { class: "sw-dim", text: t("Spuntata: la aggiorna ora con la versione di questo PC.") }));
  if (r.open) card.append(textBox(r));
  return card;
}

const foot = h("div", { class: "sw-foot" });

function chosen(): Row[] {
  return [...mains, ...linked.filter((r) => r.on)];
}

function drawFoot() {
  clear(foot);
  if (!mains.length || !plan) return;
  if (results) {
    const close = h("button", { class: "primary", text: t("Chiudi") }) as HTMLButtonElement;
    close.addEventListener("click", () => void closeWindow());
    foot.append(h("div", { class: "sw-sum", text: results.every((r) => r.ok) ? t("Fatto: le voci sono nella memoria condivisa.") : t("Qualcosa non è andato: guarda sopra.") }), close);
    return;
  }
  const rows = chosen();
  const others = rows.length - mains.length;
  const hand = rows.filter(changed).length;
  const parts = [mains.length === 1 ? t("«{title}»", { title: mains[0].item.titolo }) : tn("{n} voce scelta", "{n} voci scelte", mains.length)];
  if (others) parts.push(tn("{n} pagina collegata", "{n} pagine collegate", others));
  const sum = h("div", { class: "sw-sum" },
    h("b", { text: t("Condividerai:") }), ` ${parts.join(" + ")}`,
    hand ? h("small", { text: ` · ${tn("{n} modificata a mano", "{n} modificate a mano", hand)}` }) : "");
  const no = h("button", { text: t("Annulla") }) as HTMLButtonElement;
  no.addEventListener("click", () => void closeWindow());
  const go = h("button", { class: "primary", text: t("Conferma e condividi") }) as HTMLButtonElement;
  go.disabled = busy || rows.some((r) => !r.text.trim());
  go.addEventListener("click", () => void confirm());
  foot.append(sum, h("div", { class: "sw-buttons" }, no, go));
}

function draw() {
  clear(root);
  root.append(head());
  const body = h("div", { class: "sw-body" });
  root.append(body, foot);
  if (!plan || !mains.length) {
    body.append(h("div", { class: "sw-dim", text: t("Preparo il riepilogo…") }));
    drawFoot();
    return;
  }
  if (results) {
    body.append(h("h2", { text: t("Risultato") }));
    for (const r of results) body.append(h("div", { class: `sw-result ${r.ok ? "ok" : "err"}` }, h("b", { text: `${r.ok ? "✓" : "✗"} ${r.title}` }), h("span", { text: r.text })));
    drawFoot();
    return;
  }
  body.append(h("h2", { text: t("Da condividere") }));
  for (const m of mains) body.append(mainCard(m));
  const main = mains.length === 1 ? mains[0] : null;
  if (main?.item.condivisa) {
    const stop = h("button", { class: "danger", text: t("Smetti di condividere «{title}»", { title: main.item.titolo }) }) as HTMLButtonElement;
    stop.addEventListener("click", async () => {
      stop.disabled = true;
      try {
        if (IS_TAURI) await Bridge.easymemoryUnshare(main!.item.id);
        results = [{ title: main!.item.titolo, ok: true, text: t("Non è più condivisa. Le versioni vecchie restano sul server finché scadono.") }];
      } catch (err) {
        results = [{ title: main!.item.titolo, ok: false, text: errText(err) }];
      }
      draw();
    });
    body.append(h("div", { class: "sw-actions" }, stop));
  }
  body.append(h("h2", {}, t("Pagine collegate"), h("small", { text: linked.length ? t("EasyIsland ha spuntato quelle che suggerisce: cambia pure") : t("nessuna pagina collegata") })));
  if (linked.length) {
    const all = h("button", { class: "sw-link", text: t("Spunta tutte") }) as HTMLButtonElement;
    all.addEventListener("click", () => {
      for (const r of linked) r.on = true;
      draw();
    });
    const none = h("button", { class: "sw-link", text: t("Nessuna") }) as HTMLButtonElement;
    none.addEventListener("click", () => {
      for (const r of linked) r.on = false;
      draw();
    });
    body.append(h("div", { class: "sw-actions" }, all, none));
  }
  for (const r of linked) body.append(linkRow(r));
  if (plan.mancanti.length) {
    body.append(h("div", { class: "sw-note", text: t("Citate ma senza pagina su questo PC: {list}. I collaboratori le vedono come nomi, non come pagine.", { list: plan.mancanti.join(", ") }) }));
  }
  drawFoot();
}

async function confirm() {
  if (!mains.length || busy) return;
  busy = true;
  drawFoot();
  const out: { title: string; ok: boolean; text: string }[] = [];
  for (const r of chosen()) {
    try {
      if (IS_TAURI) await Bridge.easymemoryShareEdited(r.kind, r.key, changed(r) ? r.text : null);
      out.push({ title: r.item.titolo, ok: true, text: changed(r) ? t("condivisa con il testo scritto qui") : r.item.condivisa ? t("aggiornata") : t("condivisa, si aggiorna da sola") });
    } catch (err) {
      out.push({ title: r.item.titolo, ok: false, text: errText(err) });
    }
  }
  results = out;
  busy = false;
  draw();
}

async function closeWindow() {
  if (IS_TAURI) await Bridge.closeShareWindow();
  else window.close();
}

/** Browser preview (npm run dev): a page with links, to see the window. */
function demoPlan(): EasymemoryPlan {
  const item = (id: string, titolo: string, testo: string, extra: Partial<EasymemoryPlanItem> = {}): EasymemoryPlanItem => ({
    id: `p_demo:${id}`, tipo: "pagina", fonte: id, titolo, alias: [], riassunto: "", testo, tolte: [], condivisa: false, suggerita: false, motivo: t("solo citata"), aMano: false, ...extra,
  });
  return {
    principale: item("easytech", "Easytech", "# Easytech\nriassunto: l'azienda\n\n- cliente: [[Studio Rossi]]\n- fornitore: [[VoipVoice]]\n- Listino: [[Listino Easytech]]\n- Referente: [[Lorenzo]]\n", { riassunto: "L'azienda, i clienti e i fornitori", suggerita: true, motivo: "" }),
    collegate: [
      item("studio-rossi", "Studio Rossi", "# Studio Rossi\n\nCommercialista, 6 postazioni.\n- fornitore: [[Easytech]]\n", { suggerita: true, motivo: t("si citano a vicenda"), riassunto: "Commercialista, 6 postazioni" }),
      item("voipvoice", "VoipVoice", "# VoipVoice\n\nCentralino in cloud.\n", { suggerita: true, motivo: t("collegata come «{rel}»", { rel: "fornitore" }) }),
      item("listino-easytech", "Listino Easytech", "# Listino Easytech\n\nPrezzi 2026.\n", { condivisa: true, motivo: t("già condivisa") }),
      item("lorenzo", "Lorenzo", "# Lorenzo\n\nTecnico.\n", { tolte: [4], motivo: t("ha righe che sembrano password o chiavi: guardala prima") }),
    ],
    mancanti: ["Wisp.store", "UniFi"],
  };
}

async function start() {
  let settings: Settings = structuredClone(DEFAULT_SETTINGS);
  const info = await Bridge.boot();
  if (info) {
    settings = { ...settings, ...info.settings };
    syncLanguage(settings.language);
  }
  document.title = t("Condividi con il gruppo — EasyIsland");
  applyUiStyle(settings.theme.style, settings.theme.scheme);
  applyFonts(settings.theme.fonts);
  document.body.removeAttribute("style");
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && !busy) void closeWindow();
  });
  if (!IS_TAURI) {
    const q = new URLSearchParams(location.search);
    const n = Number(q.get("n") ?? "1");
    void load(Array.from({ length: n }, (): [Kind, string] => [(q.get("kind") as Kind) ?? "pagina", q.get("key") ?? "easytech"]));
    return;
  }
  void onEvent<{ items: [Kind, string][] }>("share-open", (p) => void load(p.items));
  const pending = await Bridge.shareWindowPending();
  if (pending.length) void load(pending as [Kind, string][]);
}

void start();
