// Web page of integrations: no diagrams (Mermaid is most of the bundle and a
// record's card never draws one). Same exports as src/core/diagram.ts.
export const PALETTE = ["#3b7dbd", "#c27a12", "#2b8f6e", "#8463c9", "#b84a72", "#2f8ea3", "#6b7688", "#a4552f"];
export const isDiagram = (_lang: string): boolean => false;
export const cleanDiagram = (code: string): string => code;
export const quoteLabels = (code: string): string => code;
export function btn(cls: string, text: string, title: string, go: () => void): HTMLButtonElement {
  const b = document.createElement("button");
  b.className = cls;
  b.textContent = text;
  b.title = title;
  b.addEventListener("click", go);
  return b;
}
export function said(b: HTMLElement, text: string, back: string) {
  b.textContent = text;
  setTimeout(() => (b.textContent = back), 1500);
}
export function diagramBlock(_raw: string, plain: HTMLElement): HTMLElement {
  return plain;
}
