// Turns the motifs into SVG: bands of any width, and the gable of the hero.

import { MOTIFS, TILE_HEIGHT, type Motif, type MotifId } from "./bolang.ts";

const SVG = "http://www.w3.org/2000/svg";
let patterns = 0;

function node(tag: string, attributes: Record<string, string | number>, ...children: SVGElement[]): SVGElement {
  const result = document.createElementNS(SVG, tag);
  for (const [name, value] of Object.entries(attributes)) result.setAttribute(name, String(value));
  result.append(...children);
  return result;
}

function tile(id: MotifId, transform: string): { url: string; pattern: SVGElement } {
  const { width, shapes }: Motif = MOTIFS[id];
  const name = `bolang-${++patterns}`;
  const pattern = node(
    "pattern",
    { id: name, width, height: TILE_HEIGHT, patternUnits: "userSpaceOnUse", patternTransform: transform },
    node("rect", { width, height: TILE_HEIGHT, class: "dye-lomlom" }),
    ...shapes.map(({ dye, path }) => node("path", { d: path, class: `dye-${dye}` })),
  );
  return { url: `url(#${name})`, pattern };
}

/** A band that fills the width of its container. */
export function band(id: MotifId, height: number): SVGElement {
  const { url, pattern } = tile(id, `scale(${height / TILE_HEIGHT})`);
  return node(
    "svg",
    { class: "band", height, "aria-hidden": "true", focusable: "false" },
    node("defs", {}, pattern),
    node("rect", { width: "100%", height, fill: url }),
  );
}

/** From the eaves up, as recorded on the Bagas Godang of Pidoli Dolok. */
const GABLE_ROWS: { motif: MotifId; center: number }[] = [
  { motif: "bonaBulu", center: 12 },
  { motif: "bindu", center: 24 },
  { motif: "sipatomuTomu", center: 24 },
  { motif: "jagarJagar", center: 24 },
  { motif: "sancangDuri", center: 96 },
  { motif: "burangir", center: 24 },
];
const ROW = 60;
const SPACING = 68;
const BASE = 520;
const BOARD =
  "M4 532H40L318 92C334 66 346 40 352 4C332 34 316 56 298 78Z";

export function gable(): SVGElement {
  const definitions = node("defs", {});
  const rows = GABLE_ROWS.map(({ motif, center }, index) => {
    const y = BASE - ROW - index * SPACING;
    const scale = ROW / TILE_HEIGHT;
    const { url, pattern } = tile(motif, `translate(${300 - center * scale} ${y}) scale(${scale})`);
    definitions.append(pattern);
    const row = node("rect", { x: 0, y, width: 600, height: ROW, fill: url, class: "gable-row" });
    row.style.setProperty("--row", String(index));
    return row;
  });
  definitions.append(node("clipPath", { id: "gable-shape" }, node("path", { d: "M300 92L570 520H30Z" })));
  return node(
    "svg",
    { class: "gable", viewBox: "0 0 600 540", "aria-hidden": "true", focusable: "false" },
    definitions,
    node(
      "g",
      { "clip-path": "url(#gable-shape)" },
      node("path", { d: "M300 92L570 520H30Z", class: "dye-rara" }),
      ...rows,
    ),
    node("path", { d: BOARD, class: "gable-board" }),
    node("path", { d: BOARD, class: "gable-board", transform: "translate(600 0) scale(-1 1)" }),
  );
}
