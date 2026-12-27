import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

import { layout, preloadFonts } from "./src/site/layout.ts";
import { PAGES } from "./src/site/pages.ts";

const local = (path: string) => fileURLToPath(new URL(path, import.meta.url));
const { version } = JSON.parse(readFileSync(local("package.json"), "utf8")) as { version: string };

export default defineConfig({
  // Relative URLs let the site live in any folder of any static host.
  base: "./",
  // An unknown address is an error, not the home page.
  appType: "mpa",
  plugins: [layout(version), preloadFonts()],
  build: {
    rollupOptions: { input: PAGES.map(({ path }) => local(`${path}index.html`)) },
  },
  worker: { format: "es" },
  server: {
    // Examples and the tutorial are read from the repository root.
    fs: { allow: [".."] },
  },
});
