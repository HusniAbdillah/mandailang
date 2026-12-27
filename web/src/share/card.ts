// Draws a program and its output as one image for social media: upright for
// stories and status updates, or wide for posts. The lit roof of the home page
// stays in sight however long the program is.

import type { Token, Tokenizer } from "../editor/tokens.ts";
import { type Point, roofPicture } from "../ornament/roof-light.ts";
import { type Piece, wrapLine } from "./wrap.ts";

export interface CardContent {
  source: string;
  output: string;
  tokenizer: Tokenizer;
}

export type Shape = "upright" | "wide";

interface Box {
  x: number;
  y: number;
  width: number;
  height: number;
}

interface Layout {
  width: number;
  height: number;
  /** Where the boards of the roof cross. */
  apex: Point;
  roofScale: number;
  /** The room for the windows, which stand at its bottom. */
  room: Box;
  /** The output stands below the program, or beside it. */
  stacked: boolean;
  outputWidth: number;
  /** The least it takes when it has many lines, and the most. */
  outputHeight: Range;
  /** The top of the logo, and whether it is centred. */
  logo: { y: number; centred: boolean };
}

interface Range {
  least: number;
  most: number;
}

// The image is only made on the editor page, one folder below the site root.
const LOGO_URL = "../logo.svg";
const ADDRESS = "mandailang.pages.dev";

const LOGO_HEIGHT = 76;

const LAYOUTS: Record<Shape, Layout> = {
  // Apps cover the upper and lower seventh of a story with their own controls.
  upright: {
    width: 1080,
    height: 1920,
    apex: { x: 540, y: 290 },
    roofScale: 2,
    room: { x: 64, y: 480, width: 952, height: 1040 },
    stacked: true,
    outputWidth: 952,
    outputHeight: { least: 347, most: 560 },
    logo: { y: 1578, centred: true },
  },
  wide: {
    width: 1920,
    height: 1080,
    apex: { x: 1525, y: 190 },
    roofScale: 1.75,
    room: { x: 110, y: 196, width: 1700, height: 800 },
    stacked: false,
    outputWidth: 570,
    outputHeight: { least: 560, most: 560 },
    logo: { y: 72, centred: false },
  },
};
const GAP = 40;
const PADDING = 52;

const CODE_SIZE: Range = { least: 25, most: 50 };
/** At this size and below, a long line is folded rather than drawn smaller. */
const FOLD_SIZE = 32;
/** Row heights relative to the font size: with a meaning below, without one, and empty. */
const ROW = { annotated: 2.05, plain: 1.6, empty: 0.9 };
const OUTPUT_SIZE = 33;
const OUTPUT_ROW = 51;

const SANS = '"Host Grotesk Variable", sans-serif';
const MONO = '"Geist Mono Variable", monospace';

const COLORS = {
  page: "#0e0a09",
  window: "rgb(20 14 13 / 95%)",
  edge: "rgb(255 226 190 / 22%)",
  halo: "rgb(255 250 243 / 6%)",
  ink: "#fffaf3",
  quiet: "#b7a9a1",
};
const TOKEN_COLORS: Record<Token["kind"], string> = {
  keyword: "#f7ca6c",
  builtin: "#f7ca6c",
  text: "#ffb3a1",
  number: "#9fdcb8",
  comment: COLORS.quiet,
  plain: COLORS.ink,
};

export async function drawCard(canvas: HTMLCanvasElement, content: CardContent, shape: Shape): Promise<void> {
  const layout = LAYOUTS[shape];
  const logo = new Image();
  logo.src = LOGO_URL;
  await Promise.all([
    logo.decode(),
    ...[`500 40px ${SANS}`, `400 40px ${SANS}`, `500 40px ${MONO}`, `400 40px ${MONO}`].map((font) => document.fonts.load(font)),
  ]);

  canvas.width = layout.width;
  canvas.height = layout.height;
  const context = canvas.getContext("2d");
  if (!context) throw new Error("This browser cannot draw on a canvas");
  context.textBaseline = "alphabetic";

  drawBackground(context, layout);
  drawLogo(context, logo, layout);
  drawWindows(context, content, layout);
}

function drawWindows(context: CanvasRenderingContext2D, { source, output, tokenizer }: CardContent, layout: Layout): void {
  const { room, stacked, outputWidth } = layout;
  const lines = source.trimEnd().split("\n").map((line) => tokenizer.line(line));
  const results = output.trimEnd() ? output.trimEnd().split("\n") : [];
  const width = stacked ? room.width : room.width - outputWidth - GAP;
  const wanted = Math.min(outputRoom(results.length), layout.outputHeight.most);
  // Below each other, the output gives way to the program, but not entirely.
  const least = Math.min(wanted, layout.outputHeight.least);
  const most = stacked && least > 0 ? room.height - least - GAP : room.height;
  const { rows, rest, size } = fitCode(context, lines, width - 2 * PADDING, most - 2 * PADDING);
  const codeHeight = (codeRows(rows) + (rest > 0 ? ROW.plain : 0)) * size + 2 * PADDING;
  const outputHeight = stacked && least > 0 ? Math.min(wanted, room.height - codeHeight - GAP) : wanted;

  const tallest = Math.max(codeHeight, outputHeight);
  const bottom = room.y + (stacked ? room.height : (room.height + tallest) / 2);
  const codeBottom = stacked && outputHeight > 0 ? bottom - outputHeight - GAP : bottom;
  drawCode(context, { rows, rest, size }, { x: room.x, y: codeBottom - codeHeight, width, height: codeHeight });
  if (outputHeight === 0) return;
  drawOutput(context, results, {
    x: room.x + room.width - outputWidth,
    y: bottom - outputHeight,
    width: outputWidth,
    height: outputHeight,
  });
}

/** The height that shows `count` lines of output, or nothing without any. */
function outputRoom(count: number): number {
  return count > 0 ? (count + 1) * OUTPUT_ROW + 2 * PADDING - 12 : 0;
}

function codeRow(row: Piece[]): number {
  if (row.some(({ entry }) => entry)) return ROW.annotated;
  return row.some(({ text }) => text.trim()) ? ROW.plain : ROW.empty;
}

function codeRows(rows: Piece[][]): number {
  return rows.reduce((sum, row) => sum + codeRow(row), 0);
}

interface FittedCode {
  rows: Piece[][];
  /** How many lines were left out. */
  rest: number;
  size: number;
}

/** The largest size at which the program fits. Long lines are folded when it would become too small. */
function fitCode(
  context: CanvasRenderingContext2D,
  lines: Piece[][],
  width: number,
  height: number,
): FittedCode {
  context.font = `400 100px ${MONO}`;
  const advance = context.measureText("0").width / 100;
  const fold = (size: number) => lines.map((line) => wrapLine(line, Math.floor(width / (size * advance))));
  for (let size = CODE_SIZE.most; size >= CODE_SIZE.least; size--) {
    const rows = fold(size).flat();
    const folded = rows.length > lines.length;
    if (codeRows(rows) * size <= height && (!folded || size <= FOLD_SIZE)) return { rows, rest: 0, size };
  }
  const size = CODE_SIZE.least;
  const kept = fold(size);
  while (kept.length > 1 && (codeRows(kept.flat()) + ROW.plain) * size > height) kept.pop();
  while (kept.at(-1)?.flat().every(({ text }) => !text.trim())) kept.pop();
  return { rows: kept.flat(), rest: lines.length - kept.length, size };
}

function drawBackground(context: CanvasRenderingContext2D, { width, height, apex, roofScale }: Layout): void {
  context.fillStyle = COLORS.page;
  context.fillRect(0, 0, width, height);
  const roof = roofPicture(width, height, apex, roofScale);
  if (roof) {
    context.drawImage(roof, 0, 0);
    return;
  }
  const middle = apex.y + 400;
  const glow = context.createRadialGradient(apex.x, middle, 0, apex.x, middle, 900);
  glow.addColorStop(0, "rgb(214 58 34 / 55%)");
  glow.addColorStop(1, "rgb(200 32 30 / 0%)");
  context.fillStyle = glow;
  context.fillRect(0, 0, width, height);
}

function drawLogo(context: CanvasRenderingContext2D, logo: HTMLImageElement, { width, room, logo: place }: Layout): void {
  const logoWidth = (LOGO_HEIGHT * logo.naturalWidth) / logo.naturalHeight;
  context.font = `400 34px ${SANS}`;
  const whole = logoWidth + GAP + context.measureText(ADDRESS).width;
  const x = place.centred ? (width - whole) / 2 : room.x;
  context.drawImage(logo, x, place.y, logoWidth, LOGO_HEIGHT);
  context.fillStyle = COLORS.quiet;
  context.fillText(ADDRESS, x + logoWidth + GAP, place.y + 62);
}

/** A window with the double edge that the playground has on the home page. */
function drawWindow(context: CanvasRenderingContext2D, { x, y, width, height }: Box): void {
  const edge = (away: number): void => {
    context.beginPath();
    context.roundRect(x - away, y - away, width + 2 * away, height + 2 * away, 28 + away);
  };
  context.save();
  context.shadowColor = "rgb(0 0 0 / 80%)";
  context.shadowBlur = 90;
  context.shadowOffsetY = 36;
  context.fillStyle = COLORS.window;
  edge(0);
  context.fill();
  context.restore();
  for (const [away, line, color] of [
    [0, 2, COLORS.edge],
    [7, 12, COLORS.halo],
  ] as const) {
    edge(away);
    context.lineWidth = line;
    context.strokeStyle = color;
    context.stroke();
  }
}

function drawCode(context: CanvasRenderingContext2D, { rows, rest, size }: FittedCode, box: Box): void {
  drawWindow(context, box);
  let y = box.y + PADDING + size;
  for (const row of rows) {
    let x = box.x + PADDING;
    for (const { kind, text, entry } of row) {
      context.font = `${entry ? 500 : 400} ${size}px ${MONO}`;
      context.fillStyle = TOKEN_COLORS[kind];
      context.fillText(text, x, y);
      const { width } = context.measureText(text);
      if (entry) {
        context.font = `400 ${Math.round(size * 0.6)}px ${SANS}`;
        context.fillStyle = COLORS.quiet;
        context.fillText(entry.indonesian, x, y + size * 0.76);
      }
      x += width;
    }
    y += size * codeRow(row);
  }
  if (rest > 0) drawRest(context, rest, size, box.x + PADDING, y);
}

function drawOutput(context: CanvasRenderingContext2D, lines: string[], box: Box): void {
  drawWindow(context, box);
  const x = box.x + PADDING;
  let y = box.y + PADDING + 20;
  context.fillStyle = COLORS.quiet;
  context.font = `500 28px ${SANS}`;
  context.fillText("Hasil", x, y);

  const shown = fitting(lines, Math.floor((box.height - 2 * PADDING + 12) / OUTPUT_ROW + 0.01) - 1);
  context.fillStyle = COLORS.ink;
  context.font = `400 ${OUTPUT_SIZE}px ${MONO}`;
  y += OUTPUT_ROW + 4;
  for (const line of shown) {
    context.fillText(clip(context, line, box.width - 2 * PADDING), x, y);
    y += OUTPUT_ROW;
  }
  if (shown.length < lines.length) drawRest(context, lines.length - shown.length, 28, x, y);
}

/** The lines that fit in `rows`, keeping a row for the note about the rest. */
function fitting<Line>(lines: Line[], rows: number): Line[] {
  return lines.length > rows ? lines.slice(0, Math.max(rows - 1, 1)) : lines;
}

function drawRest(context: CanvasRenderingContext2D, count: number, size: number, x: number, y: number): void {
  context.font = `400 ${size}px ${SANS}`;
  context.fillStyle = COLORS.quiet;
  context.fillText(`dan ${count} baris lagi`, x, y);
}

function clip(context: CanvasRenderingContext2D, text: string, width: number): string {
  if (context.measureText(text).width <= width) return text;
  const characters = [...text];
  while (characters.length > 0 && context.measureText(`${characters.join("")}…`).width > width) characters.pop();
  return `${characters.join("")}…`;
}
