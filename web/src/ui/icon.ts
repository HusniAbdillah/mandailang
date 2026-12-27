// Icons as elements. The markup is our own constant, never user text.

import { type IconName, iconMarkup } from "../site/icons.ts";

export function icon(name: IconName): Element {
  const template = document.createElement("template");
  template.innerHTML = iconMarkup(name);
  const svg = template.content.firstElementChild;
  if (!svg) throw new Error(`There is no icon named ${name}`);
  return svg;
}
