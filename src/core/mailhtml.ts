// The HTML of the emails sent through Zammad. Zammad cleans every message by its
// own list and drops the rest without a word (config/initializers/html_sanitizer.rb):
// no font names, sizes only on tables and cells, no pictures from the internet, no pure
// black or white. Cleaned here by the same list, what the card shows is what leaves;
// it also makes a pasted or downloaded text safe to put in the page.

const DROP = new Set(["script", "style", "title", "meta", "link", "head", "iframe", "object", "embed", "template", "noscript", "svg", "math",
  "form", "input", "button", "select", "textarea", "video", "audio", "canvas"]);
const KEEP = new Set(["a", "b", "strong", "i", "em", "u", "s", "strike", "del", "ins", "sub", "sup", "big", "small", "code", "pre", "tt",
  "span", "div", "p", "br", "hr", "ul", "ol", "li", "blockquote", "h1", "h2", "h3", "h4", "h5", "h6",
  "table", "thead", "tbody", "tfoot", "tr", "td", "th", "caption", "colgroup", "col", "img"]);
const CELL = /^(background(-color)?|color|font-size|vertical-align|text-align|width|border(-(top|right|bottom|left))?(-(width|color|style))?|border-(collapse|spacing)|(margin|padding)(-(top|right|bottom|left))?)$/;
const STYLES: Record<string, RegExp> = {
  span: /^(color|background-color)$/, div: /^color$/, table: CELL, tr: CELL, td: CELL, th: CELL,
  img: /^(width|height|max-width|max-height)$/, col: /^width$/,
};
const ATTRS: Record<string, string[]> = {
  a: ["href"], img: ["src", "alt", "width", "height"], table: ["align", "bgcolor", "border", "cellpadding", "cellspacing", "width"],
  td: ["align", "valign", "colspan", "rowspan", "width"], th: ["align", "valign", "colspan", "rowspan", "width"], col: ["span", "width"], ol: ["start"],
};
const PICTURE = /^data:image\/(png|jpe?g);base64,[a-z0-9+/=\s]+$/i;

/** Zammad drops pure black and white. Black is the text's own colour ("" = none); white one step away nobody tells apart. */
export function mailColor(value: string): string {
  const v = value.trim().toLowerCase().replace(/\s+/g, "");
  if (/^(black|#000|#000000|rgb\(0,0,0\))$/.test(v)) return "";
  if (/^(white|#fff|#ffffff|rgb\(255,255,255\))$/.test(v)) return "#fefefe";
  return value.trim();
}

/** A size as pixels, on the 14 of a usual text for the ones that follow it (em, %); NaN for the rest. */
function px(size: string): number {
  const m = /^([\d.]+)(px|pt|em|rem|%)$/.exec(size.trim().toLowerCase());
  return m ? Number(m[1]) * ({ px: 1, pt: 4 / 3, em: 14, rem: 14, "%": 0.14 }[m[2]] ?? 1) : NaN;
}

export interface Cleaned { html: string; /** Pictures Zammad would not send (addresses on the internet, files, formats other than PNG and JPEG). */ lost: number }

/** `html` with only what Zammad keeps; bold, italic, colours and sizes said another way are put in the way it keeps. */
export function cleanMail(html: string): Cleaned {
  // A document of its own: nothing in it loads or runs.
  const doc = new DOMParser().parseFromString(html, "text/html");
  const out = doc.createElement("div");
  let lost = 0;
  const wrap = (to: Node, tag: string): HTMLElement => to.appendChild(doc.createElement(tag));
  const walk = (from: Node, to: Node) => {
    for (const n of [...from.childNodes]) {
      if (n.nodeType === Node.TEXT_NODE) { to.appendChild(doc.createTextNode(n.textContent ?? "")); continue; }
      if (!(n.nodeType === Node.ELEMENT_NODE)) continue;
      const el = n as HTMLElement;
      const tag = el.localName;
      if (DROP.has(tag)) continue;
      // Hidden parts of a pasted mail (preview texts, Word's own notes).
      if (/display\s*:\s*none|mso-element\s*:\s*comment/i.test(el.getAttribute("style") ?? "")) continue;
      let into = to;
      // An address Zammad would not keep leaves plain words, not something that looks like a link.
      if (KEEP.has(tag) && !(tag === "a" && !/^(https?:|mailto:|tel:)/i.test(el.getAttribute("href")?.trim() ?? ""))) {
        if (tag === "img" && !PICTURE.test(el.getAttribute("src") ?? "")) { lost++; continue; }
        const made = doc.createElement(tag);
        for (const a of ATTRS[tag] ?? []) {
          const v = el.getAttribute(a);
          if (v == null || (a === "href" && !/^(https?:|mailto:|tel:)/i.test(v.trim()))) continue;
          made.setAttribute(a, v);
        }
        const css: string[] = [];
        for (const k of [...el.style]) {
          // Only plain values: nothing that could load something.
          const v = el.style.getPropertyValue(k);
          if (STYLES[tag]?.test(k) && v && !/url|image|expression|[\\@{}]/i.test(v)) {
            const w = /color/.test(k) ? mailColor(v) : v;
            if (w) css.push(`${k}:${w}`);
          }
        }
        if (css.length) made.setAttribute("style", css.join(";"));
        to.appendChild(made);
        into = made;
      }
      if (tag === "br" || tag === "hr" || tag === "img" || tag === "col") continue;
      const st = el.style;
      const cell = tag === "td" || tag === "th" || tag === "tr" || tag === "table";
      if (!cell && tag !== "h1" && tag !== "h2" && tag !== "h3") {
        if (/^(bold|bolder|[6-9]00)$/.test(st.fontWeight)) into = wrap(into, "b");
        if (/^(italic|oblique)/.test(st.fontStyle)) into = wrap(into, "i");
        if (/underline/.test(st.textDecoration || st.textDecorationLine) && tag !== "a") into = wrap(into, "u");
        if (/line-through/.test(st.textDecoration || st.textDecorationLine)) into = wrap(into, "s");
        const color = st.color || (tag === "font" ? el.getAttribute("color") ?? "" : "");
        if (mailColor(color) && !STYLES[tag]?.test("color") && !/[\\@{}(;]/.test(color.replace(/rgba?\(/, ""))) {
          const s = wrap(into, "span");
          s.setAttribute("style", `color:${mailColor(color)}`);
          into = s;
        }
        // Zammad has no size in a line of text: bigger and smaller are the two steps it keeps.
        const step = tag === "font" && el.getAttribute("size") ? Number(el.getAttribute("size")) - 3 : px(st.fontSize) >= 16.7 ? 1 : px(st.fontSize) <= 11.5 ? -1 : 0;
        if (step && !(into as HTMLElement).closest("big, small")) into = wrap(into, step > 0 ? "big" : "small");
      }
      walk(el, into);
    }
  };
  walk(doc.body, out);
  // Wrappers that say nothing.
  for (const s of [...out.querySelectorAll("span:not([style])")]) s.replaceWith(...s.childNodes);
  return { html: out.innerHTML.trim(), lost };
}

const BLOCK = /^(div|p|h[1-6]|ul|ol|li|blockquote|table|pre|hr)$/;

/** The lines of the editor (one block each) as text with <br>: Zammad merges blocks and drops the empty ones. */
export function mailLines(html: string): string {
  const doc = new DOMParser().parseFromString(html, "text/html");
  const lines = (n: Node): string => {
    let out = "";
    for (const k of n.childNodes) {
      if (k.nodeType === Node.TEXT_NODE) { out += esc(k.textContent ?? ""); continue; }
      if (k.nodeType !== Node.ELEMENT_NODE) continue;
      const el = k as HTMLElement;
      const tag = el.localName;
      if (tag === "div" || tag === "p") {
        // A line of its own: the text before it ends, and so does it.
        if (out && !/(<br>|<\/(ul|ol|blockquote|table|pre|h[1-6])>|<hr>)$/.test(out)) out += "<br>";
        const inner = lines(el).replace(/<br>$/, "");
        const color = el.style.color;
        out += mailColor(color) && inner ? `<span style="color:${mailColor(color)}">${inner}</span>` : inner;
        if (!/<\/(ul|ol|blockquote|table|pre|h[1-6])>$/.test(inner)) out += "<br>";
        continue;
      }
      const shell = el.cloneNode(false) as HTMLElement;
      const html = shell.outerHTML;
      const close = `</${tag}>`;
      out += html.endsWith(close) ? html.slice(0, -close.length) + (BLOCK.test(tag) ? lines(el).replace(/<br>$/, "") : lines(el)) + close : html;
    }
    return out;
  };
  return lines(doc.body).replace(/(\s|&nbsp;|<br>)+$/g, "").trim();
}

const esc = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/\u00a0/g, "&nbsp;");

/** Plain text as the editor's HTML. */
export const textMail = (text: string): string => esc(text.trim()).replace(/\r?\n/g, "<br>");

/** Nothing to read in it: no words, no pictures. */
export function blankMail(html: string): boolean {
  return !/<img\b/i.test(html) && !html.replace(/<[^>]*>/g, "").replace(/&nbsp;|\s|\u200b/g, "");
}

export interface MailLook { /** px, 0 = Zammad's. */ size: number; /** "" = Zammad's. */ color: string; sign: string; /** Zammad's id of the group's signature, 0 for the user's own. */ signId: number }

/** The whole email: the text in the chosen size and colour, then the signature. */
export function composeMail(html: string, look: MailLook): string {
  let body = mailLines(cleanMail(html).html);
  const color = mailColor(look.color) ? `color:${mailColor(look.color)}` : "";
  if (look.size > 0 && body) {
    // A cell is the only place where Zammad keeps a size; its own cells have borders of air, taken away.
    body = `<table style="width:100%;margin:0;border-collapse:collapse"><tbody><tr><td style="font-size:${Math.round(look.size)}px;${color ? `${color};` : ""}padding:0;text-align:left;vertical-align:top">${body}</td></tr></tbody></table>`;
  } else if (color && body) {
    body = `<div style="${color}">${body}</div>`;
  }
  const sign = cleanMail(look.sign).html;
  if (blankMail(sign)) return body;
  return `${body}${look.size > 0 && body ? "<br>" : body ? "<br><br>" : ""}<div data-signature="true"${look.signId ? ` data-signature-id="${look.signId}"` : ""}>${sign}</div>`;
}
