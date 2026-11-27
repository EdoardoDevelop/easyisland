// Impostazioni → Condivisione → Catalogo (src-tauri/src/easymemory_catalogo.rs):
// what the group published (skills, personal integrations, portal recipes,
// MCP servers) with Installa / Aggiorna / Disinstalla, and this PC's own
// items with Pubblica. Installing always shows the card first (what it runs,
// the servers the author declares, the keys it asks, where it writes); an
// update shows the differences. Nothing installs or updates by itself.

import { Bridge, onEvent, type CatalogCard, type CatalogItem, type CatalogMcp } from "../core/bridge";
import { t } from "../core/i18n";
import { h, clear } from "../views/dom";

const errText = (err: unknown) => String(err).replace(/^Error:\s*/, "");

function kindName(kind: string): string {
  switch (kind) {
    case "abilita": return t("Abilità");
    case "integrazione": return t("Integrazione");
    case "ricetta": return t("Ricetta");
    case "mcp": return t("Server MCP");
    default: return kind;
  }
}

function authorName(a: CatalogItem["autore"]): string {
  return typeof a === "string" ? a : a?.nome ?? "";
}

/** The card as the user reads it before a click. */
function cardView(s: CatalogCard): HTMLElement {
  const list = (title: string, items: string[], empty: string, warn = false) =>
    h("div", { style: "display:flex;flex-direction:column;gap:2px" },
      h("b", { text: title }),
      items.length
        ? h("ul", { style: "margin:0 0 0 18px" }, ...items.map((x) => h("li", { class: warn ? "catalog-warn" : "", text: x })))
        : h("span", { class: "hint", text: empty }));
  return h("div", { class: "catalog-card" },
    h("div", { class: "hint", text: `${kindName(s.tipo)} · ${t("versione {v}", { v: s.versione || 1 })}${s.autore ? ` · ${s.autore.nome}` : ""}` }),
    ...(s.descrizione ? [h("div", { text: s.descrizione })] : []),
    ...(s.note_versione ? [h("div", { class: "hint", text: t("Novità: {note}", { note: s.note_versione }) })] : []),
    list(t("Cosa esegue"), [...s.esegue.comandi, ...s.esegue.script], t("Nessun comando né script."), true),
    list(t("Server che contatta (dichiarati dall'autore)"), s.server, t("Nessuno dichiarato.")),
    list(t("Chiavi che chiede"), s.chiavi, t("Nessuna.")),
    list(t("Dove scrive"), s.cartelle, t("Solo la sua copia.")),
    list(t("File"), s.file.map((f) => `${f.nome} (${Math.max(1, Math.round(f.dimensione / 1024))} KB)`), "—"),
  );
}

/** The server's differences between the installed and the new version. */
function diffView(d: unknown): HTMLElement | null {
  if (!d || typeof d !== "object") return null;
  const o = d as { scheda?: unknown[]; file?: { nome: string; stato: string; diff?: string }[] };
  const box = h("div", { class: "catalog-card" }, h("b", { text: t("Cosa cambia rispetto a quella installata") }));
  for (const c of o.scheda ?? []) box.append(h("div", { class: "catalog-warn", text: typeof c === "string" ? c : JSON.stringify(c) }));
  for (const f of o.file ?? []) {
    box.append(h("div", { text: `${f.nome}: ${f.stato}` }));
    if (f.diff) box.append(h("pre", { class: "catalog-diff", text: f.diff }));
  }
  return box;
}

// ── The group's catalogue ─────────────────────────────────────────────────────

function installBox(item: CatalogItem, into: HTMLElement, reload: () => Promise<void>) {
  clear(into);
  const said = h("div", {});
  into.append(h("div", { class: "hint", text: t("Leggo la scheda…") }));
  void Bridge.catalogPreview(item.id).then((p) => {
    clear(into);
    const keys: Record<string, HTMLInputElement> = {};
    const keyRows = p.scheda.chiavi.map((name) => {
      const el = h("input", { type: "password", placeholder: name, autocomplete: "off", style: "flex:1 1 auto;min-width:0" }) as HTMLInputElement;
      keys[name] = el;
      return h("div", { class: "row" }, h("label", { text: name }), el);
    });
    const go = h("button", { class: "primary", text: p.installata != null ? t("Aggiorna") : t("Installa") }) as HTMLButtonElement;
    go.addEventListener("click", async () => {
      go.disabled = true;
      clear(said);
      const values: Record<string, string> = {};
      for (const [k, el] of Object.entries(keys)) if (el.value.trim()) values[k] = el.value;
      try {
        const msg = await Bridge.catalogInstall(item.id, p.scheda.versione, values);
        clear(into);
        into.append(h("div", { class: "notice ok", text: msg }));
        await reload();
      } catch (err) {
        said.append(h("div", { class: "notice err", text: errText(err) }));
        go.disabled = false;
      }
    });
    const no = h("button", { text: t("Annulla") });
    no.addEventListener("click", () => clear(into));
    const diff = p.installata != null ? diffView(p.differenze) : null;
    into.append(h("div", { class: "catalog-box" },
      cardView(p.scheda),
      ...(diff ? [diff] : []),
      ...(p.conflitto ? [h("div", { class: "notice warn", text: p.conflitto })] : []),
      ...(keyRows.length ? [h("div", { class: "hint", text: p.scheda.tipo === "mcp"
        ? t("I valori vanno nella configurazione di Claude Code, come li scrive «claude mcp add» (prima ne faccio una copia datata).")
        : t("I valori restano in Gestione credenziali di Windows. Puoi lasciarli vuoti e metterli dopo.") }), ...keyRows] : []),
      h("div", { class: "row" }, go, no),
      said));
  }).catch((err) => {
    clear(into);
    into.append(h("div", { class: "notice err", text: errText(err) }));
  });
}

function catalogList(): HTMLElement {
  const box = h("div", { style: "display:flex;flex-direction:column;gap:8px" });
  const load = async () => {
    clear(box);
    let items: CatalogItem[] = [];
    try {
      items = await Bridge.catalogList();
    } catch (err) {
      box.append(h("div", { class: "notice err", text: errText(err) }));
      return;
    }
    if (!items.length) {
      box.append(h("div", { class: "hint", text: t("Il catalogo è vuoto: pubblica qui sotto un'abilità, un'integrazione, una ricetta o un server MCP.") }));
      return;
    }
    for (const item of items) {
      const under = h("div", {});
      const buttons: HTMLElement[] = [];
      if (item.mia) {
        const off = h("button", { text: t("Ritira") }) as HTMLButtonElement;
        off.addEventListener("click", async () => {
          off.disabled = true;
          try { await Bridge.catalogWithdraw(item.id); await load(); } catch (err) { under.append(h("div", { class: "notice err", text: errText(err) })); off.disabled = false; }
        });
        buttons.push(off);
      } else {
        if (item.installata == null || item.installata < item.versione) {
          const b = h("button", { text: item.installata == null ? t("Installa…") : t("Aggiorna…") });
          b.addEventListener("click", () => installBox(item, under, load));
          buttons.push(b);
        }
        if (item.installata != null) {
          const rm = h("button", { text: t("Disinstalla") }) as HTMLButtonElement;
          rm.addEventListener("click", async () => {
            rm.disabled = true;
            try { await Bridge.catalogUninstall(item.id); await load(); } catch (err) { under.append(h("div", { class: "notice err", text: errText(err) })); rm.disabled = false; }
          });
          buttons.push(rm);
        }
      }
      const state = item.mia ? t("tua") : item.installata == null ? "" : item.installata < item.versione ? t("aggiornamento disponibile") : t("installata");
      box.append(h("div", { style: "display:flex;flex-direction:column;gap:4px" },
        h("div", { class: "row" },
          h("div", { style: "flex:1;display:flex;flex-direction:column;gap:2px;min-width:0" },
            h("span", { text: `${item.nome}` }),
            h("span", { class: "hint", text: [kindName(item.tipo), authorName(item.autore) + (item.autore_uscito ? ` (${t("autore uscito")})` : ""), t("versione {v}", { v: item.versione }), state, item.installazioni ? t("{n} installazioni", { n: item.installazioni }) : ""].filter(Boolean).join(" · ") })),
          ...buttons),
        under));
    }
  };
  void load();
  void onEvent("easymemory-catalogo", () => { if (box.isConnected) void load(); });
  return box;
}

// ── Publishing ────────────────────────────────────────────────────────────────

function publishBox(kind: string, key: string, into: HTMLElement, done: () => void, mcp?: CatalogMcp) {
  clear(into);
  void Bridge.catalogPublishPreview(kind, key, mcp).then((p) => {
    clear(into);
    const note = h("input", { type: "text", placeholder: t("Cosa cambia in questa versione (facoltativo)"), style: "flex:1 1 auto;min-width:0" }) as HTMLInputElement;
    const said = h("div", {});
    const no = h("button", { text: t("Annulla") });
    no.addEventListener("click", () => clear(into));
    if (p.sospette.length) {
      into.append(h("div", { class: "catalog-box" },
        h("div", { class: "notice err", text: t("Non si pubblica: ci sono righe che sembrano chiavi o password ({list}). Mettile in Gestione credenziali e nel testo lascia solo il nome della chiave.", { list: p.sospette.join(", ") }) }),
        h("div", { class: "row" }, no)));
      return;
    }
    const go = h("button", { class: "primary", text: t("Pubblica") }) as HTMLButtonElement;
    go.addEventListener("click", async () => {
      go.disabled = true;
      try {
        const l = await Bridge.catalogPublish(kind, key, note.value, mcp);
        clear(into);
        into.append(h("div", { class: "notice ok", text: t("Pubblicata nel catalogo, versione {v}.", { v: l.versione }) }));
        done();
      } catch (err) {
        said.append(h("div", { class: "notice err", text: errText(err) }));
        go.disabled = false;
      }
    });
    into.append(h("div", { class: "catalog-box" },
      h("div", { class: "hint", text: t("Così la vedranno i colleghi:") }),
      cardView(p.scheda),
      h("div", { class: "row" }, note),
      h("div", { class: "row" }, go, no),
      said));
  }).catch((err) => {
    clear(into);
    into.append(h("div", { class: "notice err", text: errText(err) }));
  });
}

function mcpForm(into: HTMLElement, done: () => void): HTMLElement {
  const f = (placeholder: string) => h("input", { type: "text", placeholder, spellcheck: "false", style: "flex:1 1 auto;min-width:0" }) as HTMLInputElement;
  const name = f(t("nome (per esempio zammad)"));
  const desc = f(t("a cosa serve"));
  const cmd = f(t("comando (per esempio npx)"));
  const args = f(t("argomenti, separati da spazi"));
  const keys = f(t("nomi delle chiavi, separati da virgole (mai i valori)"));
  const hosts = f(t("server che contatta, separati da virgole"));
  const go = h("button", { text: t("Anteprima") });
  const split = (s: string, by: RegExp) => s.split(by).map((x) => x.trim()).filter(Boolean);
  go.addEventListener("click", () => publishBox("mcp", "", into, done, {
    nome: name.value.trim(), descrizione: desc.value.trim(), comando: cmd.value.trim(),
    argomenti: split(args.value, /\s+/), chiavi: split(keys.value, /,/), server: split(hosts.value, /,/),
  }));
  return h("details", {},
    h("summary", { text: t("Pubblica un server MCP") }),
    h("div", { class: "hint", text: t("Descrivilo a mano: la sua configurazione in Claude Code non viene letta, perché può contenere chiavi.") }),
    h("div", { class: "row" }, h("label", { text: t("Nome") }), name),
    h("div", { class: "row" }, h("label", { text: t("Descrizione") }), desc),
    h("div", { class: "row" }, h("label", { text: t("Comando") }), cmd),
    h("div", { class: "row" }, h("label", { text: t("Argomenti") }), args),
    h("div", { class: "row" }, h("label", { text: t("Chiavi") }), keys),
    h("div", { class: "row" }, h("label", { text: t("Server") }), hosts),
    h("div", { class: "row" }, h("label", { text: "" }), go));
}

function ownList(): HTMLElement {
  const box = h("div", { style: "display:flex;flex-direction:column;gap:6px" });
  const under = h("div", {});
  const load = async () => {
    clear(box);
    const own = (await Bridge.catalogOwn()) ?? [];
    for (const o of own) {
      const here = h("div", {});
      const pub = h("button", { text: o.pubblicata ? t("Nuova versione…") : t("Pubblica…") });
      pub.addEventListener("click", () => publishBox(o.tipo, o.locale, here, () => void load()));
      box.append(h("div", { style: "display:flex;flex-direction:column;gap:4px" },
        h("div", { class: "row" },
          h("div", { style: "flex:1;display:flex;flex-direction:column;gap:2px;min-width:0" },
            h("span", { text: o.nome }),
            h("span", { class: "hint", text: [kindName(o.tipo), o.pubblicata ? t("pubblicata, versione {v}", { v: o.pubblicata.versione }) : ""].filter(Boolean).join(" · ") })),
          ...(o.tipo === "mcp" ? [] : [pub])),
        here));
    }
    if (!own.length) box.append(h("div", { class: "hint", text: t("Su questo PC non ci sono abilità, integrazioni personali o ricette da pubblicare.") }));
  };
  void load();
  return h("div", { style: "display:flex;flex-direction:column;gap:8px" }, box, mcpForm(under, () => void load()), under);
}

export function catalogSection(): HTMLElement {
  return h("section", {},
    h("h2", {}, h("span", { text: t("Catalogo del gruppo") })),
    h("div", { class: "hint", text: t("Abilità, integrazioni personali, ricette dei portali e server MCP dei colleghi. Prima di installare vedi cosa esegue, quali server contatta e quali chiavi chiede; gli aggiornamenti mostrano le differenze e non partono mai da soli. Ciò che installi è una copia tua, modificabile.") }),
    catalogList(),
    h("h3", { text: t("Pubblica le tue") }),
    ownList(),
  );
}
