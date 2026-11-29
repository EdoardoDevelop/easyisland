// The memory window as a page of the easymemory panel (src/memory/web.ts):
// `npm run mappa-web` builds it into the easymemory repository next to this
// one (web/mappa/), with fixed names, which the server embeds and serves at
// /pannello/mappa behind the panel's login.
import { defineConfig } from "vite";
import { resolve } from "node:path";
// @ts-expect-error plain JS helper
import { lightTheme } from "./scripts/light-css.mjs";

export default defineConfig({
  plugins: [lightTheme()],
  base: "./",
  // Only the window: the island's fonts and files stay out.
  publicDir: false,
  envPrefix: ["VITE_"],
  define: { "import.meta.env.VITE_MEMORIA_WEB": JSON.stringify("1") },
  build: {
    target: "chrome110",
    minify: "esbuild",
    sourcemap: false,
    outDir: resolve(__dirname, "../easymemory/web/mappa"),
    emptyOutDir: true,
    rollupOptions: {
      input: { mappa: resolve(__dirname, "memoria.html") },
      output: {
        inlineDynamicImports: true,
        entryFileNames: "mappa.js",
        assetFileNames: (a) => (a.names?.[0] ?? a.name ?? "").endsWith(".css") ? "mappa.css" : "mappa-[name][extname]",
      },
    },
  },
});
