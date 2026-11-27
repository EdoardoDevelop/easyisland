// «Condividi» in the memory window's panel: a page or a note of this PC's
// memory into the group's shared memory (easymemory_condivisa.rs). A preview
// first, with the lines that look like passwords or keys already out; only
// the click sends it. Shown only while this PC is linked to easymemory.

import { Bridge, onEvent, type EasymemoryPreview } from "../core/bridge";
import { t } from "../core/i18n";
import { h, clear } from "../views/dom";

let linked = false;
const check = () => void Bridge.easymemoryInfo().then((i) => { linked = !!i?.token; }).catch(() => {});
check();
void onEvent("easymemory", check);

const errText = (err: unknown) => String(err).replace(/^Error:\s*/, "");

/** The «Condividi…» button and the preview it opens below the panel's buttons; null when not linked. */
export function shareButton(kind: "pagina" | "nota", key: string, into: HTMLElement): HTMLButtonElement | null {
  if (!linked) return null;
  const b = h("button", { text: t("Condividi…"), title: t("Nella memoria condivisa del gruppo (easymemory)") }) as HTMLButtonElement;
  b.addEventListener("click", async () => {
    clear(into);
    try {
      into.append(previewBox(await Bridge.easymemorySharePreview(kind, key), kind, key, into));
    } catch (err) {
      into.append(h("div", { class: "mem-note", text: errText(err) }));
    }
  });
  return b;
}

function previewBox(p: EasymemoryPreview, kind: "pagina" | "nota", key: string, into: HTMLElement): HTMLElement {
  const said = h("div", { class: "mem-note" });
  const box = h("div", { class: "mem-share" },
    h("h3", { text: p.condivisa ? t("Già condivisa: si aggiorna da sola quando cambia") : t("Cosa vedranno i colleghi") }),
    h("div", { class: "mem-note", text: p.tolte.length
      ? t("Tolte {n} righe che sembrano password o chiavi (righe {list}): restano solo su questo PC.", { n: p.tolte.length, list: p.tolte.join(", ") })
      : t("Nessuna riga che sembri una password o una chiave.") }),
    h("pre", { class: "mem-share-text", text: p.testo }),
  );
  const row = h("div", { class: "mem-row" });
  const go = h("button", { class: "primary", text: p.condivisa ? t("Aggiorna ora") : t("Condividi") }) as HTMLButtonElement;
  go.addEventListener("click", async () => {
    go.disabled = true;
    try {
      const done = await Bridge.easymemoryShare(kind, key);
      clear(into);
      into.append(h("div", { class: "mem-note", text: t("Condivisa con il gruppo: «{title}».", { title: done.titolo }) }));
    } catch (err) {
      said.textContent = errText(err);
      go.disabled = false;
    }
  });
  row.append(go);
  if (p.condivisa) {
    const stop = h("button", { text: t("Smetti di condividere") }) as HTMLButtonElement;
    stop.addEventListener("click", async () => {
      stop.disabled = true;
      try {
        await Bridge.easymemoryUnshare(p.id);
        clear(into);
        into.append(h("div", { class: "mem-note", text: t("Non è più condivisa. Le versioni vecchie restano sul server finché scadono.") }));
      } catch (err) {
        said.textContent = errText(err);
        stop.disabled = false;
      }
    });
    row.append(stop);
  }
  const no = h("button", { text: t("Annulla") });
  no.addEventListener("click", () => clear(into));
  row.append(no);
  box.append(row, said);
  return box;
}
