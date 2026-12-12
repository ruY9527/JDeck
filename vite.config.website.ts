import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "vite";

/**
 * Standalone build for the public website.
 *
 * It lives beside the desktop `vite.config.ts` on purpose: the site has its own
 * root (`website/`), its own output directory (`dist-website/`) and its own base
 * path, so `npm run build` for the desktop app stays byte-for-byte unaffected.
 *
 * `WEBSITE_BASE` allows previewing the site from a different sub-path
 * (e.g. `WEBSITE_BASE=/ npm run web:build` for a user/organisation page).
 */
const base = process.env.WEBSITE_BASE ?? "/JDeck/";

export default defineConfig({
  root: "website",
  base,
  plugins: [react(), tailwindcss()],
  clearScreen: false,
  build: {
    outDir: "../dist-website",
    emptyOutDir: true,
    target: ["es2022", "chrome105", "safari13"],
    cssCodeSplit: false,
    assetsInlineLimit: 2048,
  },
  server: {
    host: "127.0.0.1",
    port: 4173,
    strictPort: true,
  },
  preview: {
    host: "127.0.0.1",
    port: 4174,
    strictPort: true,
  },
});
