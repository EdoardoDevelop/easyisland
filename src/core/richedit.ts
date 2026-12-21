// A small editor for formatted text (Zammad's replies, the email signature): a bar
// and a contenteditable. It stays the same element through the redraws of who uses
// it, and what is pasted is cleaned as the email will be (mailhtml.ts).

import "./richedit.css";
import { h, svg } from "../views/dom";
import { t } from "./i18n";
import { blankMail, cleanMail } from "./mailhtml";

const RI = {
  ul: "M9 6.5h11M9 12h11M9 17.5h11M4.5 6.5h.1M4.5 12h.1M4.5 17.5h.1",
  ol: "M10 6.5h10M10 12h10M10 17.5h10M4 5l1.5-.8v4.6M4 14.3c.3-1.3 2.6-1.3 2.6.2 0 1-2.6 2-2.6 3h2.7",
  link: "M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1",
  image: "M4 5.5h16v13H4zM4 16l5-5 4 4 2.5-2.5L20 17M15.5 9.2v.1",
  clear: "M6 5h12M12 5l-2 14M4 4l16 16",
};

/** Readable on the white paper of an email. */
const COLORS: [string, () => string][] = [
  ["#c0392b", () => t("Rosso")], ["#c2570c", () => t("Arancione")], ["#8a6d00", () => t("Ocra")], ["#1e7e34", () => t("Verde")],
  ["#1f5fbf", () => t("Blu")], ["#6f42c1", () => t("Viola")], ["#6b7280", () => t("Grigio")],
];

export interface RichEdit {
  el: HTMLElement;
  /** The editable box. */
  box: HTMLElement;
  html(): string;
  set(html: string): void;
  /** At the end of what is written. */
  append(html: string): void;
  focus(): void;
  /** The caret, to put back after the element was moved: call the result. */
  hold(): (() => void) | null;
}

export interface RichOpts {
  key?: string;
  label: string;
  placeholder?: string;
  /** Email colours and sizes in the bar too. */
  colors?: boolean;
  /** «Immagine» in the bar (a signature's logo); pasted pictures go in anyway. */
  images?: boolean;
  /** The biggest side of a picture put in, px. */
  maxImage?: number;
  onInput: (html: string) => void;
  /** Something could not go in (a picture from the internet, a file that is no picture). */
  onLost?: (message: string) => void;
}

/** A picture as PNG or JPEG in a data: address, at most `max` px on the longer side: the two kinds Zammad sends. */
export function mailPicture(file: Blob, max: number): Promise<{ src: string; width: number }> {
  return new Promise((resolve, reject) => {
    const url = URL.createObjectURL(file);
    const img = new Image();
    const bad = () => { URL.revokeObjectURL(url); reject(new Error(t("Immagine non valida"))); };
    img.onerror = bad;
    img.onload = () => {
      const s = Math.min(1, max / Math.max(img.naturalWidth, img.naturalHeight, 1));
      const c = document.createElement("canvas");
      c.width = Math.max(1, Math.round((img.naturalWidth || max) * s));
      c.height = Math.max(1, Math.round((img.naturalHeight || max) * s));
      const ctx = c.getContext("2d");
      if (!ctx) return bad();
      ctx.imageSmoothingQuality = "high";
      ctx.drawImage(img, 0, 0, c.width, c.height);
      URL.revokeObjectURL(url);
      const png = c.toDataURL("image/png");
      // A photo weighs several times less as JPEG; a logo stays PNG with its transparency.
      const src = png.length > 400_000 ? c.toDataURL("image/jpeg", 0.85) : png;
      resolve({ src, width: c.width });
    };
    img.src = url;
  });
}

export function richEdit(start: string, o: RichOpts): RichEdit {
  const doc = () => box.ownerDocument;
  const box = h("div", {
    class: "re-box", contenteditable: "true", spellcheck: "true", role: "textbox", "aria-multiline": "true", "aria-label": o.label,
    "data-placeholder": o.placeholder ?? "", ...(o.key ? { "data-k": o.key } : {}),
  });
  const changed = () => {
    box.classList.toggle("empty", blankMail(box.innerHTML) && !box.querySelector("li, table"));
    syncBar();
    o.onInput(box.innerHTML);
  };
  const run = (cmd: string, value?: string, css = false) => {
    if (doc().activeElement !== box) box.focus();
    doc().execCommand("styleWithCSS", false, String(css));
    doc().execCommand(cmd, false, value);
    changed();
  };

  const states: [HTMLElement, string][] = [];
  const tool = (cls: string, title: string, content: Node | string, fn: () => void, state?: string) => {
    const b = h("button", { class: `re-btn ${cls}`, type: "button", title, "aria-label": title }, content);
    // The selection stays in the text.
    b.addEventListener("mousedown", (e) => e.preventDefault());
    b.addEventListener("click", (e) => { e.stopPropagation(); fn(); });
    if (state) states.push([b, state]);
    return b;
  };
  const syncBar = () => {
    if (doc().activeElement !== box) return;
    for (const [b, cmd] of states) b.classList.toggle("on", doc().queryCommandState(cmd));
  };

  // One line under the bar at a time: the colours or the address of a link.
  const more = h("div", { class: "re-more" });
  let open = "";
  const show = (what: string, ...kids: Node[]) => {
    open = open === what ? "" : what;
    more.replaceChildren(...(open ? kids : []));
    more.classList.toggle("on", !!open);
  };
  const shut = () => { open = ""; more.replaceChildren(); more.classList.remove("on"); };

  const colors = () => show("colors", ...COLORS.map(([c, name]) => {
    const b = tool("re-swatch", name(), "", () => { run("foreColor", c, true); shut(); });
    b.style.setProperty("--c", c);
    return b;
  }));
  const link = () => {
    const back = hold();
    const near = (doc().getSelection()?.anchorNode?.parentElement ?? null)?.closest("a");
    const input = h("input", { class: "re-link", type: "text", spellcheck: "false", placeholder: "https://…", "aria-label": t("Indirizzo del collegamento") });
    input.value = near && box.contains(near) ? near.getAttribute("href") ?? "" : "";
    const put = () => {
      let v = input.value.trim();
      shut();
      back?.();
      box.focus();
      if (!v) { run("unlink"); return; }
      if (!/^(https?:|mailto:|tel:)/i.test(v)) v = /^[^\s/]+@[^\s/]+$/.test(v) ? `mailto:${v}` : `https://${v}`;
      const sel = doc().getSelection();
      if (sel?.isCollapsed && !near) {
        const a = document.createElement("a");
        a.href = v;
        a.textContent = v.replace(/^(mailto:|tel:)/i, "");
        run("insertHTML", a.outerHTML);
      } else {
        if (sel?.isCollapsed && near) sel.selectAllChildren(near);
        run("createLink", v);
      }
    };
    input.addEventListener("keydown", (e) => {
      e.stopPropagation();
      if (e.key === "Enter") { e.preventDefault(); put(); }
      if (e.key === "Escape") { e.preventDefault(); shut(); box.focus(); back?.(); }
    });
    show("link", input, tool("re-ok", t("Metti il collegamento"), "OK", put));
    if (open) input.focus();
  };
  const addPicture = async (file: Blob) => {
    try {
      const { src, width } = await mailPicture(file, o.maxImage ?? 1400);
      run("insertHTML", `<img src="${src}" width="${Math.min(width, o.maxImage ?? 640)}" alt="">`);
    } catch (e) {
      o.onLost?.(String(e).replace(/^Error:\s*/, ""));
    }
  };
  const picker = h("input", { type: "file", accept: "image/*", hidden: true });
  picker.addEventListener("change", () => {
    const f = picker.files?.[0];
    picker.value = "";
    if (f) { box.focus(); void addPicture(f); }
  });

  const gap = () => h("i", { class: "re-gap" });
  const bar = h("div", { class: "re-bar", role: "toolbar", "aria-label": t("Formato del testo") },
    tool("b", t("Grassetto (Ctrl+B)"), "B", () => run("bold"), "bold"),
    tool("i", t("Corsivo (Ctrl+I)"), "I", () => run("italic"), "italic"),
    tool("u", t("Sottolineato (Ctrl+U)"), "U", () => run("underline"), "underline"),
    tool("s", t("Barrato"), "S", () => run("strikeThrough"), "strikeThrough"),
    gap(),
    o.colors ? tool("small", t("Più piccolo"), "A−", () => run("fontSize", "2")) : null,
    o.colors ? tool("big", t("Più grande"), "A+", () => run("fontSize", "5")) : null,
    o.colors ? tool("color", t("Colore del testo"), h("span", { text: "A" }), colors) : null,
    o.colors ? gap() : null,
    tool("", t("Elenco puntato"), svg(RI.ul, 14, { stroke: 1.9 }), () => run("insertUnorderedList"), "insertUnorderedList"),
    tool("", t("Elenco numerato"), svg(RI.ol, 14, { stroke: 1.7 }), () => run("insertOrderedList"), "insertOrderedList"),
    tool("", t("Collegamento"), svg(RI.link, 14, { stroke: 1.8 }), link),
    o.images ? tool("", t("Immagine dal PC"), svg(RI.image, 14, { stroke: 1.7 }), () => picker.click()) : null,
    tool("", t("Togli il formato"), svg(RI.clear, 14, { stroke: 1.8 }), () => { run("removeFormat"); run("unlink"); }),
    picker);

  box.addEventListener("input", changed);
  box.addEventListener("keyup", syncBar);
  box.addEventListener("mouseup", syncBar);
  box.addEventListener("paste", (e) => {
    e.stopPropagation();
    const data = e.clipboardData;
    if (!data) return;
    e.preventDefault();
    const html = data.getData("text/html");
    const text = data.getData("text/plain");
    const picture = [...data.files].find((f) => f.type.startsWith("image/"));
    // A screenshot; a copied picture of a page also has its HTML, with an address nobody could open.
    if (picture && (!html || blankMail(cleanMail(html).html))) { void addPicture(picture); return; }
    if (html) {
      const c = cleanMail(html);
      if (c.lost) o.onLost?.(t("Le immagini collegate a un sito o a un file non partono con l'email: aggiungile dal PC."));
      run("insertHTML", c.html);
    } else if (text) {
      run("insertText", text);
    }
  });
  // Links are written here, not followed.
  box.addEventListener("click", (e) => { if ((e.target as HTMLElement).closest("a")) e.preventDefault(); });
  box.addEventListener("drop", (e) => { if (e.dataTransfer?.files.length) { e.preventDefault(); const f = [...e.dataTransfer.files].find((x) => x.type.startsWith("image/")); if (f) void addPicture(f); } });

  const hold = () => {
    const sel = doc().getSelection();
    if (!sel?.anchorNode || !sel.focusNode || !box.contains(sel.anchorNode) || !box.contains(sel.focusNode)) return null;
    const [a, ao, f, fo] = [sel.anchorNode, sel.anchorOffset, sel.focusNode, sel.focusOffset] as const;
    return () => { try { doc().getSelection()?.setBaseAndExtent(a, ao, f, fo); } catch { /* the text changed meanwhile */ } };
  };
  const set = (html: string) => {
    box.innerHTML = cleanMail(html).html;
    box.classList.toggle("empty", blankMail(box.innerHTML));
  };
  set(start);
  return {
    el: h("div", { class: "re" }, bar, more, box),
    box,
    html: () => box.innerHTML,
    set,
    append(html) {
      set(blankMail(box.innerHTML) ? html : `${box.innerHTML}<br><br>${html}`);
      o.onInput(box.innerHTML);
    },
    focus() {
      box.focus();
      const sel = doc().getSelection();
      sel?.selectAllChildren(box);
      sel?.collapseToEnd();
    },
    hold,
  };
}
