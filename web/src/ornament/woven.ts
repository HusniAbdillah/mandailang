// A strip of bolang weaving as markup, so the layout can put it in a page while
// the site is being built. The rows mirror around the middle of the strip.

import { MOTIFS, TILE_HEIGHT, type Motif, type MotifId } from "./bolang.ts";

/** Where a tile is symmetrical, measured from its left edge. */
const CENTER: Record<MotifId, number> = {
  bonaBulu: 12,
  bindu: 24,
  sipatomuTomu: 24,
  jagarJagar: 24,
  sancangDuri: 96,
  burangir: 24,
};

const EDGE_HEIGHT = 16;
const MAIN_HEIGHT = 44;
const GAP = 4;
/** Wider than any window, because a pattern cannot be sized in percent. */
const REACH = 4000;

function row(id: MotifId, name: string, y: number, height: number, flipped = false): string {
  const { width, shapes }: Motif = MOTIFS[id];
  const scale = height / TILE_HEIGHT;
  const place = flipped
    ? `translate(${-CENTER[id] * scale} ${y + height}) scale(${scale} ${-scale})`
    : `translate(${-CENTER[id] * scale} ${y}) scale(${scale})`;
  const paths = shapes.map(({ dye, path }) => `<path class="dye-${dye}" d="${path}"/>`).join("");
  return (
    `<pattern id="${name}" width="${width}" height="${TILE_HEIGHT}" patternUnits="userSpaceOnUse" patternTransform="${place}">${paths}</pattern>` +
    `<rect x="${-REACH}" y="${y}" width="${2 * REACH}" height="${height}" fill="url(#${name})"/>`
  );
}

/** `key` keeps the pattern names apart when a page has more than one strip. */
export function woven(id: MotifId, key: string): string {
  const main = EDGE_HEIGHT + GAP;
  const bottom = main + MAIN_HEIGHT + GAP;
  const height = bottom + EDGE_HEIGHT;
  return (
    `<svg class="woven" height="${height}" aria-hidden="true" focusable="false"><svg x="50%" overflow="visible">` +
    row("bindu", `${key}-top`, 0, EDGE_HEIGHT) +
    row(id, `${key}-main`, main, MAIN_HEIGHT) +
    row("bindu", `${key}-bottom`, bottom, EDGE_HEIGHT, true) +
    `</svg></svg>`
  );
}
