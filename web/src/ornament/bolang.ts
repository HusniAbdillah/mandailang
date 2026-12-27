// Bolang: the bands woven into the gable of a Bagas Godang, redrawn as vector
// tiles. docs/DESIGN.md names the sources for each shape and colour.

export type Dye = "lomlom" | "rara" | "bontar";

export interface Motif {
  name: string;
  width: number;
  /** Drawn in order on a black (`lomlom`) ground. */
  shapes: { dye: Dye; path: string }[];
}

export const TILE_HEIGHT = 48;

/** An arrowhead pointing right, or left when `direction` is -1. */
const arrow = (tip: number, direction: 1 | -1, thickness = 8) => {
  const back = tip - 24 * direction;
  const inner = thickness * direction;
  return `M${back - inner} 0H${back}L${tip} 24L${back} 48H${back - inner}L${tip - inner} 24Z`;
};

const cross = (x: number) =>
  `M${x + 5} 4H${x + 16}L${x + 24} 16L${x + 32} 4H${x + 43}L${x + 30} 24L${x + 43} 44H${x + 32}L${x + 24} 32L${x + 16} 44H${x + 5}L${x + 18} 24Z`;

/** Both strokes wind the same way, so their crossing stays filled. */
const diagonals = (x: number) =>
  `M${x} 0H${x + 4}L${x + 48} 44V48H${x + 44}L${x} 4ZM${x + 44} 0H${x + 48}V4L${x + 4} 48H${x}V44Z`;

const leaves = (x: number) => `M${x + 10} 0H${x + 38}L${x + 24} 14ZM${x + 10} 48H${x + 38}L${x + 24} 34Z`;

export const MOTIFS = {
  bonaBulu: {
    name: "Bona Bulu",
    width: 48,
    shapes: [
      { dye: "bontar", path: "M6 0H18V48H6Z" },
      { dye: "rara", path: "M30 0H42V48H30Z" },
    ],
  },
  bindu: {
    name: "Bindu",
    width: 96,
    shapes: [
      { dye: "bontar", path: "M0 48L24 4L48 48Z" },
      { dye: "rara", path: "M48 48L72 4L96 48Z" },
    ],
  },
  sipatomuTomu: {
    name: "Sipatomu-tomu",
    width: 48,
    shapes: [
      { dye: "bontar", path: arrow(24, 1) + arrow(72, 1) },
      { dye: "rara", path: arrow(48, 1) + arrow(0, 1) },
    ],
  },
  jagarJagar: {
    name: "Jagar-jagar",
    width: 96,
    shapes: [
      { dye: "bontar", path: cross(0) },
      { dye: "rara", path: cross(48) },
    ],
  },
  sancangDuri: {
    name: "Sancang Duri",
    width: 192,
    shapes: [
      { dye: "rara", path: [36, 60, 84].map((x) => arrow(x, 1, 6) + arrow(192 - x, -1, 6)).join("") },
      { dye: "bontar", path: [24, 48, 72, 96].map((x) => arrow(x, 1, 6) + arrow(192 - x, -1, 6)).join("") },
      { dye: "bontar", path: "M21 22H171V26H21Z" },
    ],
  },
  burangir: {
    name: "Burangir",
    width: 96,
    shapes: [
      { dye: "rara", path: leaves(0) },
      { dye: "bontar", path: leaves(48) },
      { dye: "bontar", path: `${diagonals(0)}${diagonals(48)}M0 22H96V26H0Z` },
    ],
  },
} satisfies Record<string, Motif>;

export type MotifId = keyof typeof MOTIFS;
