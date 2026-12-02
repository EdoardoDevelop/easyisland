// Impostazioni → Condivisione: the link to easymemory, the group's memory
// service on the VPS (src-tauri/src/easymemory.rs; contract in the easymemory
// repository, docs/api.md). Not linked: «Entra» with an invitation or «Crea il
// gruppo» with the installation code. Linked: who is in the group, this
// person's PCs, invitations, «Scollega». Everyone is an administrator.
// Linked, the state stays on top and the rest is split in tabs (Memoria, File,
// Integrazioni, Catalogo, Gruppo); the received notes show as a badge.

import { Bridge, onEvent, type EasymemoryInfo, type EasymemoryInvite, type EasymemoryNote } from "../core/bridge";
import { t } from "../core/i18n";
import { h, clear } from "../views/dom";
import { catalogSection } from "./catalogo";
import { sharedIntegrationsSection } from "./schede-condivise";
import { filesSection } from "./file-condivisi";
import { createSubtabs } from "./main";

const errText = (err: unknown) => String(err).replace(/^Error:\s*/, "");

function field(placeholder: string, value = ""): HTMLInputElement {
  return h("input", { type: "text", value, placeholder, spellcheck: "false", style: "flex:1 1 auto;min-width:0" }) as HTMLInputElement;
}

function labeled(label: string, el: HTMLElement): HTMLElement {
  return h("div", { class: "row" }, h("label", { text: label }), el);
}

/** A button that asks once more in place: «Sì, …» / «Annulla». */
function confirmed(label: string, question: string, yes: string, act: () => Promise<void>, feedback: HTMLElement): HTMLElement {
  const box = h("span", { style: "display:inline-flex;gap:6px;align-items:center;flex-wrap:wrap" });
  const first = () => {
    clear(box);
    const b = h("button", { text: label });
    b.addEventListener("click", ask);
    box.append(b);
  };
  const ask = () => {
    clear(box);
    const ok = h("button", { class: "danger", text: yes }) as HTMLButtonElement;
    const no = h("button", { text: t("Annulla") });
    ok.addEventListener("click", async () => {
      ok.disabled = true;
      clear(feedback);
      try {
        await act();
      } catch (err) {
        feedback.append(h("div", { class: "notice err", text: errText(err) }));
      }
      first();
    });
    no.addEventListener("click", first);
    box.append(h("span", { class: "hint", text: question }), ok, no);
  };
  first();
  return box;
}

function copyButton(text: string): HTMLElement {
  const b = h("button", { text: t("Copia") });
  b.addEventListener("click", () => {
    void navigator.clipboard.writeText(text).then(() => { b.textContent = t("Copiato"); });
  });
  return b;
}

function when(iso?: string): string {
  if (!iso) return "";
  const d = new Date(iso);
  return Number.isNaN(d.getTime()) ? iso : d.toLocaleString();
}

// ── Not linked ────────────────────────────────────────────────────────────────

function linkSection(info: EasymemoryInfo | null, redraw: () => void): HTMLElement {
  const feedback = h("div", {});
  const url = field("https://vps.example.it:8443/easymemory", info?.url ?? "");
  const pc = field(info?.pcDefault || t("Nome di questo PC"));
  const code = field(t("Codice d'invito"));
  const name = field(t("Il tuo nome (se sei nuovo nel gruppo)"));
  const group = field(t("Nome del gruppo (per esempio l'azienda)"));
  let creating = false;

  const body = h("div", { style: "display:flex;flex-direction:column;gap:8px" });
  const go = h("button", { class: "primary" }) as HTMLButtonElement;
  const swap = h("button", { class: "link" });
  const paint = () => {
    clear(body);
    code.placeholder = creating ? t("Codice d'installazione") : t("Codice d'invito");
    name.placeholder = creating ? t("Il tuo nome") : t("Il tuo nome (se sei nuovo nel gruppo)");
    go.textContent = creating ? t("Crea il gruppo") : t("Entra");
    swap.textContent = creating ? t("Ho un codice d'invito") : t("Il gruppo non esiste ancora: crealo");
    body.append(
      labeled(t("Indirizzo"), url),
      labeled(creating ? t("Codice d'installazione") : t("Codice d'invito"), code),
      ...(creating ? [labeled(t("Gruppo"), group)] : []),
      labeled(t("Nome"), name),
      labeled(t("Questo PC"), pc),
      h("div", { class: "row" }, h("label", { text: "" }), go, swap),
      h("div", {
        class: "hint", text: creating
          ? t("Il codice d'installazione lo stampa easymemory al primo avvio e si legge nel suo pannello. Chi crea il gruppo ne è il primo membro.")
          : t("Il codice d'invito te lo dà un collaboratore già nel gruppo (Impostazioni → Condivisione → Gruppo). Vale una volta, per 48 ore."),
      }),
    );
  };
  swap.addEventListener("click", () => { creating = !creating; clear(feedback); paint(); });
  go.addEventListener("click", async () => {
    clear(feedback);
    if (!url.value.trim() || !code.value.trim() || (creating && (!group.value.trim() || !name.value.trim()))) {
      feedback.append(h("div", { class: "notice err", text: t("Compila indirizzo, codice e nomi.") }));
      return;
    }
    go.disabled = true;
    try {
      if (creating) await Bridge.easymemoryCreate(url.value, code.value, group.value, name.value, pc.value);
      else await Bridge.easymemoryJoin(url.value, code.value, name.value, pc.value);
      redraw();
    } catch (err) {
      feedback.append(h("div", { class: "notice err", text: errText(err) }));
    }
    go.disabled = false;
  });
  paint();

  return h("section", {},
    h("h2", {}, h("span", { text: t("Collega questo PC") })),
    h("div", { class: "hint", text: t("easymemory è il servizio del gruppo sulla VPS: la memoria personale si sincronizza tra i tuoi PC e quella condivisa la leggono tutti i collaboratori. Il gettone di questo PC resta in Gestione credenziali.") }),
    ...(info?.error ? [h("div", { class: "notice warn", text: info.error })] : []),
    body,
    feedback,
  );
}

// ── Linked ────────────────────────────────────────────────────────────────────

function statusSection(info: EasymemoryInfo, redraw: () => void): HTMLElement {
  const feedback = h("div", {});
  const state = info.connected
    ? t("Collegato al gruppo «{group}» come {name}, da {pc}.", { group: info.group || "—", name: info.person.name || "—", pc: info.link.pc || info.pcDefault })
    : info.error ?? t("Mi collego…");
  const panel = h("button", { text: t("Apri il pannello") });
  panel.addEventListener("click", async () => {
    clear(feedback);
    try {
      await Bridge.easymemoryPanel();
    } catch (err) {
      feedback.append(h("div", { class: "notice err", text: errText(err) }));
    }
  });
  // The last round: memory, shared entries and shared records travel together.
  const round = h("span", { class: "hint", style: "flex:1" });
  const paintRound = () => void Bridge.easymemoryLastRound().then((r) => {
    const [at, err] = r ?? ["", ""];
    round.textContent = err ? t("Ultima sincronizzazione non riuscita: {e}", { e: err })
      : at ? t("Ultima sincronizzazione alle {at}.", { at: at.slice(11) || at }) : t("Sincronizzazione in corso…");
  });
  paintRound();
  const now = h("button", { text: t("Sincronizza ora") });
  now.addEventListener("click", () => {
    void Bridge.easymemorySyncNow();
    round.textContent = t("Sincronizzo…");
    setTimeout(paintRound, 5000);
  });
  return h("section", {},
    h("h2", {}, h("span", { text: t("easymemory") })),
    h("div", { class: info.connected ? "notice ok" : "notice warn", text: state }),
    ...(info.connected ? [h("div", { class: "row" }, round, now)] : []),
    h("div", { class: "row" }, h("span", { class: "hint", style: "flex:1", text: info.url }),
      panel,
      confirmed(t("Scollega questo PC"), t("Il gettone viene tolto da questo PC. La memoria sul PC resta."), t("Sì, scollega"),
        async () => { await Bridge.easymemoryUnlink(""); redraw(); }, feedback)),
    feedback,
  );
}

function peopleSection(info: EasymemoryInfo, redraw: () => void): HTMLElement {
  const feedback = h("div", {});
  const list = h("div", { style: "display:flex;flex-direction:column;gap:6px" });
  for (const p of info.people) {
    const me = p.id === info.person.id;
    const left = p.left != null && p.left !== false;
    list.append(h("div", { class: "row" },
      h("span", { style: "flex:1", text: me ? t("{name} (tu)", { name: p.name }) : p.name }),
      left ? h("span", { class: "hint", text: t("uscito") })
        : me ? h("span", {})
          : confirmed(t("Fai uscire"), t("Tutti i suoi PC vengono scollegati; le sue voci restano, segnate «autore uscito»."), t("Sì, fai uscire"),
            async () => { await Bridge.easymemoryRemovePerson(p.id); redraw(); }, feedback)));
  }
  const pcs = h("div", { style: "display:flex;flex-direction:column;gap:6px" });
  for (const l of info.myLinks) {
    const id = String(l.id ?? "");
    const mine = id === info.link.id;
    pcs.append(h("div", { class: "row" },
      h("span", { style: "flex:1", text: mine ? t("{pc} (questo PC)", { pc: String(l.pc ?? "") }) : String(l.pc ?? "") }),
      mine ? h("span", {}) : confirmed(t("Scollega"), t("Quel PC smette subito di leggere e scrivere."), t("Sì, scollega"),
        async () => { await Bridge.easymemoryUnlink(id); redraw(); }, feedback)));
  }
  return h("section", {},
    h("h2", {}, h("span", { text: t("Persone del gruppo") })),
    h("div", { class: "hint", text: t("Tutti sono amministratori: ognuno può invitare, scollegare un PC o far uscire un collaboratore. Ogni azione resta nel registro del servizio.") }),
    list,
    h("h3", { text: t("I tuoi PC") }),
    pcs,
    feedback,
  );
}

function invitesSection(): HTMLElement {
  const feedback = h("div", {});
  const made = h("div", {});
  const pending = h("div", { style: "display:flex;flex-direction:column;gap:6px" });
  const name = field(t("Nome del collaboratore (facoltativo)"));

  const loadPending = async () => {
    clear(pending);
    try {
      const got = await Bridge.easymemoryInvites();
      const list: EasymemoryInvite[] = Array.isArray(got) ? got : got?.inviti ?? [];
      for (const i of list) {
        const cancel = h("button", { text: t("Annulla") });
        cancel.addEventListener("click", async () => {
          try {
            await Bridge.easymemoryInviteCancel(String(i.id ?? ""));
            await loadPending();
          } catch (err) {
            feedback.append(h("div", { class: "notice err", text: errText(err) }));
          }
        });
        const who = i.tipo === "pc" ? t("un altro tuo PC") : (i.nome || t("un collaboratore"));
        pending.append(h("div", { class: "row" },
          h("span", { style: "flex:1", text: t("Per {who}, scade {when}", { who, when: when(i.scade) }) }), cancel));
      }
    } catch {
      // The list is a convenience: without it the page still works.
    }
  };

  const make = async (kind: "persona" | "pc") => {
    clear(feedback);
    clear(made);
    try {
      const inv = await Bridge.easymemoryInvite(kind, kind === "persona" ? name.value : "");
      const code = String(inv.codice ?? "");
      made.append(h("div", { class: "notice ok" },
        h("div", { text: kind === "pc"
          ? t("Codice per l'altro tuo PC. Valido una volta, fino a {when}:", { when: when(inv.scade) })
          : t("Codice per il collaboratore. Valido una volta, fino a {when}:", { when: when(inv.scade) }) }),
        h("div", { class: "row" }, h("code", { style: "flex:1;user-select:all;word-break:break-all", text: code }), copyButton(code)),
        h("div", { class: "hint", text: t("Mandalo a voce o in un messaggio privato: chi lo ha entra nel gruppo.") })));
      await loadPending();
    } catch (err) {
      feedback.append(h("div", { class: "notice err", text: errText(err) }));
    }
  };
  const person = h("button", { text: t("Invita un collaboratore") });
  person.addEventListener("click", () => void make("persona"));
  const pc = h("button", { text: t("Collega un altro mio PC") });
  pc.addEventListener("click", () => void make("pc"));
  void loadPending();

  return h("section", {},
    h("h2", {}, h("span", { text: t("Inviti") })),
    h("div", { class: "row" }, name, person),
    h("div", { class: "row" }, h("span", { class: "hint", style: "flex:1", text: t("Per il portatile o un altro PC tuo: la stessa memoria personale, sincronizzata.") }), pc),
    made,
    pending,
    feedback,
  );
}

// ── Shared memory ─────────────────────────────────────────────────────────────

function entriesSection(onNotes?: (n: number) => void): HTMLElement {
  const feedback = h("div", {});
  const mine = h("div", { style: "display:flex;flex-direction:column;gap:6px" });
  const notes = h("div", { style: "display:flex;flex-direction:column;gap:6px" });
  const others = h("div", { style: "display:flex;flex-direction:column;gap:6px" });
  const fail = (err: unknown) => feedback.append(h("div", { class: "notice err", text: errText(err) }));

  const load = async () => {
    clear(mine);
    clear(notes);
    clear(others);
    const got = await Bridge.easymemoryShared();
    let received: EasymemoryNote[] = [];
    try {
      const n = await Bridge.easymemoryNotes();
      received = Array.isArray(n) ? n : n?.note ?? [];
    } catch {
      // Notes are read again at the next visit.
    }
    for (const m of got?.mine ?? []) {
      mine.append(h("div", { class: "row" },
        h("span", { style: "flex:1", text: `${m.tipo === "nota" ? t("Nota") : t("Pagina")} · ${m.titolo}` }),
        confirmed(t("Smetti di condividere"), t("Sparisce per i collaboratori; le versioni vecchie restano sul server finché scadono."), t("Sì, smetti"),
          async () => { await Bridge.easymemoryUnshare(m.id); await load(); }, feedback)));
    }
    if (!mine.childElementCount) mine.append(h("div", { class: "hint", text: t("Ancora niente: nella finestra della memoria scegli una pagina o una nota e premi «Condividi…».") }));
    for (const n of received) {
      const entry = got?.mine.find((m) => m.id === n.voce);
      const merge = h("button", { text: t("Unisci") }) as HTMLButtonElement;
      const drop = h("button", { text: t("Scarta") }) as HTMLButtonElement;
      const done = async (yes: boolean) => {
        merge.disabled = drop.disabled = true;
        try {
          await Bridge.easymemoryNoteDone(n.id, n.voce, n.testo, yes);
          await load();
        } catch (err) {
          fail(err);
          merge.disabled = drop.disabled = false;
        }
      };
      merge.addEventListener("click", () => void done(true));
      drop.addEventListener("click", () => void done(false));
      notes.append(h("div", { class: "row", style: "align-items:flex-start" },
        h("div", { style: "flex:1;display:flex;flex-direction:column;gap:2px" },
          h("span", { text: n.testo }),
          h("span", { class: "hint", text: t("{who} su «{entry}», {when}", { who: n.da?.nome ?? "", entry: entry?.titolo ?? n.voce, when: when(n.creata) }) })),
        ...(entry ? [merge] : []), drop));
    }
    onNotes?.(received.length);
    if (!notes.childElementCount) notes.append(h("div", { class: "hint", text: t("Nessuna nota dai collaboratori.") }));
    for (const e of got?.others ?? []) {
      const write = h("button", { text: t("Lascia una nota") });
      const box = h("div", {});
      write.addEventListener("click", () => {
        clear(box);
        const text = field(t("Cosa aggiungere o correggere"));
        const send = h("button", { class: "primary", text: t("Invia all'autore") }) as HTMLButtonElement;
        send.addEventListener("click", async () => {
          if (!text.value.trim()) return;
          send.disabled = true;
          try {
            await Bridge.easymemoryNoteSend(e.id, text.value);
            clear(box);
            box.append(h("div", { class: "hint", text: t("Mandata: l'autore la unisce con un clic.") }));
          } catch (err) {
            fail(err);
            send.disabled = false;
          }
        });
        box.append(h("div", { class: "row" }, text, send));
      });
      others.append(h("div", { style: "display:flex;flex-direction:column;gap:4px" },
        h("div", { class: "row" },
          h("span", { style: "flex:1", text: `${e.titolo} · ${e.autore?.name ?? ""}${e.autore_uscito ? ` (${t("autore uscito")})` : ""}` }),
          write,
          confirmed(t("Togli"), t("La togli per tutti, come amministratore: resta nel registro."), t("Sì, togli"),
            async () => { await Bridge.easymemoryUnshare(e.id, true); await load(); }, feedback)),
        box));
    }
    if (!others.childElementCount) others.append(h("div", { class: "hint", text: t("I collaboratori non hanno ancora condiviso niente.") }));
  };
  void load();
  void onEvent("easymemory-note", () => { if (notes.isConnected) void load(); });

  return h("section", {},
    h("h2", {}, h("span", { text: t("Memoria condivisa") })),
    h("div", { class: "hint", text: t("Si condivide voce per voce dalla finestra della memoria. Le voci restano collegate: quando la pagina cambia qui, si aggiornano da sole. Quelle dei collaboratori stanno in una copia a parte, in sola lettura, e la chat le cerca dopo la tua memoria.") }),
    h("h3", { text: t("Cosa condividi") }), mine,
    h("h3", { text: t("Note dei collaboratori sulle tue voci") }), notes,
    h("h3", { text: t("Dai collaboratori") }), others,
    feedback,
  );
}

// ── Page ──────────────────────────────────────────────────────────────────────

let listening = false;
/** Redraws the page on screen, if it is. */
let redrawShown: (() => void) | null = null;

/** The page's sections; `host` is redrawn when the link changes. */
export function shareSections(): HTMLElement[] {
  const host = h("div", { style: "display:contents" });
  const draw = async () => {
    const info = await Bridge.easymemoryInfo();
    clear(host);
    if (!info) {
      host.append(h("section", {}, h("div", { class: "hint", text: t("Disponibile nell'app installata.") })));
      return;
    }
    if (!info.token) {
      host.append(linkSection(info, () => void draw()));
      return;
    }
    const redraw = () => void draw();
    let memoryTab: HTMLElement | null = null;
    // The notes from the collaborators waiting on this person's entries, on the tab.
    const badge = (n: number) => {
      if (!memoryTab) return;
      memoryTab.querySelector(".subtab-badge")?.remove();
      if (n > 0) memoryTab.append(h("span", { class: "subtab-badge", text: String(n) }));
    };
    const parts = createSubtabs("condivisione", [
      { id: "memoria", label: t("Memoria"), content: () => [entriesSection(badge)] },
      { id: "file", label: t("File"), content: () => [filesSection(info)] },
      { id: "integrazioni", label: t("Integrazioni"), content: () => [sharedIntegrationsSection()] },
      { id: "catalogo", label: t("Catalogo"), content: () => [catalogSection()] },
      { id: "gruppo", label: t("Gruppo"), content: () => [peopleSection(info, redraw), invitesSection()] },
    ], "memoria");
    memoryTab = parts[0]?.querySelector<HTMLElement>(".subtab") ?? null;
    host.append(statusSection(info, redraw), ...parts);
  };
  if (!listening) {
    listening = true;
    let last = "";
    void onEvent<EasymemoryInfo>("easymemory", (info) => {
      // Only a change of link or group redraws: the page keeps what is being typed.
      const key = JSON.stringify([info.token, info.connected, info.error, info.group, info.people, info.myLinks]);
      if (key === last) return;
      last = key;
      redrawShown?.();
    });
  }
  redrawShown = () => { if (host.isConnected) void draw(); };
  void draw();
  return [host];
}
