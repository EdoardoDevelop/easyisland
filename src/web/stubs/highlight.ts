// Web page of integrations: code as plain text. Same exports as src/core/highlight.ts.
export function highlightInto(into: HTMLElement, code: string, _lang: string): string {
  into.textContent = code;
  return "";
}
