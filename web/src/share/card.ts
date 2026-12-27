// Draws a program, its output, and the meaning of its words as one image,
// sized for social media.

import type { Token, Tokenizer } from "../editor/tokens.ts";
import type { GlossaryEntry } from "../engine/wasm.ts";
import { MOTIFS, TILE_HEIGHT, type Dye, type MotifId } from "../ornament/bolang.ts";

export interface CardContent {
  source: string;
  output: string;
  tokenizer: Tokenizer;
}

const MARK_URL = `${import.meta.env.BASE_URL}icon.svg`;
const WIDTH = 1080;
const HEIGHT = 1350;
const MARGIN = 64;
const PADDING = 40;
const INNER = WIDTH - 2 * (MARGIN + PADDING);

const SANS = '"Atkinson Hyperlegible Next", sans-serif';
const MONO = '"Atkinson Hyperlegible Mono", monospace';

const COLORS = {
  background: "#c8201e",
  ink: "#fffaf3",
  code: "#17110f",
  output: "#0d0908",
  light: "#fffaf3",
  quiet: "#c9b9b0",
};
const RADIUS = 6;

const DYES: Record<Dye, string> = { lomlom: "#17110f", rara: "#c8201e", bontar: "#fffaf3" };
const BAND_HEIGHT = 40;

const TOKEN_COLORS: Record<Token["kind"], string> = {
  keyword: "#f7ca6c",
  builtin: "#f7ca6c",
  text: "#ffb3a1",
  number: "#9fdcb8",
  comment: COLORS.quiet,
  plain: COLORS.light,
};

const MAX_CODE_SIZE = 38;
const MIN_CODE_SIZE = 22;
/** Row height relative to the font size; leaves room for the meanings. */
const ROW = 2;
const MAX_WORDS = 6;
const OUTPUT_SIZE = 26;
const OUTPUT_ROW = 36;
const MAX_OUTPUT_ROWS = 5;
const WORD_ROW = 74;

export async function drawCard(canvas: HTMLCanvasElement, content: CardContent): Promise<void> {
  const mark = new Image();
  mark.src = MARK_URL;
  await Promise.all([
    mark.decode(),
    document.fonts.load(`800 40px ${SANS}`),
    document.fonts.load(`700 40px ${SANS}`),
    document.fonts.load(`400 40px ${SANS}`),
    document.fonts.load(`700 40px ${MONO}`),
    document.fonts.load(`400 40px ${MONO}`),
  ]);

  canvas.width = WIDTH;
  canvas.height = HEIGHT;
  const context = canvas.getContext("2d");
  if (!context) throw new Error("This browser cannot draw on a canvas");

  context.fillStyle = COLORS.background;
  context.fillRect(0, 0, WIDTH, HEIGHT);
  drawBand(context, "sancangDuri", 0);
  drawHeader(context, mark);

  const lines = content.source
    .trimEnd()
    .split("\n")
    .map((line) => content.tokenizer.line(line));
  const words = usedWords(lines);
  const output = content.output.trimEnd() ? content.output.trimEnd().split("\n") : [];

  // Lay out from the bottom up; the code gets whatever height remains.
  const wordRows = Math.ceil(words.length / 3);
  const wordsTop = HEIGHT - MARGIN - wordRows * WORD_ROW;
  drawWords(context, words, wordsTop);

  const outputRows = Math.min(output.length, MAX_OUTPUT_ROWS + 1);
  const outputHeight = outputRows > 0 ? 62 + outputRows * OUTPUT_ROW : 0;
  const top = 180;
  const bottom = wordsTop - 44;
  context.save();
  context.beginPath();
  context.roundRect(MARGIN, top, WIDTH - 2 * MARGIN, bottom - top, RADIUS);
  context.clip();
  context.fillStyle = COLORS.code;
  context.fillRect(MARGIN, top, WIDTH - 2 * MARGIN, bottom - top);
  drawCode(context, lines, top + PADDING, bottom - outputHeight - PADDING);
  if (outputRows > 0) drawOutput(context, output, bottom - outputHeight, bottom);
  context.restore();
}

function drawBand(context: CanvasRenderingContext2D, id: MotifId, top: number): void {
  const { width, shapes } = MOTIFS[id];
  const scale = BAND_HEIGHT / TILE_HEIGHT;
  context.save();
  context.translate(0, top);
  context.scale(scale, scale);
  context.fillStyle = DYES.lomlom;
  context.fillRect(0, 0, WIDTH / scale, TILE_HEIGHT);
  for (let x = 0; x < WIDTH / scale; x += width) {
    for (const { dye, path } of shapes) {
      context.fillStyle = DYES[dye];
      context.fill(new Path2D(path));
    }
    context.translate(width, 0);
  }
  context.restore();
}

function drawHeader(context: CanvasRenderingContext2D, mark: HTMLImageElement): void {
  context.textBaseline = "alphabetic";
  context.drawImage(mark, MARGIN, 64, 88, 88);
  context.fillStyle = COLORS.ink;
  context.font = `800 54px ${SANS}`;
  context.fillText("MandaiLang", MARGIN + 112, 126);
}

function drawCode(context: CanvasRenderingContext2D, lines: Token[][], top: number, bottom: number): void {
  const height = bottom - top;
  let size = Math.min(MAX_CODE_SIZE, Math.floor(height / (lines.length * ROW)));
  context.font = `700 100px ${MONO}`;
  const advance = context.measureText("0").width / 100;
  const longest = Math.max(1, ...lines.map((line) => line.reduce((sum, { text }) => sum + [...text].length, 0)));
  size = Math.max(MIN_CODE_SIZE, Math.min(size, Math.floor(INNER / (longest * advance))));

  const capacity = Math.floor(height / (size * ROW));
  const shown = lines.length > capacity ? lines.slice(0, capacity - 1) : lines;
  let y = top + size;
  for (const line of shown) {
    let x = MARGIN + PADDING;
    for (const { kind, text, entry } of line) {
      const bold = kind === "keyword" || kind === "builtin";
      context.font = `${bold ? 700 : 400} ${size}px ${MONO}`;
      context.fillStyle = TOKEN_COLORS[kind];
      const visible = clip(context, text, MARGIN + PADDING + INNER - x);
      context.fillText(visible, x, y);
      if (entry) {
        const width = context.measureText(text).width;
        context.font = `400 ${Math.round(size * 0.62)}px ${SANS}`;
        context.fillStyle = COLORS.quiet;
        context.fillText(entry.indonesian, x, y + size * 0.72);
        x += width;
      } else {
        x += context.measureText(text).width;
      }
      if (visible !== text) break;
    }
    y += size * ROW;
  }
  if (shown.length < lines.length) {
    context.font = `400 ${size}px ${SANS}`;
    context.fillStyle = COLORS.quiet;
    context.fillText(`dan ${lines.length - shown.length} baris lagi`, MARGIN + PADDING, y);
  }
}

function drawOutput(context: CanvasRenderingContext2D, output: string[], top: number, bottom: number): void {
  context.fillStyle = COLORS.output;
  context.fillRect(MARGIN, top, WIDTH - 2 * MARGIN, bottom - top);
  context.fillStyle = COLORS.light;
  context.font = `400 ${OUTPUT_SIZE}px ${MONO}`;
  let y = top + 31 + OUTPUT_SIZE;
  const shown = output.length > MAX_OUTPUT_ROWS + 1 ? output.slice(0, MAX_OUTPUT_ROWS) : output;
  for (const line of shown) {
    context.fillText(clip(context, line, INNER), MARGIN + PADDING, y);
    y += OUTPUT_ROW;
  }
  if (shown.length < output.length) {
    context.font = `400 ${OUTPUT_SIZE}px ${SANS}`;
    context.fillStyle = COLORS.quiet;
    context.fillText(`dan ${output.length - shown.length} baris lagi`, MARGIN + PADDING, y);
  }
}

function drawWords(context: CanvasRenderingContext2D, words: GlossaryEntry[], top: number): void {
  const column = (WIDTH - 2 * MARGIN) / 3;
  for (const [index, { word, literal }] of words.entries()) {
    const x = MARGIN + (index % 3) * column;
    const y = top + Math.floor(index / 3) * WORD_ROW + 30;
    context.fillStyle = COLORS.ink;
    context.font = `700 32px ${SANS}`;
    context.fillText(word, x, y);
    context.font = `400 25px ${SANS}`;
    context.fillText(literal, x, y + 31);
  }
}

function usedWords(lines: Token[][]): GlossaryEntry[] {
  const entries = lines.flat().flatMap(({ entry }) => entry ?? []);
  return [...new Set(entries)].slice(0, MAX_WORDS);
}

function clip(context: CanvasRenderingContext2D, text: string, width: number): string {
  if (context.measureText(text).width <= width) return text;
  const characters = [...text];
  while (characters.length > 0 && context.measureText(`${characters.join("")}…`).width > width) characters.pop();
  return `${characters.join("")}…`;
}
