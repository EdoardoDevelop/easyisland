// Impostazioni → Condivisione → File: the files sent to and by this person
// through easymemory (src-tauri/src/easymemory_file.rs, server `src/file.rs`).
// Received: in the Vassoio already, or «Scarica» for a big one not taken yet.
// Sent: who has it, «Elimina per tutti». «Invia un file…» picks files of the
// PC and the people (views/file-send.ts). The space used of the group's.

import { Bridge, onEvent, type EasymemoryFile, type EasymemoryInfo } from "../core/bridge";
import { t, locale } from "../core/i18n";
import { h, clear } from "../views/dom";
import { sendBox } from "../views/file-send";

const errText = (err: unknown) => String(err).replace(/^Error:\s*/, "");

const mb = (n: number) => (n >= 1048576 ? `${(n / 1048576).toLocaleString(locale(), { maximumFractionDigits: 1 })} MB` : `${Math.max(1, Math.round(n / 1024))} KB`);
const day = (iso: string) => {
  const d = new Date(iso);
  return Number.isNaN(d.getTime()) ? iso : d.toLocaleDateString(locale(), { day: "numeric", month: "short" });
};

let listening = false;
let redraw: (() => void) | null = null;

export function filesSection(info: EasymemoryInfo): HTMLElement {
  const feedback = h("div", {});
  const moving = h("div", { class: "hint" });
  const received = h("div", { style: "display:flex;flex-direction:column;gap:6px" });
  const sent = h("div", { style: "display:flex;flex-direction:column;gap:6px" });
  const space = h("div", { class: "hint" });
  const sendHost = h("div", {});
  const pick = h("button", { class: "primary", text: t("Invia un file…") }) as HTMLButtonElement;
  pick.addEventListener("click", async () => {
    clear(feedback);
    let paths: string[] = [];
    try {
      paths = (await Bridge.easymemoryFilePick()) ?? [];
    } catch (err) {
      feedback.append(h("div", { class: "notice err", text: errText(err) }));
      return;
    }
    if (!paths.length) return;
    clear(sendHost);
    const names = paths.map((p) => p.split(/[\\/]/).pop() ?? p).join(", ");
    sendHost.append(h("div", { class: "hint", text: names }), sendBox(info, () => paths, "primary", () => clear(sendHost)));
  });

  const load = async () => {
    clear(feedback);
    let got;
    try {
      got = await Bridge.easymemoryFiles();
    } catch (err) {
      clear(received);
      clear(sent);
      feedback.append(h("div", { class: "notice err", text: errText(err) }));
      return;
    }
    clear(received);
    clear(sent);
    const files = got?.file ?? [];
    space.textContent = got
      ? t("Il gruppo usa {used} su {max}; al massimo {file} per file, ogni file resta {days} giorni.", { used: mb(got.usati), max: mb(got.limite_gruppo), file: mb(got.limite_file), days: got.giorni })
      : "";
    const mine = (f: EasymemoryFile) => f.da.id === info.person.id;
    for (const f of files.filter((x) => !mine(x))) received.append(row(f, false));
    for (const f of files.filter(mine)) sent.append(row(f, true));
    if (!received.childElementCount) received.append(h("div", { class: "hint", text: t("Nessun file ricevuto.") }));
    if (!sent.childElementCount) sent.append(h("div", { class: "hint", text: t("Nessun file inviato. Anche dal Vassoio: «⋯» → «Invia a un collaboratore…».") }));
  };

  const row = (f: EasymemoryFile, isMine: boolean) => {
    const to = f.a.map((x) => (x.id === "*" ? t("tutto il gruppo") : x.id === info.person.id ? t("i miei PC") : x.nome)).join(", ");
    const taken = f.presi.map((p) => `${p.persona} (${p.pc})`).join(", ");
    const meta = isMine
      ? t("a {to} · {size} · scade il {date}", { to, size: mb(f.dimensione), date: day(f.scade) }) + (taken ? ` · ${t("scaricato da {who}", { who: taken })}` : ` · ${t("non ancora scaricato")}`)
      : t("da {who} · {size} · scade il {date}", { who: f.da.nome, size: mb(f.dimensione), date: day(f.scade) });
    const tools = h("span", { style: "display:inline-flex;gap:6px;flex:0 0 auto" });
    if (!isMine && !f.preso_qui) {
      const get = h("button", { text: t("Scarica") }) as HTMLButtonElement;
      get.addEventListener("click", async () => {
        get.disabled = true;
        try {
          await Bridge.easymemoryFileTake(f.id);
          await load();
        } catch (err) {
          get.disabled = false;
          feedback.append(h("div", { class: "notice err", text: errText(err) }));
        }
      });
      tools.append(get);
    } else if (!isMine) {
      tools.append(h("span", { class: "hint", text: t("nel Vassoio") }));
    }
    if (isMine) {
      const del = h("button", { class: "danger", text: t("Elimina per tutti") }) as HTMLButtonElement;
      del.addEventListener("click", async () => {
        if (!del.classList.contains("confirm")) {
          del.classList.add("confirm");
          del.textContent = t("Sicuro? Chi l'ha già scaricato lo tiene");
          return;
        }
        try {
          await Bridge.easymemoryFileRemove(f.id);
          await load();
        } catch (err) {
          feedback.append(h("div", { class: "notice err", text: errText(err) }));
        }
      });
      tools.append(del);
    }
    return h("div", { class: "row", title: f.nota || "" },
      h("div", { style: "flex:1 1 auto;min-width:0;display:flex;flex-direction:column" },
        h("b", { text: f.nome, style: "overflow:hidden;text-overflow:ellipsis;white-space:nowrap" }),
        h("span", { class: "hint", text: f.nota ? `«${f.nota}» · ${meta}` : meta })),
      tools);
  };

  if (!listening) {
    listening = true;
    // A file sent, taken or removed; and how a send or a download is going.
    void onEvent<{ key?: string; name?: string; done?: number; total?: number; state: string; error?: string }>("easymemory-file", (e) => {
      if (e.state === "invio" || e.state === "ricezione" || e.state === "prepara") {
        const pct = e.total ? Math.floor(((e.done ?? 0) / e.total) * 100) : 0;
        moving.textContent = e.state === "prepara" ? t("Preparo «{name}»…", { name: e.name ?? "" })
          : e.state === "invio" ? t("Invio «{name}»: {pct}%", { name: e.name ?? "", pct }) : t("Ricevo «{name}»: {pct}%", { name: e.name ?? "", pct });
        return;
      }
      moving.textContent = e.state === "errore" ? t("«{name}»: {err}", { name: e.name ?? "", err: e.error ?? "" }) : "";
      redraw?.();
    });
  }
  redraw = () => { if (received.isConnected) void load(); };
  void load();

  return h("section", {},
    h("h2", {}, h("span", { text: t("File") })),
    h("div", { class: "hint", text: t("File ai collaboratori: arrivano nel loro Vassoio, fissati, anche se il PC era spento. Passano dal servizio del gruppo, non cifrati da un capo all'altro: chi gestisce il server li può leggere.") }),
    h("div", { class: "row" }, pick, h("span", { class: "spacer" }), space),
    sendHost, moving,
    h("h3", { text: t("Ricevuti") }), received,
    h("h3", { text: t("Inviati") }), sent,
    feedback);
}
