// The memory window as a web page of the easymemory panel (Edoardo, 28 Nov
// 2026: «come in EasyIsland voglio la mappa della memoria, solo quella
// condivisa, in easymemory, compresa la panoramica»). Built apart with
// `npm run mappa-web` (vite.mappa.config.ts, VITE_MEMORIA_WEB=1) into the
// easymemory repository, which serves it at /pannello/mappa behind the panel's
// login. The graph comes from the server (`mappa.json`, the group's shared
// entries); everything that writes or needs the PC is hidden.

import type { MemGraph } from "./data";

export const WEB = import.meta.env.VITE_MEMORIA_WEB === "1";

// Opened on its own: into the panel, with its menu (?vista=mappa).
if (WEB && window.top === window) location.replace(`${location.pathname.replace(/\/mappa$/, "")}?vista=mappa`);

/** The group's shared memory as the server draws it. */
export async function webGraph(): Promise<MemGraph> {
  const r = await fetch("mappa.json", { credentials: "same-origin", cache: "no-store" });
  if (r.status === 401 || r.redirected) {
    // The panel's session ended: back to its login.
    location.href = location.pathname.replace(/\/mappa$/, "");
    throw new Error("sessione scaduta");
  }
  if (!r.ok) throw new Error(`easymemory: ${r.status}`);
  return (await r.json()) as MemGraph;
}
