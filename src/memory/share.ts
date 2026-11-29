// «Condividi» in the memory window's panel and in the chat: a page or a note
// of this PC's memory into the group's shared memory (easymemory_condivisa.rs),
// through the share window (src/share-window/): nothing goes before its
// «Conferma». Shown only while this PC is linked to easymemory.

import { Bridge, IS_TAURI, onEvent } from "../core/bridge";
import { t } from "../core/i18n";
import { h, clear } from "../views/dom";

let linked = false;
const check = () => void Bridge.easymemoryInfo().then((i) => { linked = !!i?.token; }).catch(() => {});
check();
void onEvent("easymemory", check);

const errText = (err: unknown) => String(err).replace(/^Error:\s*/, "");

/** A collaborator's entry (node «g:…»): «Lascia una nota» for its author. */
export function groupNoteBox(nodeId: string): HTMLElement {
  const box = h("div", { class: "mem-share" });
  // In the browser preview the node is its own entry, to see the box.
  void (IS_TAURI ? Bridge.memoryGroupEntry(nodeId) : Promise.resolve<[string, boolean]>([nodeId, false])).then((entry) => {
    if (!entry) return;
    const [id, left] = entry;
    if (left) {
      box.append(h("div", { class: "mem-note", text: t("L'autore è uscito dal gruppo: la voce resta, ma nessuno la aggiorna più.") }));
      return;
    }
    const text = h("input", { class: "mem-search", placeholder: t("Cosa aggiungere o correggere"), "aria-label": t("Nota per l'autore") }) as HTMLInputElement;
    const send = h("button", { text: t("Invia all'autore") }) as HTMLButtonElement;
    const said = h("div", { class: "mem-note" });
    send.addEventListener("click", async () => {
      if (!text.value.trim()) return;
      send.disabled = true;
      try {
        await Bridge.easymemoryNoteSend(id, text.value);
        text.value = "";
        said.textContent = t("Mandata: l'autore la unisce con un clic.");
      } catch (err) {
        said.textContent = errText(err);
      }
      send.disabled = false;
    });
    box.append(h("h3", { text: t("Lascia una nota") }), h("div", { class: "mem-note", text: t("La voce è di un collaboratore e si legge soltanto: la nota arriva a lui, che la unisce con un clic.") }), text, h("div", { class: "mem-row" }, send), said);
  });
  return box;
}

/**
 * The «Condividi…» button: the share window (src/share-window/), with the
 * summary, the linked pages and the texts to change before confirming. `into`
 * gets a line when the window cannot open. Null when not linked.
 */
export function shareButton(kind: "pagina" | "nota", key: string, into: HTMLElement, label?: string): HTMLButtonElement | null {
  if (!linked) return null;
  const b = h("button", { text: label ?? t("Condividi…"), title: t("Apre la finestra della condivisione: riepilogo, pagine collegate, modifica e conferma") }) as HTMLButtonElement;
  b.addEventListener("click", async () => {
    clear(into);
    if (!IS_TAURI) {
      window.open(`/condivisione.html?kind=${kind}&key=${encodeURIComponent(key)}`, "_blank", "width=760,height=720");
      return;
    }
    try {
      await Bridge.openShareWindow([[kind, key]]);
    } catch (err) {
      into.append(h("div", { class: "mem-note", text: errText(err) }));
    }
  });
  return b;
}
