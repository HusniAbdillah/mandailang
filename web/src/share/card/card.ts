// Draws a program and its output as one image for social media: upright for
// stories and status updates, or wide for posts. A short program is written
// larger and stands in the middle; the lit roof of the home page follows it.

import { arrange, type CardContent } from "./fit.ts";
import { LAYOUTS, type Shape } from "./layout.ts";
import { drawBackground, drawCode, drawLogo, drawOutput } from "./paint.ts";
import { MONO, SANS } from "./style.ts";

// The image is only made on the editor page, one folder below the site root.
const LOGO_URL = "../logo.svg";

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
