// A warm light behind lists and text that shows the plain weaving there, like
// the slats of the roof on the home page. It follows the mouse. Where there is
// no mouse it follows the reader: it rests at the height where one reads, sways
// as the page scrolls, and marks the row it falls on with the class `read`.

import { prefersStillness } from "../site/start.ts";

/** Time in which the light covers about two thirds of the way to its aim. */
const LAG_MS = 110;

/** Direction and distance of the slats, as in styles/pointer-light.css. */
const SLATS = { angle: (118 * Math.PI) / 180, width: 30 };

/** How far down the window people read, as a share of its height. */
const READING_HEIGHT = 0.42;

/** Lights the page wherever the mouse or the reader is in one of `places`. */
export function followPointer(...places: HTMLElement[]): void {
  if (prefersStillness()) return;

  const light = document.createElement("div");
  light.className = "pointer-light";
  light.ariaHidden = "true";
  document.body.prepend(light);

  const aim = { x: 0, y: 0 };
  const at = { x: 0, y: 0 };
  let last = 0;
  let request = 0;
  let row: Element | undefined;

  function show(): void {
    light.style.setProperty("--x", `${at.x.toFixed(1)}px`);
    light.style.setProperty("--y", `${at.y.toFixed(1)}px`);
    // The weaving stays in its place on the page while the light moves over it.
    const across = at.x * Math.sin(SLATS.angle) - (at.y + scrollY) * Math.cos(SLATS.angle);
    light.style.setProperty("--shift", `${(-across % SLATS.width).toFixed(1)}px`);
  }

  function tick(now: number): void {
    const step = 1 - Math.exp(-Math.min(now - last, 50) / LAG_MS);
    last = now;
    at.x += (aim.x - at.x) * step;
    at.y += (aim.y - at.y) * step;
    const arrived = Math.hypot(aim.x - at.x, aim.y - at.y) < 0.3;
    request = arrived ? 0 : requestAnimationFrame(tick);
    show();
  }

  function shine(x: number, y: number): void {
    aim.x = x;
    aim.y = y;
    if (!light.classList.contains("on")) {
      // It lights up in its place instead of flying in from elsewhere.
      Object.assign(at, aim);
      light.classList.add("on");
    }
    if (request === 0) {
      last = performance.now();
      request = requestAnimationFrame(tick);
    }
  }

  function dim(): void {
    light.classList.remove("on");
  }

  function mark(next: Element | undefined): void {
    if (next === row) return;
    row?.classList.remove("read");
    row = next;
    row?.classList.add("read");
  }

  function followReader(): void {
    const y = innerHeight * READING_HEIGHT;
    const found = document.elementFromPoint(innerWidth / 2, y);
    const place = found && places.find((candidate) => candidate.contains(found));
    if (!place) {
      mark(undefined);
      dim();
      return;
    }
    // Between two rows the last one stays marked.
    const next = found.closest("li, article, section");
    if (next && next !== place && place.contains(next)) mark(next);
    shine(innerWidth * (0.5 + 0.3 * Math.sin(scrollY / 420)), y);
  }

  for (const place of places) {
    place.addEventListener("pointermove", ({ clientX, clientY, pointerType }) => {
      if (pointerType === "mouse") shine(clientX, clientY);
    });
    place.addEventListener("pointerleave", ({ pointerType }) => {
      if (pointerType === "mouse") dim();
    });
  }

  const hasMouse = matchMedia("(hover: hover) and (pointer: fine)").matches;
  const scrolled = hasMouse ? () => light.classList.contains("on") && show() : followReader;
  addEventListener("scroll", scrolled, { passive: true });
  if (!hasMouse) {
    addEventListener("resize", followReader);
    requestAnimationFrame(followReader);
  }
}
