// A column edge dragged only in width, like the chat's conversation list
// (chat.ts sideGrip): RDM and Zammad. The width lives in a CSS variable on
// `host` and in localStorage; double click goes back to the usual width.
import { h } from "./dom";

export interface ColumnGripOpts {
  /** localStorage key of the width. */
  key: string;
  /** CSS variable set on the host, e.g. "--zm-rail-w". */
  cssVar: string;
  min: number;
  max: number;
  /** "start": the column is left of the grip (drag right = wider); "end": right of it. */
  side: "start" | "end";
  /** The column whose width is dragged, read when the drag starts. */
  column: () => HTMLElement | null;
  /** Most the column may take now (room left to the others); optional. */
  room?: () => number;
  /** Where the variable goes: the grip's parent when missing. */
  host?: () => HTMLElement | null;
  className: string;
  title: string;
}

/** The saved width, 0 when none or out of range. */
export function savedWidth(key: string, min: number, max: number): number {
  try {
    const v = Number(localStorage.getItem(key));
    return Number.isFinite(v) && v >= min && v <= max ? Math.round(v) : 0;
  } catch {
    return 0;
  }
}

/** Puts the saved width (if any) on `el`. */
export function applySavedWidth(el: HTMLElement, key: string, cssVar: string, min: number, max: number) {
  const w = savedWidth(key, min, max);
  if (w) el.style.setProperty(cssVar, `${w}px`);
}

export function columnGrip(o: ColumnGripOpts): HTMLElement {
  const grip = h("div", { class: `col-grip ${o.className}`, title: o.title });
  const host = () => o.host?.() ?? grip.parentElement;
  let from: { x: number; w: number; max: number } | null = null;
  let width = 0;
  grip.addEventListener("pointerdown", (e) => {
    const col = o.column();
    if (e.button !== 0 || !col) return;
    e.preventDefault();
    e.stopPropagation();
    width = Math.round(col.getBoundingClientRect().width);
    const room = o.room ? o.room() : o.max;
    from = { x: e.clientX, w: width, max: Math.max(o.min, Math.min(o.max, room)) };
    grip.setPointerCapture(e.pointerId);
    grip.classList.add("dragging");
  });
  grip.addEventListener("pointermove", (e) => {
    if (!from) return;
    const delta = o.side === "start" ? e.clientX - from.x : from.x - e.clientX;
    const w = Math.round(Math.min(from.max, Math.max(o.min, from.w + delta)));
    if (w === width) return;
    width = w;
    host()?.style.setProperty(o.cssVar, `${w}px`);
  });
  const end = (e: PointerEvent) => {
    if (!from) return;
    from = null;
    if (grip.hasPointerCapture(e.pointerId)) grip.releasePointerCapture(e.pointerId);
    grip.classList.remove("dragging");
    try {
      localStorage.setItem(o.key, String(width));
    } catch {
      /* storage off: the usual width next time */
    }
  };
  grip.addEventListener("pointerup", end);
  grip.addEventListener("pointercancel", end);
  grip.addEventListener("dblclick", () => {
    host()?.style.removeProperty(o.cssVar);
    try {
      localStorage.removeItem(o.key);
    } catch {
      /* nothing saved */
    }
  });
  // A click on the edge must not reach the row or card under it.
  grip.addEventListener("click", (e) => e.stopPropagation());
  return grip;
}
