// Web page of integrations: publishing to the catalogue is the app's (Impostazioni).
export function publishBox(_kind: string, _key: string, into: HTMLElement, _done: () => void, _mcp?: unknown) {
  into.textContent = "Si pubblica dall'app EasyIsland.";
}
export function catalogSection(): HTMLElement {
  return document.createElement("section");
}
