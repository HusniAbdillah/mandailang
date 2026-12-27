// Chooses the largest size at which a program and its output fit.

import type { Tokenizer } from "../../editor/tokens.ts";
import { type Piece, wrapLine } from "../wrap.ts";
import { type Box, GAP, type Layout, PADDING } from "./layout.ts";
import { MONO } from "./style.ts";

export interface CardContent {
  source: string;
  output: string;
  tokenizer: Tokenizer;
}

interface Range {
  least: number;
  most: number;
}

const CODE_SIZE: Range = { least: 25, most: 76 };
/** At this size and below, a long line is folded rather than drawn smaller. */
const FOLD_SIZE = 32;
/** Row heights relative to the font size: with a meaning below, without one, and empty. */
const ROW = { annotated: 2.05, plain: 1.6, empty: 0.9 };
const OUTPUT_SIZE: Range = { least: 33, most: 56 };
/** Relative to the size of the output. */
export const OUTPUT_ROW = 1.45;

export interface Windows {
  code: FittedCode;
  results: string[];
  outputSize: number;
  /** Measured from the top of the windows. */
  codeBox: Box;
  outputBox: Box;
  height: number;
}

export function arrange(context: CanvasRenderingContext2D, { source, output, tokenizer }: CardContent, layout: Layout): Windows {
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

export function codeRow(row: Piece[]): number {
  if (row.some(({ entry }) => entry)) return ROW.annotated;
  return row.some(({ text }) => text.trim()) ? ROW.plain : ROW.empty;
}

function codeRows(rows: Piece[][]): number {
  return rows.reduce((sum, row) => sum + codeRow(row), 0);
}

export interface FittedCode {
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
