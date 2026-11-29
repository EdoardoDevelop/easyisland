// The records of personal integrations shared with the easymemory group
// (src-tauri/src/easymemory_schede.rs): the switch, with a look at what the
// group already has; the state of each one; what to do so the collaborators
// get it (publish it, share the integrations it links to); records deleted for
// everyone, to get back. Used by Impostazioni → Integrazioni and → Condivisione.

import { Bridge, onEvent } from "../core/bridge";
import type { Custom, CustomRecord } from "../core/state";
import { t } from "../core/i18n";
import { h, clear } from "../views/dom";
import { publishBox } from "./catalogo";

export interface SharedStatus { shared: boolean; linked: boolean; at: string; error: string; pending: number; clashes: number; records: number }

const errText = (err: unknown) => String(err).replace(/^Error:\s*/, "");

/** One line: how the sharing of this integration is going. */
export function statusText(s: SharedStatus | null): string {
  if (!s || !s.shared) return t("Le schede restano su questo PC.");
  const parts = [t("{n} schede condivise con il gruppo", { n: s.records })];
  if (s.error) parts.push(s.error);
  else if (!s.linked) parts.push(t("questo PC non è collegato a easymemory"));
  else if (s.at) parts.push(t("aggiornate alle {at}", { at: s.at.slice(11) || s.at }));
  if (s.pending) parts.push(t("{n} modifiche in attesa di invio", { n: s.pending }));
  if (s.clashes) parts.push(t("{n} da sistemare", { n: s.clashes }));
  return parts.join(" · ");
}

/** The integrations it picks records from (link fields and columns) that the group would not have. */
export function linkedNotShared(c: Custom, all: Custom[]): Custom[] {
  const ids = new Set<string>();
  for (const f of c.fields) {
    if (f.kind === "link" && f.source) ids.add(f.source);
    for (const col of f.columns ?? []) if (col.kind === "link" && col.source) ids.add(col.source);
  }
  ids.delete(c.id);
  return all.filter((x) => ids.has(x.id) && !x.shared);
}

/**
 * The switch. Switching on first asks the group what is already there: an
 * integration with the same id made by someone else would mix its records
 * with these, so that is said before.
 */
export function sharedSwitch(c: Custom, done: (saved: Custom) => void, feedback: HTMLElement): HTMLElement {
  const box = h("span", { style: "display:inline-flex;gap:6px;align-items:center;flex-wrap:wrap" });
  const set = async (on: boolean) => {
    clear(feedback);
    try {
      done(await Bridge.customSetShared(c.id, on));
    } catch (err) {
      feedback.append(h("div", { class: "notice err", text: errText(err) }));
      done(c);
    }
  };
  // The same switch as the rest of Impostazioni (main.ts `toggle`).
  const sw = h("button", { class: c.shared ? "switch on" : "switch", "aria-pressed": !!c.shared }) as HTMLButtonElement;
  sw.addEventListener("click", async () => {
    const on = !sw.classList.contains("on");
    sw.classList.toggle("on", on);
    if (!on) return void set(false);
    sw.disabled = true;
    let there: { count: number; people: string[] };
    try {
      there = await Bridge.customSharedCheck(c.id);
    } catch (err) {
      feedback.append(h("div", { class: "notice err", text: errText(err) }));
      sw.classList.remove("on");
      sw.disabled = false;
      return;
    }
    const mine = ((await Bridge.customRecords(c.id)) ?? []).length;
    sw.disabled = false;
    if (!there.count || !mine) return void set(true);
    // Both sides have records: say it before mixing them.
    clear(box);
    const yes = h("button", { class: "primary", text: t("Unisci e condividi") }) as HTMLButtonElement;
    const no = h("button", { text: t("Annulla") });
    yes.addEventListener("click", () => { yes.disabled = true; void set(true); });
    no.addEventListener("click", () => done(c));
    box.append(h("span", { class: "hint", text: t("Nel gruppo ci sono già {n} schede di «{name}» ({who}): le tue {m} si uniranno a quelle. Se sono due integrazioni diverse con lo stesso nome, rinominane una prima.", {
      n: there.count, name: c.name, who: there.people.join(", ") || "—", m: mine,
    }) }), yes, no);
  });
  box.append(sw);
  return box;
}

/** Records deleted for everyone: the list, with «Recupera». */
export function removedBox(c: Custom, into: HTMLElement, titleOf: (r: CustomRecord) => string) {
  clear(into);
  into.append(h("div", { class: "hint", text: t("Leggo le schede eliminate…") }));
  void Bridge.customSharedRemoved(c.id).then((list) => {
    clear(into);
    if (!list.length) {
      into.append(h("div", { class: "hint", text: t("Nessuna scheda eliminata da recuperare.") }));
      return;
    }
    for (const r of list) {
      const rec: CustomRecord = { id: r.id, created: "", updated: r.at, values: r.values ?? {} };
      const back = h("button", { class: "link-btn", text: t("Recupera") }) as HTMLButtonElement;
      back.addEventListener("click", async () => {
        back.disabled = true;
        try {
          await Bridge.customSharedRestore(c.id, r.id, r.values ?? {});
          back.textContent = t("Recuperata");
        } catch (err) {
          back.disabled = false;
          back.textContent = errText(err);
        }
      });
      into.append(h("div", { class: "custom-record-row" },
        h("span", { class: "custom-record-title", style: "flex:1;min-width:0", text: titleOf(rec) }),
        h("span", { class: "custom-record-when", text: t("eliminata da {who}, {at}", { who: r.by || "—", at: r.at }) }),
        back));
    }
  }).catch((err) => {
    clear(into);
    into.append(h("div", { class: "notice err", text: errText(err) }));
  });
}

/** A record's title from the description (like the island's list), for Impostazioni. */
function plainTitle(c: Custom, r: CustomRecord): string {
  const tpl = c.title?.trim();
  if (tpl) return tpl.replace(/\{\{\s*([\w.-]+)\s*\}\}/g, (_, k: string) => String(r.values[k] ?? "")).trim() || r.id;
  const f = c.titleField || c.fields.find((x) => x.kind === "text")?.id || "";
  return String(r.values[f] ?? "") || r.id;
}

/** Impostazioni → Condivisione: every personal integration and its sharing. */
export function sharedIntegrationsSection(): HTMLElement {
  const list = h("div", { style: "display:flex;flex-direction:column;gap:10px" });
  const load = async () => {
    clear(list);
    const all = (await Bridge.customsList()) ?? [];
    const own = (await Bridge.catalogOwn()) ?? [];
    if (!all.length) {
      list.append(h("div", { class: "hint", text: t("Nessuna integrazione personale: chiedi alla chat di crearne una.") }));
      return;
    }
    for (const c of all) {
      const feedback = h("div", {});
      const under = h("div", {});
      const state = h("span", { class: "hint", text: "…" });
      const s = (await Bridge.customSharedStatus(c.id)) as SharedStatus | null;
      state.textContent = statusText(s);
      const notes: HTMLElement[] = [];
      if (c.shared) {
        const mineUnpublished = own.find((o) => o.tipo === "integrazione" && o.locale === c.id && !o.pubblicata);
        if (mineUnpublished) {
          const pub = h("button", { text: t("Pubblica…") });
          pub.addEventListener("click", () => publishBox("integrazione", c.id, under, () => void load()));
          notes.push(h("div", { class: "row" }, h("span", { class: "hint", style: "flex:1", text: t("I collaboratori non ce l'hanno ancora: pubblicala nel catalogo, la installano da lì e vedono le stesse schede.") }), pub));
        }
        const links = linkedNotShared(c, all);
        if (links.length) {
          notes.push(h("div", { class: "notice warn", text: t("Prende schede da {list}, che non è condivisa: i collaboratori non le troveranno. Condividi anche quella.", { list: links.map((x) => `«${x.name}»`).join(", ") }) }));
        }
        const now = h("button", { text: t("Sincronizza ora") });
        now.addEventListener("click", () => {
          void Bridge.easymemorySyncNow();
          state.textContent = t("Sincronizzo…");
          setTimeout(() => void load(), 4000);
        });
        const gone = h("button", { text: t("Eliminate di recente…") });
        gone.addEventListener("click", () => {
          if (under.childElementCount) return clear(under);
          removedBox(c, under, (r) => plainTitle(c, r));
        });
        notes.push(h("div", { class: "row" }, now, gone));
      }
      list.append(h("div", { style: "display:flex;flex-direction:column;gap:4px" },
        h("div", { class: "row" },
          h("div", { style: "flex:1;display:flex;flex-direction:column;gap:2px;min-width:0" },
            h("span", { text: `${c.icon ? `${c.icon} ` : ""}${c.name}` }), state),
          sharedSwitch(c, () => void load(), feedback)),
        ...notes, feedback, under));
    }
  };
  void load();
  void onEvent<{ id: string }>("custom-records", () => { if (list.isConnected) void load(); });
  return h("section", {},
    h("h2", {}, h("span", { text: t("Integrazioni condivise") })),
    h("div", { class: "hint", text: t("Accendi un'integrazione e le sue schede si aggiornano su tutti i PC del gruppo che ce l'hanno: chi la installa dal catalogo vede le stesse schede. Senza rete si lavora lo stesso; i file dei campi «file» e le chiavi restano su ogni PC.") }),
    list);
}
