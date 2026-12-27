// Colours and type of the image, after those of the site.

import type { Token } from "../../editor/tokens.ts";

export const SANS = '"Host Grotesk Variable", sans-serif';
export const MONO = '"Geist Mono Variable", monospace';

export const COLORS = {
  page: "#0e0a09",
  window: "rgb(20 14 13 / 95%)",
  edge: "rgb(255 226 190 / 22%)",
  halo: "rgb(255 250 243 / 6%)",
  ink: "#fffaf3",
  quiet: "#b7a9a1",
};
export const TOKEN_COLORS: Record<Token["kind"], string> = {
  keyword: "#f7ca6c",
  builtin: "#f7ca6c",
  text: "#ffb3a1",
  number: "#9fdcb8",
  comment: COLORS.quiet,
  plain: COLORS.ink,
};
