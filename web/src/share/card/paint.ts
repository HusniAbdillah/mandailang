// Draws the parts of the image: the lit roof, the logo, and the two windows.

import { roofPicture } from "../../ornament/roof-light.ts";
import { codeRow, type FittedCode, OUTPUT_ROW } from "./fit.ts";
import { type Box, type Frame, GAP, type Layout, LOGO_HEIGHT, PADDING } from "./layout.ts";
import { COLORS, MONO, SANS, TOKEN_COLORS } from "./style.ts";

const ADDRESS = "mandailang.pages.dev";

export function drawBackground(context: CanvasRenderingContext2D, { width, height, roofScale }: Layout, { apex }: Frame): void {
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

export function drawLogo(context: CanvasRenderingContext2D, logo: HTMLImageElement, { width, room, centred }: Layout, frame: Frame): void {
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

export function drawCode(context: CanvasRenderingContext2D, { rows, rest, size }: FittedCode, box: Box): void {
  drawWindow(context, box);
  let y = box.y + PADDING + size;
  for (const row of rows) {
    let x = box.x + PADDING;
    for (const { kind, text, entry, gap = 0 } of row) {
      context.font = `${entry ? 500 : 400} ${size}px ${MONO}`;
      x += gap * context.measureText("0").width;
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

export function drawOutput(context: CanvasRenderingContext2D, lines: string[], size: number, box: Box): void {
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
