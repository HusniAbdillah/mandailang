import { defineConfig } from "vite";

export default defineConfig({
  // Relative URLs let the site live in any folder of any static host.
  base: "./",
  worker: { format: "es" },
  server: {
    // Examples and the tutorial are read from the repository root.
    fs: { allow: [".."] },
  },
});
