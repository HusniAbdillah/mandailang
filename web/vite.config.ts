import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

import { layout, preload } from "./src/site/layout.ts";
import { PAGES } from "./src/site/pages.ts";
import { searchFiles } from "./src/site/search-engines.ts";

const local = (path: string) => fileURLToPath(new URL(path, import.meta.url));

export default defineConfig({
  // Relative URLs let the site live in any folder of any static host.
  base: "./",
  // An unknown address is an error, not the home page.
  appType: "mpa",
  plugins: [layout(), preload(), searchFiles()],
  build: {
    rollupOptions: { input: PAGES.map(({ path }) => local(`${path}index.html`)) },
  },
  worker: { format: "es" },
  server: {
    // Examples and the tutorial are read from the repository root.
    fs: { allow: [".."] },
  },
});
