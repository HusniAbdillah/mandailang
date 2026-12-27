// Draws a program and its output as one image for social media: upright for
// stories and status updates, or wide for posts. A short program is written
// larger and stands in the middle; the lit roof of the home page follows it.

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
  roofScale: number;
  /** The room for the windows. */
  room: { x: number; width: number; most: number };
  /** The output stands below the program, or beside it. */
  stacked: boolean;
  outputWidth: number;
  /** The least the output takes when it has many lines. */
  leastOutput: number;
  /** Whether the logo is centred. */
  centred: boolean;
  /** Arranges the picture around windows of this height. */
  frame: (windows: number) => Frame;
}

interface Frame {
  /** Where the boards of the roof cross. */
  apex: Point;
  /** The top of the windows and of the logo. */
  windows: number;
  logo: number;
}

interface Range {
  least: number;
  most: number;
}

// The image is only made on the editor page, one folder below the site root.
const LOGO_URL = "../logo.svg";
const ADDRESS = "mandailang.pages.dev";

const LOGO_HEIGHT = 76;

function wideFrame(windows: number): Frame {
  return { apex: { x: 1525, y: 190 }, windows: 196 + (800 - windows) / 2, logo: 72 };
}

/**
 * Apps cover the top and bottom of a story with their own controls, so the
 * windows keep to the middle. Only a long program reaches further, up to the
 * edges.
 */
const CLEAR = { top: 400, bottom: 1720 };
const EDGE = { top: 130, bottom: 1850 };
const UPRIGHT_LOGO = 58 + LOGO_HEIGHT;

function uprightFrame(windows: number): Frame {
  const needed = windows + UPRIGHT_LOGO;
  const spare = CLEAR.bottom - CLEAR.top - needed;
  const above = CLEAR.top - EDGE.top;
  const share = spare >= 0 ? 1 / 2 : above / (above + EDGE.bottom - CLEAR.bottom);
  const top = CLEAR.top + spare * share;
  // With room to spare, more of the roof rises above the windows.
  const apex = Math.max(top - 190 - Math.max(spare, 0) / 5, 120);
  return { apex: { x: 540, y: apex }, windows: top, logo: top + needed - LOGO_HEIGHT };
}

const LAYOUTS: Record<Shape, Layout> = {
  upright: {
    width: 1080,
    height: 1920,
    roofScale: 2,
    room: { x: 64, width: 952, most: EDGE.bottom - EDGE.top - UPRIGHT_LOGO },
    stacked: true,
    outputWidth: 952,
    leastOutput: 331,
    centred: true,
    frame: uprightFrame,
  },
  wide: {
    width: 1920,
    height: 1080,
    roofScale: 1.75,
    room: { x: 110, width: 1700, most: 800 },
    stacked: false,
    outputWidth: 570,
    leastOutput: 646,
    centred: false,
    frame: wideFrame,
  },
};

const GAP = 40;
const PADDING = 52;

const CODE_SIZE: Range = { least: 25, most: 76 };
/** At this size and below, a long line is folded rather than drawn smaller. */
const FOLD_SIZE = 32;
/** Row heights relative to the font size: with a meaning below, without one, and empty. */
const ROW = { annotated: 2.05, plain: 1.6, empty: 0.9 };
const OUTPUT_SIZE: Range = { least: 33, most: 56 };
/** Relative to the size of the output. */
const OUTPUT_ROW = 1.45;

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

  const context = canvas.getContext("2d");
  if (!context) throw new Error("This browser cannot draw on a canvas");
  const windows = arrange(context, content, layout);
  const frame = layout.frame(windows.height);
  canvas.width = layout.width;
  canvas.height = layout.height;

  drawBackground(context, layout, frame);
  drawLogo(context, logo, layout, frame);
  drawCode(context, windows.code, { ...windows.codeBox, y: windows.codeBox.y + frame.windows });
  if (windows.outputBox.height > 0) {
    drawOutput(context, windows.results, windows.outputSize, { ...windows.outputBox, y: windows.outputBox.y + frame.windows });
  }
}

interface Windows {
  code: FittedCode;
  results: string[];
  outputSize: number;
  /** Measured from the top of the windows. */
  codeBox: Box;
  outputBox: Box;
  height: number;
}

function arrange(context: CanvasRenderingContext2D, { source, output, tokenizer }: CardContent, layout: Layout): Windows {
  const { room, stacked, outputWidth } = layout;
  const lines = source.trimEnd().split("\n").map((line) => tokenizer.line(line));
  const results = output.trimEnd() ? output.trimEnd().split("\n") : [];
  const width = stacked ? room.width : room.width - outputWidth - GAP;
  const inner = width - 2 * PADDING;
  const beside = (output: number): number => (stacked && output > 0 ? output + GAP : 0);

  // The largest size at which everything fits. When nothing does, both are cut
  // short, and the output keeps at least a few lines.
  let outputSize = OUTPUT_SIZE.least;
  let wanted = 0;
  let code: FittedCode | undefined;
  for (let size = CODE_SIZE.most; size >= CODE_SIZE.least && !code; size--) {
    outputSize = Math.round(Math.min(Math.max(size * 0.8, OUTPUT_SIZE.least), OUTPUT_SIZE.most));
    wanted = outputRoom(results.length, outputSize);
    const height = room.most - beside(wanted) - 2 * PADDING;
    if (wanted <= room.most) code = fitCode(context, lines, inner, height, size);
  }
  if (!code) {
    wanted = Math.min(wanted, room.most);
    const height = room.most - beside(Math.min(wanted, layout.leastOutput)) - 2 * PADDING;
    code = cutCode(context, lines, inner, height);
  }
  const codeHeight = (codeRows(code.rows) + (code.rest > 0 ? ROW.plain : 0)) * code.size + 2 * PADDING;
  const outputHeight = stacked && wanted > 0 ? Math.min(wanted, room.most - codeHeight - GAP) : wanted;
  const below = stacked && outputHeight > 0 ? codeHeight + GAP : 0;
  const height = Math.max(codeHeight, below + outputHeight);
  return {
    code,
    results,
    outputSize,
    codeBox: { x: room.x, y: stacked ? 0 : height - codeHeight, width, height: codeHeight },
    outputBox: { x: room.x + room.width - outputWidth, y: height - outputHeight, width: outputWidth, height: outputHeight },
    height,
  };
}

/** The height that shows `count` lines of output, or nothing without any. */
function outputRoom(count: number, size: number): number {
  return count > 0 ? (count + 1) * size * OUTPUT_ROW + 2 * PADDING - 28 : 0;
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

/** The program folded to `width`, with the rows of each line together. */
function foldCode(context: CanvasRenderingContext2D, lines: Piece[][], width: number, size: number): Piece[][][] {
  context.font = `400 100px ${MONO}`;
  const advance = context.measureText("0").width / 100;
  return lines.map((line) => wrapLine(line, Math.floor(width / (size * advance))));
}

/** Nothing if the program does not fit at this size, or only with folds that a smaller size avoids. */
function fitCode(
  context: CanvasRenderingContext2D,
  lines: Piece[][],
  width: number,
  height: number,
  size: number,
): FittedCode | undefined {
  const rows = foldCode(context, lines, width, size).flat();
  const folded = rows.length > lines.length;
  return codeRows(rows) * size <= height && (!folded || size <= FOLD_SIZE) ? { rows, rest: 0, size } : undefined;
}

/** As much of the program as fits at the smallest size. */
function cutCode(context: CanvasRenderingContext2D, lines: Piece[][], width: number, height: number): FittedCode {
  const size = CODE_SIZE.least;
  const kept = foldCode(context, lines, width, size);
  const needed = () => codeRows(kept.flat()) + (kept.length < lines.length ? ROW.plain : 0);
  while (kept.length > 1 && needed() * size > height) kept.pop();
  while (kept.length > 1 && kept.at(-1)?.flat().every(({ text }) => !text.trim())) kept.pop();
  return { rows: kept.flat(), rest: lines.length - kept.length, size };
}

function drawBackground(context: CanvasRenderingContext2D, { width, height, roofScale }: Layout, { apex }: Frame): void {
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

function drawLogo(context: CanvasRenderingContext2D, logo: HTMLImageElement, { width, room, centred }: Layout, frame: Frame): void {
  const logoWidth = (LOGO_HEIGHT * logo.naturalWidth) / logo.naturalHeight;
  context.font = `400 34px ${SANS}`;
  const whole = logoWidth + GAP + context.measureText(ADDRESS).width;
  const x = centred ? (width - whole) / 2 : room.x;
  context.drawImage(logo, x, frame.logo, logoWidth, LOGO_HEIGHT);
  context.fillStyle = COLORS.quiet;
  context.fillText(ADDRESS, x + logoWidth + GAP, frame.logo + 62);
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

function drawOutput(context: CanvasRenderingContext2D, lines: string[], size: number, box: Box): void {
  drawWindow(context, box);
  const row = size * OUTPUT_ROW;
  const x = box.x + PADDING;
  let y = box.y + PADDING + size * 0.6;
  context.fillStyle = COLORS.quiet;
  context.font = `500 ${Math.round(size * 0.85)}px ${SANS}`;
  context.fillText("Hasil", x, y);

  const shown = fitting(lines, Math.floor((box.height - 2 * PADDING + 28) / row + 0.01) - 1);
  context.fillStyle = COLORS.ink;
  context.font = `400 ${size}px ${MONO}`;
  y += row + 4;
  for (const line of shown) {
    context.fillText(clip(context, line, box.width - 2 * PADDING), x, y);
    y += row;
  }
  if (shown.length < lines.length) drawRest(context, lines.length - shown.length, Math.round(size * 0.85), x, y);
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
