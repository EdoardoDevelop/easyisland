// «Invia a…»: files of this PC to collaborators through easymemory
// (src-tauri/src/easymemory_file.rs). The same box in the Vassoio (upload.ts)
// and in Impostazioni → Condivisione → File: who (people, «I miei PC», the
// whole group), a note, «Invia». Sending goes on in the background; a notice
// says when it arrived.

import { Bridge, type EasymemoryInfo } from "../core/bridge";
import { t } from "../core/i18n";
import { h } from "./dom";

const errText = (err: unknown) => String(err).replace(/^Error:\s*/, "");

/** The box for `paths`; `primary`: the class of the main button where it shows; `done` closes it. */
export function sendBox(info: EasymemoryInfo, paths: () => string[] | Promise<string[]>, primary: string, done: () => void): HTMLElement {
  const others = (info.people ?? []).filter((p) => !p.left && p.id !== info.person.id);
  const picked = new Set<string>();
  const feedback = h("div", { style: "font-size:12px" });
  const send = h("button", { class: primary, text: t("Invia"), disabled: "" }) as HTMLButtonElement;
  const chips = h("div", { style: "display:flex;flex-wrap:wrap;gap:6px" });
  const chip = (id: string, label: string, title = "") => {
    // The look of the place's own secondary buttons (island: «btn secondary»).
    const b = h("button", { class: `${primary.replace("primary", "secondary")} em-chip`, text: label, title, "aria-pressed": "false",
      style: "border-radius:999px;padding:3px 10px;font-size:12px" }) as HTMLButtonElement;
    b.addEventListener("click", () => {
      // The whole group stands alone; picking people takes it away.
      if (id === "*") picked.clear();
      else picked.delete("*");
      if (picked.has(id)) picked.delete(id);
      else picked.add(id);
      for (const c of Array.from(chips.children) as HTMLButtonElement[]) {
        const on = picked.has(c.dataset.id ?? "");
        c.setAttribute("aria-pressed", on ? "true" : "false");
        c.style.outline = on ? "2px solid var(--accent, #38bdf8)" : "";
        c.style.outlineOffset = on ? "1px" : "";
        c.style.fontWeight = on ? "600" : "";
      }
      send.disabled = picked.size === 0;
    });
    b.dataset.id = id;
    return b;
  };
  for (const p of others) chips.append(chip(p.id, p.name));
  chips.append(chip(info.person.id, t("I miei PC"), t("Gli altri PC dove usi EasyIsland")));
  if (others.length > 1) chips.append(chip("*", t("Tutto il gruppo")));
  const note = h("input", { type: "text", placeholder: t("Nota per chi lo riceve (facoltativa)"), maxlength: "300",
    style: "width:100%;box-sizing:border-box" }) as HTMLInputElement;
  const cancel = h("button", { class: primary.replace("primary", "secondary"), text: t("Annulla") }) as HTMLButtonElement;
  cancel.addEventListener("click", done);
  send.addEventListener("click", async () => {
    send.disabled = true;
    feedback.textContent = "";
    try {
      const list = await paths();
      if (!list.length) {
        send.disabled = false;
        return;
      }
      await Bridge.easymemoryFileSend(list, [...picked], note.value.trim());
      done();
    } catch (err) {
      feedback.textContent = errText(err);
      send.disabled = false;
    }
  });
  return h("div", { class: "em-send", style: "display:flex;flex-direction:column;gap:8px;padding:8px 0" },
    h("div", { style: "font-size:12px;opacity:.75", text: t("A chi? Lo ricevono nel Vassoio di EasyIsland, fissato. Resta sul servizio del gruppo 14 giorni.") }),
    chips, note,
    h("div", { style: "display:flex;gap:8px;justify-content:flex-end" }, cancel, send),
    feedback);
}
