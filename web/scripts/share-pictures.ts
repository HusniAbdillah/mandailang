// Draws the picture that apps show with a link to a page: the lit roof of the
// home page beside two lines about the page.

import { roofPicture } from "../src/ornament/roof-light.ts";
import { COLORS, SANS } from "../src/share/card/style.ts";
import { PAGES, pictureOf } from "../src/site/pages.ts";
import { byId, element } from "../src/ui/dom.ts";

const WIDTH = 1200;
const HEIGHT = 630;
const MARGIN = 64;
const LOGO_HEIGHT = 58;
const TITLE_SIZE = 78;

const place = byId("pictures", HTMLElement);
const logo = new Image();
logo.src = "/logo.svg";
await Promise.all([logo.decode(), ...[400, 600].map((weight) => document.fonts.load(`${weight} 40px ${SANS}`))]);

for (const page of PAGES) {
  const canvas = draw(page.picture);
  const name = pictureOf(page).replace("share/", "");
  canvas.id = name;
  const link = element("a", "", canvas);
  link.download = name;
  link.href = canvas.toDataURL("image/jpeg", 0.88);
  place.append(link);
}
document.body.dataset["ready"] = "";

function draw(title: readonly string[]): HTMLCanvasElement {
  const canvas = element("canvas");
  canvas.width = WIDTH;
  canvas.height = HEIGHT;
  const context = canvas.getContext("2d");
  if (!context) throw new Error("This browser cannot draw on a canvas");
  context.fillStyle = COLORS.page;
  context.fillRect(0, 0, WIDTH, HEIGHT);
  const roof = roofPicture(WIDTH, HEIGHT, { x: 925, y: 120 }, 1.2);
  if (!roof) throw new Error("The roof needs WebGL");
  context.drawImage(roof, 0, 0);

  context.drawImage(logo, MARGIN, 56, (LOGO_HEIGHT * logo.naturalWidth) / logo.naturalHeight, LOGO_HEIGHT);
  context.fillStyle = COLORS.ink;
  context.font = `600 ${TITLE_SIZE}px ${SANS}`;
  context.letterSpacing = "-2.4px";
  title.forEach((line, index) => context.fillText(line, MARGIN, 318 + index * TITLE_SIZE * 1.08));
  context.fillStyle = COLORS.quiet;
  context.font = `400 32px ${SANS}`;
  context.letterSpacing = "0px";
  context.fillText("mandailang.pages.dev", MARGIN, HEIGHT - 66);
  return canvas;
}
