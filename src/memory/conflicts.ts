// Two versions of a file in the memory window: the sync between a person's PCs
// (easymemory_personale.rs) could not merge them, so the other PC's sits beside
// this one as «<nome> (da <pc>).md». Here the user picks which to keep, or
// merges them (the other's lines this one lacks go at the end).

import { Bridge } from "../core/bridge";
import { t } from "../core/i18n";
import { h } from "../views/dom";
import type { MemConflict } from "./data";

/** «pagine/rossi.md» → «rossi». */
export function conflictName(c: MemConflict): string {
  return c.original.split("/").pop()!.replace(/\.md$/, "");
}

/** The choice for one file: buttons, then `done` (the window reloads) or the error. */
export function conflictBox(c: MemConflict, done: () => void, fail: (e: unknown) => void, open?: (id: string) => void): HTMLElement {
  const choose = (keep: "questa" | "quella" | "unisci") => async () => {
    for (const b of buttons) b.disabled = true;
    try {
      await Bridge.memoryConflictResolve(c.file, keep);
      done();
    } catch (err) {
      fail(err);
      for (const b of buttons) b.disabled = false;
    }
  };
  const mine = h("button", { text: t("Tieni questa"), title: t("Resta la versione di questo PC; quella di {pc} va via", { pc: c.pc }) }) as HTMLButtonElement;
  const theirs = h("button", { text: t("Tieni quella di {pc}", { pc: c.pc }), title: t("La versione di {pc} prende il posto di questa", { pc: c.pc }) }) as HTMLButtonElement;
  const both = h("button", { text: t("Unisci"), title: t("Alla versione di questo PC si aggiungono in fondo le righe di {pc} che mancano", { pc: c.pc }) }) as HTMLButtonElement;
  mine.addEventListener("click", choose("questa"));
  theirs.addEventListener("click", choose("quella"));
  both.addEventListener("click", choose("unisci"));
  const buttons = [mine, theirs, both];
  const row = h("div", { class: "mem-row" }, ...buttons);
  if (open && c.node) {
    const look = h("button", { text: t("Guarda l'altra versione") }) as HTMLButtonElement;
    look.addEventListener("click", () => open(c.node));
    row.append(look);
  }
  return h("div", { class: "mem-conflict" },
    h("b", { text: t("«{name}»: due versioni", { name: conflictName(c) }) }),
    h("div", { class: "mem-note", text: t("Questo PC e {pc} l'hanno cambiata negli stessi punti. La versione di {pc} è in «{file}».", { pc: c.pc, file: c.file }) }),
    row);
}
