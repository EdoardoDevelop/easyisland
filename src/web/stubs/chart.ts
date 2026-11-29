// Web page of integrations: no charts in Markdown. Same exports as src/core/chart.ts.
export const isChart = (_lang: string): boolean => false;
export const readChart = (_raw: string): null => null;
export function chartBlock(_raw: string, plain: HTMLElement): HTMLElement {
  return plain;
}
