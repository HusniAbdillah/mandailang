// What the pages share when they start: the loading engine, and a readable
// message when it cannot be loaded.

import { type Language, loadLanguage } from "../engine/load.ts";
import { element } from "../ui/dom.ts";

const FAILED =
  "MandaiLang gagal dimuat. Periksa koneksimu, lalu muat ulang halaman ini. Kalau tetap gagal, coba browser versi terbaru.";

/** Runs the part of a page that needs the engine; `place` shows a failure. */
export function withLanguage(place: HTMLElement, render: (language: Language) => void): void {
  loadLanguage()
    .then((language) => {
      render(language);
      place.classList.add("loaded");
    })
    .catch((error: unknown) => {
      console.error(error);
      place.replaceChildren(element("p", "load-error", FAILED));
    });
}

/** Runs `begin` once the page is really shown: it may have been prepared in advance. */
export function whenShown(begin: () => void): void {
  const page = document as Document & { prerendering?: boolean };
  if (page.prerendering) document.addEventListener("prerenderingchange", begin, { once: true });
  else begin();
}

export const prefersStillness = (): boolean => matchMedia("(prefers-reduced-motion: reduce)").matches;
