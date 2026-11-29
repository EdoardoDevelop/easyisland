// «Condivisione» (Edoardo, 28 Nov 2026): a screen of the memory window with
// all of this PC's memory and the group's side by side, to share quickly and
// to change an entry directly.
//   - Three columns: only mine, shared by me (with their state), the group's.
//   - Suggestions on top (easymemory_condivisa::overview): pages a shared one
//     names that are still only here, the same title in the group.
//   - Ticks or → open the share window (src/share-window/) with all of them:
//     nothing leaves before its «Conferma».
//   - A click on a row opens it in the editor on the right: «Salva» writes the
//     page or the note (easymemory_entry_save); a shared one goes up again at
//     the next round by itself. The group's entries are read only, with
//     «Lascia una nota».
// Built for a big memory: the columns draw only the rows in sight (fixed row
// height), the search and the filters work on the list in memory.

import "./sharing.css";
import { Bridge, IS_TAURI, type ShareClash, type ShareOverview, type ShareRow } from "../core/bridge";
import { t, tn } from "../core/i18n";
import { h, clear } from "../views/dom";
import { groupNoteBox } from "./share";

export interface SharingHost {
  /** A page in the map (the graph with it picked). */
  open(id: string): void;
}

type Kind = "pagina" | "nota";
type Col = "mine" | "shared" | "group";
const ROW = 30;
const errText = (err: unknown) => String(err).replace(/^Error:\s*/, "");

const STATE: Record<ShareRow["stato"], [string, string]> = {
  mia: ["", ""],
  auto: [t("si aggiorna da sola"), "ok"],
  attesa: [t("righe nuove da controllare"), "warn"],
  mano: [t("scritta a mano"), "dim"],
  gruppo: ["", ""],
};

/** One column: its rows after the filters, drawn a window at a time. */
class Column {
  readonly el: HTMLElement;
  private list = h("div", { class: "shv-list", role: "listbox" });
  private inner = h("div", { class: "shv-inner" });
  private count = h("small");
  /** «All the visible ones» for a column that ticks (set by the view). */
  readonly all = h("input", { type: "checkbox", class: "shv-all", hidden: "" }) as HTMLInputElement;
  private rows: ShareRow[] = [];
  readonly tools = h("div", { class: "shv-col-tools" });
  readonly foot = h("div", { class: "shv-col-foot" });

  constructor(title: string, private draw: (r: ShareRow) => HTMLElement, empty: string) {
    this.list.append(this.inner);
    this.list.addEventListener("scroll", () => this.paint(), { passive: true });
    new ResizeObserver(() => this.paint()).observe(this.list);
    this.el = h("section", { class: "shv-col" },
      h("div", { class: "shv-col-head" }, h("label", { class: "shv-col-title" }, this.all, h("b", { text: title })), this.count),
      this.tools,
      this.list,
      this.foot);
    this.list.dataset.empty = empty;
  }

  set(rows: ShareRow[], total: number) {
    this.rows = rows;
    this.count.textContent = rows.length === total ? tn("{n} voce", "{n} voci", total) : t("{n} di {tot}", { n: rows.length, tot: total });
    this.inner.style.height = `${rows.length * ROW}px`;
    this.list.classList.toggle("empty", !rows.length);
    this.paint();
  }

  /** Only the rows in sight, plus a few around. */
  paint() {
    const top = this.list.scrollTop;
    const height = this.list.clientHeight || 400;
    const from = Math.max(0, Math.floor(top / ROW) - 8);
    const to = Math.min(this.rows.length, Math.ceil((top + height) / ROW) + 8);
    clear(this.inner);
    for (let i = from; i < to; i++) {
      const el = this.draw(this.rows[i]);
      el.style.top = `${i * ROW}px`;
      this.inner.append(el);
    }
  }

  /** A row brought into sight (after a save or a suggestion). */
  reveal(id: string) {
    const i = this.rows.findIndex((r) => r.id === id);
    if (i < 0) return;
    const top = i * ROW;
    if (top < this.list.scrollTop || top > this.list.scrollTop + this.list.clientHeight - ROW) this.list.scrollTop = Math.max(0, top - ROW * 3);
    this.paint();
  }
}

export class SharingView {
  readonly el = h("div", { class: "shv", "aria-label": t("Condivisione") });
  private data: ShareOverview | null = null;
  private loading = false;
  private query = "";
  private kind: "" | Kind = "";
  private sort: "recenti" | "az" = "recenti";
  private sharedFilter: "" | "attesa" | "mano" = "";
  private person = "";
  private ticked = new Set<string>();
  /** «Condivise da me» ticked, to stop sharing them together. */
  private tickedShared = new Set<string>();
  private stopBtn = h("button", { class: "danger" }) as HTMLButtonElement;
  private sendNow = h("button", { class: "shv-small", text: t("Invia ora"), title: t("Manda adesso al gruppo le modifiche che tolgono righe; quelle con righe nuove aspettano che le controlli") }) as HTMLButtonElement;
  private picked: ShareRow | null = null;
  private sugOpen = false;
  private status = h("span", { class: "shv-status" });
  private sugBox = h("div", { class: "shv-sug" });
  /** The same page from more people: unified by themselves, or here to look at. */
  private clashBox = h("div", { class: "shv-sug shv-clash" });
  private clashes: ShareClash[] = [];
  private clashOpen = false;
  /** The node ids that are in a clash, for the tag on their rows. */
  private clashIds = new Set<string>();
  private editor = h("aside", { class: "shv-editor", hidden: "" });
  private cols: Record<Col, Column>;
  private shareBtn = h("button", { class: "primary" }) as HTMLButtonElement;

  constructor(private host: SharingHost) {
    const search = h("input", { class: "shv-search", type: "search", placeholder: t("Cerca in tutto: tuo e del gruppo"), "aria-label": t("Cerca nella condivisione") }) as HTMLInputElement;
    let timer = 0;
    search.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && search.value) {
        e.stopPropagation();
        search.value = "";
        this.query = "";
        this.fill();
      }
    });
    search.addEventListener("input", () => {
      window.clearTimeout(timer);
      timer = window.setTimeout(() => {
        this.query = search.value.trim().toLowerCase();
        this.fill();
      }, 120);
    });
    const kinds = this.seg([["", t("Tutto")], ["pagina", t("Pagine")], ["nota", t("Note")]], () => this.kind, (v) => (this.kind = v as "" | Kind));
    const sorts = this.seg([["recenti", t("Recenti")], ["az", t("A–Z")]], () => this.sort, (v) => (this.sort = v as "recenti" | "az"));
    const reload = h("button", { text: t("Ricarica"), title: t("Rilegge la memoria e lo stato delle condivisioni") }) as HTMLButtonElement;
    reload.addEventListener("click", () => void this.load());
    const top = h("div", { class: "shv-top" },
      h("div", { class: "shv-title" }, h("b", { text: t("Condivisione") }), this.status),
      search, kinds, sorts, reload);

    this.cols = {
      mine: new Column(t("Solo mie"), (r) => this.row(r, "mine"), t("Niente: hai condiviso tutto, o la ricerca non trova niente.")),
      shared: new Column(t("Condivise da me"), (r) => this.row(r, "shared"), t("Ancora niente: spunta qualcosa in «Solo mie» e condividila.")),
      group: new Column(t("Dal gruppo"), (r) => this.row(r, "group"), t("Qui arrivano le voci che condividono i collaboratori.")),
    };
    // «Solo mie» and «Condivise da me»: the box in the head ticks every visible row (after a search: the found ones).
    this.tickBox("mine", this.ticked, (r) => !r.bloccata);
    this.tickBox("shared", this.tickedShared, () => true);
    this.shareBtn.addEventListener("click", () => this.shareTicked());
    this.cols.mine.foot.append(this.shareBtn);
    this.cols.shared.tools.append(this.seg([["", t("Tutte")], ["attesa", t("Da inviare")], ["mano", t("A mano")]], () => this.sharedFilter, (v) => (this.sharedFilter = v as "" | "attesa" | "mano"), true));
    this.sendNow.addEventListener("click", async () => {
      this.sendNow.disabled = true;
      if (IS_TAURI) await Bridge.easymemorySyncNow();
      window.setTimeout(() => {
        this.sendNow.disabled = false;
        void this.load();
      }, 4000);
    });
    this.cols.shared.tools.append(this.sendNow);
    this.stopBtn.addEventListener("click", () => void this.unshare((this.data?.righe ?? []).filter((r) => this.tickedShared.has(r.id))));
    this.cols.shared.foot.append(this.stopBtn);

    const body = h("div", { class: "shv-body" }, this.cols.mine.el, this.cols.shared.el, this.cols.group.el, this.editor);
    this.el.append(top, this.clashBox, this.sugBox, body);
    window.addEventListener("focus", () => {
      if (!this.el.hidden && Date.now() - this.loadedAt > 4000) void this.load();
    });
  }

  private loadedAt = 0;

  private tickBox(col: Col, set: Set<string>, can: (r: ShareRow) => boolean) {
    const box = this.cols[col].all;
    box.hidden = false;
    box.title = t("Spunta tutte le voci visibili (dopo una ricerca: quelle trovate)");
    box.setAttribute("aria-label", box.title);
    box.addEventListener("change", () => {
      const rows = this.visible(col).filter(can);
      if (box.checked) for (const r of rows) set.add(r.id);
      else for (const r of rows) set.delete(r.id);
      this.fill();
    });
  }

  /** The head's box: ticked, empty or in between, after the visible rows. */
  private paintTickBox(col: Col, set: Set<string>, can: (r: ShareRow) => boolean) {
    const rows = this.visible(col).filter(can);
    const on = rows.filter((r) => set.has(r.id)).length;
    const box = this.cols[col].all;
    box.checked = rows.length > 0 && on === rows.length;
    box.indeterminate = on > 0 && on < rows.length;
    box.disabled = !rows.length;
  }

  show(on: boolean) {
    this.el.hidden = !on;
    if (on) void this.load();
  }

  async load() {
    if (this.loading) return;
    this.loading = true;
    if (!this.data) this.status.textContent = t("Leggo la memoria…");
    try {
      this.data = IS_TAURI ? await Bridge.easymemoryShareOverview() : demoOverview();
      this.clashes = IS_TAURI ? await Bridge.easymemoryClashes().catch(() => []) : demoClashes();
      this.clashIds = new Set(this.clashes.flatMap((c) => c.versioni.map((v) => v.id)));
      this.loadedAt = Date.now();
      // A ticked or opened row that is no longer there goes.
      const ids = new Set(this.data.righe.map((r) => r.id));
      for (const id of [...this.ticked]) if (!ids.has(id)) this.ticked.delete(id);
      const shared = new Set(this.data.righe.filter((r) => r.voce).map((r) => r.id));
      for (const id of [...this.tickedShared]) if (!shared.has(id)) this.tickedShared.delete(id);
      if (this.picked) {
        const again = this.data.righe.find((r) => r.id === this.picked!.id || (r.tipo === this.picked!.tipo && r.chiave === this.picked!.chiave));
        if (again) this.picked = again;
      }
    } catch (err) {
      this.status.textContent = errText(err);
      this.loading = false;
      return;
    }
    this.loading = false;
    this.fill();
    this.drawClashes();
    this.drawSuggestions();
    if (this.picked && this.editor.hidden === false) this.drawEditorHead();
  }

  // ── The columns ─────────────────────────────────────────────────────────

  private colOf(r: ShareRow): Col {
    return r.stato === "gruppo" ? "group" : r.stato === "mia" ? "mine" : "shared";
  }

  private visible(col: Col): ShareRow[] {
    const rows = (this.data?.righe ?? []).filter((r) => this.colOf(r) === col);
    const words = this.query.split(/\s+/).filter(Boolean);
    const out = rows.filter((r) => {
      if (this.kind && r.tipo !== this.kind) return false;
      if (col === "shared" && this.sharedFilter && r.stato !== this.sharedFilter) return false;
      if (col === "group" && this.person && r.autore !== this.person) return false;
      if (!words.length) return true;
      const text = `${r.titolo} ${r.autore}`.toLowerCase();
      return words.every((w) => text.includes(w));
    });
    out.sort(this.sort === "az" ? (a, b) => a.titolo.localeCompare(b.titolo) : (a, b) => b.data.localeCompare(a.data) || a.titolo.localeCompare(b.titolo));
    return out;
  }

  private fill() {
    if (!this.data) return;
    const all = this.data.righe;
    const total = (c: Col) => all.filter((r) => this.colOf(r) === c).length;
    for (const c of ["mine", "shared", "group"] as Col[]) this.cols[c].set(this.visible(c), total(c));
    // The group's people, as a choice when there is more than one.
    const people = [...new Set(all.filter((r) => r.stato === "gruppo").map((r) => r.autore))].sort();
    clear(this.cols.group.tools);
    if (people.length > 1) {
      this.cols.group.tools.append(this.seg([["", t("Tutti")], ...people.map((p): [string, string] => [p, p])], () => this.person, (v) => (this.person = v), true));
    } else if (people.length === 1) {
      this.cols.group.tools.append(h("span", { class: "shv-dim", text: people[0] }));
    }
    this.paintTickBox("mine", this.ticked, (r) => !r.bloccata);
    this.paintTickBox("shared", this.tickedShared, () => true);
    const n = this.ticked.size;
    this.shareBtn.textContent = n ? tn("Condividi {n} voce…", "Condividi {n} voci…", n) : t("Condividi le spuntate…");
    this.shareBtn.disabled = !n;
    const m = this.tickedShared.size;
    this.stopBtn.textContent = m ? tn("Smetti di condividere {n} voce…", "Smetti di condividere {n} voci…", m) : t("Smetti di condividere le spuntate…");
    this.stopBtn.disabled = !m;
    const pending = all.filter((r) => r.stato === "attesa").length;
    this.sendNow.hidden = !pending || !this.data.collegato;
    this.status.textContent = !this.data.collegato
      ? t("questo PC non è collegato a easymemory: si possono solo modificare le voci")
      : [tn("{n} solo tua", "{n} solo tue", total("mine")), tn("{n} condivisa", "{n} condivise", total("shared")), tn("{n} dal gruppo", "{n} dal gruppo", total("group")), pending ? tn("{n} da inviare", "{n} da inviare", pending) : ""].filter(Boolean).join(" · ");
  }

  private row(r: ShareRow, col: Col): HTMLElement {
    const el = h("div", { class: `shv-row ${this.picked?.id === r.id ? "on" : ""}`, role: "option", title: r.titolo });
    if (col === "mine") {
      const box = h("input", { type: "checkbox", "aria-label": r.titolo }) as HTMLInputElement;
      box.checked = this.ticked.has(r.id);
      box.disabled = r.bloccata;
      box.addEventListener("click", (e) => e.stopPropagation());
      box.addEventListener("change", () => {
        if (box.checked) this.ticked.add(r.id);
        else this.ticked.delete(r.id);
        this.fill();
      });
      el.append(box);
    }
    if (col === "shared") {
      const box = h("input", { type: "checkbox", "aria-label": r.titolo }) as HTMLInputElement;
      box.checked = this.tickedShared.has(r.id);
      box.addEventListener("click", (e) => e.stopPropagation());
      box.addEventListener("change", () => {
        if (box.checked) this.tickedShared.add(r.id);
        else this.tickedShared.delete(r.id);
        this.fill();
      });
      el.append(box);
    }
    el.append(h("i", { class: `shv-kind ${r.tipo}`, text: r.tipo === "nota" ? "N" : "P", title: r.tipo === "nota" ? t("nota") : t("pagina") }));
    el.append(h("span", { class: "shv-name", text: r.titolo }));
    if (r.bloccata) el.append(h("span", { class: "shv-tag bad", text: t("password"), title: t("Ha righe che sembrano password o chiavi: non si spunta con le altre; con → il riepilogo la condivide senza quelle righe") }));
    if (this.clashIds.has(r.id)) el.append(h("span", { class: "shv-tag bad", text: t("da sistemare"), title: t("Versioni diverse della stessa pagina: aprila da «Da sistemare»") }));
    if (r.anche && !this.clashIds.has(r.id)) el.append(h("span", { class: "shv-tag warn", text: col === "group" ? t("anche tua") : t("anche nel gruppo"), title: t("Clic per vedere l'altra") }));
    const [label, tone] = STATE[r.stato];
    if (label) el.append(h("span", { class: `shv-tag ${tone}`, text: label }));
    if (col === "group" && !this.person) el.append(h("span", { class: "shv-who", text: r.autore }));
    if (r.data) el.append(h("span", { class: "shv-date", text: shortDate(r.data) }));
    if (col === "mine" && this.data?.collegato) {
      const go = h("button", { class: "shv-go", text: "→", title: t("Condividi questa…"), "aria-label": t("Condividi «{title}»", { title: r.titolo }) }) as HTMLButtonElement;
      go.addEventListener("click", (e) => {
        e.stopPropagation();
        void this.openShare([r]);
      });
      el.append(go);
    }
    if (col === "shared" && r.voce) {
      const stop = h("button", { class: "shv-go stop", text: "×", title: t("Smetti di condividere"), "aria-label": t("Smetti di condividere «{title}»", { title: r.titolo }) }) as HTMLButtonElement;
      stop.addEventListener("click", (e) => {
        e.stopPropagation();
        void this.unshare([r]);
      });
      el.append(stop);
    }
    el.addEventListener("click", (e) => {
      const tag = (e.target as HTMLElement).closest(".shv-tag.warn");
      const other = tag && r.anche ? this.data?.righe.find((x) => x.id === r.anche) : null;
      void this.pick(other ?? r);
    });
    return el;
  }

  private seg(options: [string, string][], get: () => string, set: (v: string) => void, small = false): HTMLElement {
    const box = h("div", { class: `shv-seg ${small ? "small" : ""}`, role: "radiogroup" });
    const paint = () => {
      for (const b of box.querySelectorAll<HTMLButtonElement>("button")) b.classList.toggle("on", b.dataset.v === get());
    };
    for (const [v, label] of options) {
      const b = h("button", { text: label, "data-v": v, role: "radio" }) as HTMLButtonElement;
      b.addEventListener("click", () => {
        set(v);
        paint();
        this.fill();
      });
      box.append(b);
    }
    paint();
    return box;
  }

  // ── Clashes: the same page from more people ────────────────────────────

  private drawClashes() {
    clear(this.clashBox);
    this.clashBox.hidden = !this.clashes.length;
    if (!this.clashes.length) return;
    this.clashBox.append(h("b", { class: "shv-sug-title", text: tn("Da sistemare: {n} pagina con versioni diverse", "Da sistemare: {n} pagine con versioni diverse", this.clashes.length) }));
    const shown = this.clashOpen ? this.clashes : this.clashes.slice(0, 3);
    for (const c of shown) {
      const who = c.versioni.map((v) => (v.autore ? v.autore : t("tua"))).join(", ");
      const what = c.stato === "contenuta" ? t("una contiene tutte le altre") : t("versioni diverse");
      const go = h("button", { class: "shv-small", text: t("Sistema") }) as HTMLButtonElement;
      go.addEventListener("click", () => this.openClash(c));
      this.clashBox.append(h("div", { class: "shv-sug-row" }, h("span", {}, h("b", { text: c.titolo }), ` · ${who} · ${what}`), go));
    }
    if (this.clashes.length > 3) {
      const more = h("button", { class: "shv-link", text: this.clashOpen ? t("Meno") : t("Altri {n}", { n: this.clashes.length - 3 }) }) as HTMLButtonElement;
      more.addEventListener("click", () => {
        this.clashOpen = !this.clashOpen;
        this.drawClashes();
      });
      this.clashBox.append(more);
    }
  }

  /**
   * The versions side by side in the editor (the lines only one has marked),
   * the proposal to change by hand, and what to do with it.
   */
  private openClash(c: ShareClash) {
    if (this.picked && this.area.value !== this.original && !window.confirm(t("Le modifiche a «{title}» non sono salvate: lasciarle?", { title: this.picked.titolo }))) return;
    this.picked = null;
    this.area.oninput = null;
    this.editor.hidden = false;
    this.el.classList.add("editing");
    clear(this.editor);
    const close = h("button", { class: "shv-close", text: "×", title: t("Chiudi"), "aria-label": t("Chiudi") }) as HTMLButtonElement;
    close.addEventListener("click", () => {
      this.editor.hidden = true;
      this.el.classList.remove("editing");
    });
    this.editor.append(h("div", { class: "shv-ed-top" },
      h("div", { class: "shv-ed-head" }, h("span", { class: "shv-kind pagina", text: "P" }),
        h("div", {}, h("b", { text: c.titolo }), h("small", { text: tn("{n} versione", "{n} versioni", c.versioni.length) }))),
      close));
    // How many versions have each line: a line in only one is what differs.
    const count = new Map<string, number>();
    for (const v of c.versioni) for (const l of new Set(v.testo.split("\n").map((x) => x.trim()).filter(Boolean))) count.set(l, (count.get(l) ?? 0) + 1);
    for (const v of c.versioni) {
      const pre = h("div", { class: "shv-ver-text" });
      for (const l of v.testo.split("\n")) {
        const only = l.trim() && (count.get(l.trim()) ?? 0) < c.versioni.length;
        pre.append(h("div", { class: only ? "only" : "", text: l || " " }));
      }
      const det = h("details", { class: "shv-ver" }, h("summary", { text: v.autore ? t("Versione di {who}", { who: v.autore }) : t("La tua versione") }), pre);
      this.editor.append(det);
    }
    this.editor.append(h("div", { class: "shv-dim", text: c.stato === "contenuta"
      ? t("Una versione contiene già tutte le righe delle altre: la proposta è quella.")
      : t("Proposta: la tua versione (o la prima) con in fondo le righe che hanno solo le altre. In giallo le righe diverse. Cambiala come vuoi.") }));
    const area = h("textarea", { class: "shv-area", spellcheck: "false", "aria-label": t("Proposta unita") }) as HTMLTextAreaElement;
    area.value = c.proposta;
    const said = h("div", { class: "shv-said" });
    const acts = h("div", { class: "shv-ed-acts" });
    const mine = c.versioni.some((v) => !v.autore);
    const save = h("button", { class: "primary", text: mine ? t("Salva nella mia pagina") : t("Crea la mia pagina unita") }) as HTMLButtonElement;
    save.addEventListener("click", async () => {
      save.disabled = true;
      try {
        if (IS_TAURI) await Bridge.easymemoryClashSave(c.chiave, area.value);
        said.textContent = mine ? t("Salvata: se è condivisa, va al gruppo al prossimo giro.") : t("Pagina creata su questo PC: condividila per mandarla al gruppo.");
        await this.load();
      } catch (err) {
        said.textContent = errText(err);
        save.disabled = false;
      }
    });
    acts.append(save);
    for (const v of c.versioni.filter((x) => x.autore)) {
      const ask = h("button", { text: t("Suggerisci a {who}", { who: v.autore }) }) as HTMLButtonElement;
      ask.addEventListener("click", async () => {
        ask.disabled = true;
        try {
          const entry: [string, boolean] | null = IS_TAURI ? await Bridge.memoryGroupEntry(v.id) : [v.id, false];
          if (!entry) throw new Error(t("La voce di {who} non è più nel gruppo.", { who: v.autore }));
          const text = t("Proposta di unione per «{title}»:\n\n{text}", { title: c.titolo, text: area.value }).slice(0, 8000);
          if (IS_TAURI) await Bridge.easymemoryNoteSend(entry[0], text);
          said.textContent = t("Mandata a {who}: la unisce con un clic.", { who: v.autore });
        } catch (err) {
          said.textContent = errText(err);
          ask.disabled = false;
        }
      });
      acts.append(ask);
    }
    const apart = h("button", { text: t("Tieni separate") }) as HTMLButtonElement;
    apart.addEventListener("click", async () => {
      try {
        if (IS_TAURI) await Bridge.easymemoryClashApart(c.impronta);
        this.clashes = this.clashes.filter((x) => x !== c);
        this.clashIds = new Set(this.clashes.flatMap((x) => x.versioni.map((v) => v.id)));
        this.drawClashes();
        this.fill();
        this.editor.hidden = true;
        this.el.classList.remove("editing");
      } catch (err) {
        said.textContent = errText(err);
      }
    });
    acts.append(apart);
    this.editor.append(h("b", { class: "shv-small-title", text: t("Proposta unita (modificabile)") }), area, said, acts);
  }

  // ── Suggestions ─────────────────────────────────────────────────────────

  private drawSuggestions() {
    clear(this.sugBox);
    const list = this.data?.suggerimenti ?? [];
    this.sugBox.hidden = !list.length || !this.data?.collegato;
    if (this.sugBox.hidden) return;
    const shown = this.sugOpen ? list : list.slice(0, 2);
    this.sugBox.append(h("b", { class: "shv-sug-title", text: t("Suggerimenti") }));
    for (const s of shown) {
      const act = h("button", { class: "shv-small", text: s.tipo === "collegate" ? t("Spunta queste") : t("Confronta") }) as HTMLButtonElement;
      act.addEventListener("click", () => {
        if (s.tipo === "collegate") {
          for (const id of s.voci.slice(1)) this.ticked.add(id);
          this.fill();
          this.cols.mine.reveal(s.voci[1] ?? "");
        } else {
          const mine = this.data?.righe.find((r) => r.id === s.voci[0]);
          if (mine) void this.pick(mine);
        }
      });
      this.sugBox.append(h("div", { class: `shv-sug-row ${s.tipo}` }, h("span", { text: s.testo }), act));
    }
    if (list.length > 2) {
      const more = h("button", { class: "shv-link", text: this.sugOpen ? t("Meno") : t("Altri {n}", { n: list.length - 2 }) }) as HTMLButtonElement;
      more.addEventListener("click", () => {
        this.sugOpen = !this.sugOpen;
        this.drawSuggestions();
      });
      this.sugBox.append(more);
    }
  }

  // ── Sharing ─────────────────────────────────────────────────────────────

  private shareTicked() {
    const rows = (this.data?.righe ?? []).filter((r) => this.ticked.has(r.id));
    if (rows.length) void this.openShare(rows);
  }

  private async openShare(rows: ShareRow[]) {
    const items = rows.map((r): [Kind, string] => [r.tipo, r.chiave]);
    if (!IS_TAURI) {
      window.open(`/condivisione.html?n=${items.length}`, "_blank", "width=760,height=720");
      return;
    }
    try {
      await Bridge.openShareWindow(items);
      for (const r of rows) this.ticked.delete(r.id);
      this.fill();
    } catch (err) {
      this.status.textContent = errText(err);
    }
  }

  /**
   * «Smetti di condividere»: after a confirmation, each entry out of the group's
   * memory (easymemory_unshare); the page or the note stays here, back in «Solo mie».
   */
  private async unshare(rows: ShareRow[]) {
    const list = rows.filter((r) => r.voce);
    if (!list.length) return;
    const ask = list.length === 1
      ? t("Smettere di condividere «{title}»? I collaboratori non la vedranno più; su questo PC resta com'è.", { title: list[0].titolo })
      : tn("Smettere di condividere {n} voce? I collaboratori non la vedranno più; su questo PC resta com'è.", "Smettere di condividere {n} voci? I collaboratori non le vedranno più; su questo PC restano come sono.", list.length);
    if (!window.confirm(ask)) return;
    let bad = "";
    for (const r of list) {
      try {
        if (IS_TAURI) await Bridge.easymemoryUnshare(r.voce);
        this.tickedShared.delete(r.id);
      } catch (err) {
        bad = `${r.titolo}: ${errText(err)}`;
      }
    }
    if (!IS_TAURI) for (const r of list) Object.assign(r, { stato: "mia", voce: "" });
    else await this.load();
    this.fill();
    this.status.textContent = bad || tn("Non più condivisa: {n} voce.", "Non più condivise: {n} voci.", list.length);
    if (this.picked && list.some((r) => r.id === this.picked!.id)) {
      this.drawEditorHead();
      this.drawEditorActs();
    }
  }

  // ── The editor ──────────────────────────────────────────────────────────

  private area = h("textarea", { class: "shv-area", spellcheck: "false", "aria-label": t("Testo della voce") }) as HTMLTextAreaElement;
  private original = "";
  private editorHead = h("div", { class: "shv-ed-head" });
  private editorActs = h("div", { class: "shv-ed-acts" });
  private editorSaid = h("div", { class: "shv-said" });
  private editorExtra = h("div");

  private keysBound = false;

  /** Ctrl+S saves the open entry. */
  private bindKeys() {
    if (this.keysBound) return;
    this.keysBound = true;
    this.area.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        if (this.picked && this.picked.stato !== "gruppo" && this.area.value !== this.original) void this.save();
      }
    });
  }

  /**
   * From the map's panel: this view with that entry open (a page by its node,
   * a note by its text).
   */
  focus(nodeId: string, noteText = "") {
    const find = () => this.data?.righe.find((r) => r.id === nodeId || (noteText && r.tipo === "nota" && r.stato !== "gruppo" && noteText.startsWith(r.titolo)));
    const go = () => {
      const r = find();
      if (r) void this.pick(r);
    };
    if (this.data && find()) go();
    else void this.load().then(go);
  }

  private async pick(r: ShareRow) {
    this.bindKeys();
    if (this.picked && this.area.value !== this.original && !window.confirm(t("Le modifiche a «{title}» non sono salvate: lasciarle?", { title: this.picked.titolo }))) return;
    this.picked = r;
    this.cols[this.colOf(r)].reveal(r.id);
    for (const c of Object.values(this.cols)) c.paint();
    this.editor.hidden = false;
    this.el.classList.add("editing");
    clear(this.editor);
    const close = h("button", { class: "shv-close", text: "×", title: t("Chiudi"), "aria-label": t("Chiudi") }) as HTMLButtonElement;
    close.addEventListener("click", () => {
      if (this.area.value !== this.original && !window.confirm(t("Le modifiche a «{title}» non sono salvate: lasciarle?", { title: r.titolo }))) return;
      this.picked = null;
      this.editor.hidden = true;
      this.el.classList.remove("editing");
      for (const c of Object.values(this.cols)) c.paint();
    });
    this.editorSaid.textContent = "";
    clear(this.editorExtra);
    this.editor.append(h("div", { class: "shv-ed-top" }, this.editorHead, close), this.area, this.editorSaid, this.editorActs, this.editorExtra);
    this.drawEditorHead();
    this.area.value = t("Leggo…");
    this.area.readOnly = true;
    try {
      const got = IS_TAURI ? await Bridge.easymemoryEntryText(r.id, r.tipo, r.chiave) : { testo: `# ${r.titolo}\n\n${r.tipo === "nota" ? "" : "- vedi: [[Easytech]]\n"}Testo di prova.\n`, solaLettura: r.stato === "gruppo" };
      if (this.picked !== r) return;
      this.area.value = got.testo;
      this.original = got.testo;
      this.area.readOnly = got.solaLettura;
    } catch (err) {
      this.area.value = "";
      this.original = "";
      this.editorSaid.textContent = errText(err);
    }
    this.drawEditorActs();
    if (r.stato === "gruppo" && r.tipo === "pagina") this.editorExtra.append(groupNoteBox(r.id));
  }

  private drawEditorHead() {
    const r = this.picked;
    if (!r) return;
    clear(this.editorHead);
    const [label] = STATE[r.stato];
    const where = r.stato === "gruppo" ? t("di {who} · si legge soltanto", { who: r.autore }) : r.stato === "mia" ? t("solo su questo PC") : label;
    this.editorHead.append(
      h("span", { class: `shv-kind ${r.tipo}`, text: r.tipo === "nota" ? "N" : "P" }),
      h("div", {}, h("b", { text: r.titolo }), h("small", { text: [r.tipo === "nota" ? t("nota") : t("pagina"), where, r.data ? shortDate(r.data) : ""].filter(Boolean).join(" · ") })));
  }

  private drawEditorActs() {
    const r = this.picked;
    clear(this.editorActs);
    if (!r) return;
    if (r.stato !== "gruppo") {
      const save = h("button", { class: "primary", text: t("Salva") }) as HTMLButtonElement;
      const undo = h("button", { text: t("Annulla le modifiche") }) as HTMLButtonElement;
      const paint = () => {
        const dirty = this.area.value !== this.original;
        save.disabled = !dirty;
        undo.disabled = !dirty;
      };
      this.area.oninput = paint;
      paint();
      save.addEventListener("click", () => void this.save());
      undo.addEventListener("click", () => {
        this.area.value = this.original;
        paint();
      });
      this.editorActs.append(save, undo);
      if (this.data?.collegato) {
        const share = h("button", { class: r.stato === "attesa" ? "primary" : "", text: r.stato === "mia" ? t("Condividi…") : r.stato === "attesa" ? t("Controlla e invia…") : t("Condivisione…") }) as HTMLButtonElement;
        share.addEventListener("click", () => void this.openShare([r]));
        this.editorActs.append(share);
      }
      if (this.data?.collegato && r.voce && r.tipo === "pagina") {
        // Open to the group: the collaborators correct it too (easymemory_condivisa set_open).
        const open = h("button", { text: r.aperta ? t("Chiudi alle modifiche del gruppo") : t("Modificabile da tutti"), title: t("I collaboratori possono correggere questa pagina; le loro modifiche si uniscono alla tua") }) as HTMLButtonElement;
        open.addEventListener("click", async () => {
          open.disabled = true;
          try {
            await Bridge.easymemorySetOpen(r.voce, !r.aperta);
            this.editorSaid.textContent = r.aperta ? t("Chiusa: i collaboratori possono solo lasciarti una nota.") : t("Aperta: i collaboratori la possono correggere.");
            this.picked = { ...r, aperta: !r.aperta };
            await this.load();
            this.drawEditorActs();
          } catch (err) {
            this.editorSaid.textContent = errText(err);
            open.disabled = false;
          }
        });
        this.editorActs.append(open);
      }
      if (this.data?.collegato && r.voce) {
        const stop = h("button", { class: "danger", text: t("Smetti di condividere") }) as HTMLButtonElement;
        stop.addEventListener("click", () => void this.unshare([r]));
        this.editorActs.append(stop);
      }
      // A note keeps its date: only the text after it changes.
      if (r.tipo === "nota") this.editorSaid.textContent = t("La data della nota resta la stessa; il testo va su una riga.");
      if (r.stato === "mano") this.editorSaid.textContent = t("Condivisa con un testo scritto a mano: le modifiche qui non arrivano al gruppo finché non la condividi di nuovo.");
      if (r.stato === "attesa") this.editorSaid.textContent = t("Ha righe nuove rispetto a quella condivisa: vanno ai collaboratori solo dopo «Controlla e invia…».");
    } else if (r.aperta && r.tipo === "pagina") {
      // A collaborator's page open to the group: saved over its version.
      const save = h("button", { class: "primary", text: t("Salva per il gruppo") }) as HTMLButtonElement;
      const paint = () => (save.disabled = this.area.value === this.original);
      this.area.oninput = paint;
      paint();
      save.addEventListener("click", async () => {
        save.disabled = true;
        try {
          await Bridge.easymemoryGroupSave(r.id, this.area.value);
          this.original = this.area.value;
          this.editorSaid.textContent = t("Salvata: {who} la riceve unita alla sua.", { who: r.autore });
        } catch (err) {
          this.editorSaid.textContent = errText(err);
          paint();
        }
      });
      this.editorActs.append(save);
      this.editorSaid.textContent = t("{who} l'ha aperta al gruppo: puoi correggerla.", { who: r.autore });
    } else this.area.oninput = null;
    if (r.tipo === "pagina") {
      const map = h("button", { text: t("Apri nella mappa") }) as HTMLButtonElement;
      map.addEventListener("click", () => this.host.open(r.id));
      this.editorActs.append(map);
    }
  }

  private async save() {
    const r = this.picked;
    if (!r) return;
    try {
      const key = IS_TAURI ? await Bridge.easymemoryEntrySave(r.tipo, r.chiave, this.area.value) : r.chiave;
      this.original = this.area.value;
      this.editorSaid.textContent = r.stato === "mia" || r.stato === "mano" ? t("Salvata.") : t("Salvata. Se hai tolto righe vanno al gruppo da sole; le righe nuove aspettano «Controlla e invia…».");
      this.picked = { ...r, chiave: key };
      await this.load();
      this.drawEditorActs();
    } catch (err) {
      this.editorSaid.textContent = errText(err);
    }
  }
}

function shortDate(d: string): string {
  const m = /^(\d{4})-(\d{2})-(\d{2})/.exec(d);
  return m ? `${m[3]}/${m[2]}/${m[1].slice(2)}` : d.slice(0, 10);
}

/** Browser preview: two versions of a page that differ. */
function demoClashes(): ShareClash[] {
  const mine = "# Centro Sorriso\nStudio dentistico, 4 poltrone.\nReferente: dott.ssa Bianchi\n- fornitore: [[Easytech]]\n";
  const his = "# Centro Sorriso\nStudio dentistico, 4 poltrone.\nNAS: Synology DS920, backup notturno\n- fornitore: [[Easytech]]\n";
  return [{ chiave: "centro-sorriso", titolo: "Centro Sorriso", stato: "diverse", impronta: "demo", versioni: [{ id: "p:p4", autore: "", testo: mine }, { id: "g:ed|p:centro-sorriso", autore: "Edoardo", testo: his }], proposta: `${mine}\nNAS: Synology DS920, backup notturno\n` }];
}

/** Browser preview: a big memory, to see the columns with many rows. */
function demoOverview(): ShareOverview {
  const righe: ShareRow[] = [];
  const day = (i: number) => new Date(Date.now() - i * 36e5 * 7).toISOString().slice(0, 10);
  const names = ["Easytech", "Listino Easytech", "VoipVoice", "Clienti RDM", "Centro Sorriso", "Lorenzo", "UniFi", "Studio Rossi", "Officina Verdi", "NAS Synology", "Backup 3-2-1", "Certificati SSL", "Portale ticket", "Firewall sede", "Wisp.store"];
  for (let i = 0; i < 1200; i++) {
    const nota = i % 3 === 0;
    const titolo = nota ? `Nota ${i}: controllare il backup del cliente ${i % 40}` : i < names.length ? names[i] : `Pagina ${i} · cliente ${i % 90}`;
    const stato: ShareRow["stato"] = i === 0 ? "auto" : i % 41 === 0 ? "attesa" : i % 29 === 0 ? "auto" : i % 97 === 0 ? "mano" : "mia";
    righe.push({ id: nota ? `nota:${i}` : `p:p${i}`, tipo: nota ? "nota" : "pagina", chiave: `p${i}`, titolo, data: day(i), stato, autore: "", bloccata: i === 5 || i % 53 === 0, anche: i === 4 ? "g:ed|p:centro-sorriso" : "", voce: stato === "mia" ? "" : `demo:${i}` });
  }
  for (const [i, [who, titolo]] of [["Edoardo", "Talenti"], ["Edoardo", "Centro Sorriso"], ["Marco", "Turni reperibilità"], ["Giulia", "Prezzi VoIP 2026"]].entries()) {
    righe.push({ id: titolo === "Centro Sorriso" ? "g:ed|p:centro-sorriso" : `g:x|p:${i}`, tipo: "pagina", chiave: `g${i}`, titolo, data: day(i * 5), stato: "gruppo", autore: who, bloccata: false, anche: titolo === "Centro Sorriso" ? "p:p4" : "", voce: "" });
  }
  return {
    collegato: true,
    righe,
    suggerimenti: [
      { tipo: "collegate", testo: "«Easytech» è condivisa e cita 3 pagine solo tue: Listino Easytech, VoipVoice, Clienti RDM", voci: ["p:p0", "p:p1", "p:p2", "p:p3"] },
      { tipo: "collegate", testo: "«Pagina 29 · cliente 29» è condivisa e cita 2 pagine solo tue: Pagina 31, Pagina 32", voci: ["p:p29", "p:p31", "p:p32"] },
    ],
  };
}
