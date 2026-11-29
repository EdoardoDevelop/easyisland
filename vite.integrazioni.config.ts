// The integrations of the group as a page of the easymemory panel (Edoardo,
// 29 Nov 2026: «l'integrazione nella vps sia uguale a quella nel pc, con
// l'interfaccia grafica», for him and the collaborators, from the phone too).
// `npm run integrazioni-web` builds the very card of the app (views/custom.ts)
// with a bridge to the easymemory API in place of the one to Rust
// (src/web/bridge.ts), into the easymemory repository next to this one
// (web/integrazioni/), which embeds it and serves it behind the panel's login.
import { defineConfig, type Plugin } from "vite";
import { resolve } from "node:path";
// @ts-expect-error plain JS helper
import { lightTheme } from "./scripts/light-css.mjs";

/** Modules of the app swapped for the web's: the bridge to Rust, and the heavy
 *  ones a record's card never uses (Mermaid, charts, code colours, publishing). */
const SWAP: Record<string, string> = {
  "src/core/bridge.ts": "src/web/bridge.ts",
  "src/core/diagram.ts": "src/web/stubs/diagram.ts",
  "src/core/chart.ts": "src/web/stubs/chart.ts",
  "src/core/highlight.ts": "src/web/stubs/highlight.ts",
  "src/settings/catalogo.ts": "src/web/stubs/catalogo.ts",
};

const norm = (p: string) => p.split("\\").join("/").toLowerCase().split("?")[0];

function webSwap(): Plugin {
  // Forward slashes, as Vite names the modules it resolves itself: with Windows'
  // backslashes the same file became a second module (two bridges, two states).
  const map = new Map(Object.entries(SWAP).map(([from, to]) => [norm(resolve(__dirname, from)), resolve(__dirname, to).split("\\").join("/")]));
  const stubs = new Set([...map.values()].map(norm));
  return {
    name: "easyisland-web-swap",
    enforce: "pre",
    async resolveId(source, importer, options) {
      if (!importer || !source.startsWith(".") || stubs.has(norm(importer))) return null;
      const got = await this.resolve(source, importer, { ...options, skipSelf: true });
      return got ? map.get(norm(got.id)) ?? null : null;
    },
  };
}

export default defineConfig({
  plugins: [webSwap(), lightTheme()],
  base: "./",
  publicDir: false,
  envPrefix: ["VITE_"],
  define: { "import.meta.env.VITE_INTEGRAZIONI_WEB": JSON.stringify("1") },
  build: {
    target: "es2020",
    minify: "esbuild",
    sourcemap: false,
    outDir: resolve(__dirname, "../easymemory/web/integrazioni"),
    emptyOutDir: true,
    assetsInlineLimit: 100_000,
    rollupOptions: {
      input: { integrazioni: resolve(__dirname, "integrazioni.html") },
      output: {
        inlineDynamicImports: true,
        entryFileNames: "integrazioni.js",
        assetFileNames: (a) => (a.names?.[0] ?? a.name ?? "").endsWith(".css") ? "integrazioni.css" : "integrazioni-[name][extname]",
      },
    },
  },
});
