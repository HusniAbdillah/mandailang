// One short message at a time, optionally with an action.

import { button, byId, element } from "./dom.ts";

const VISIBLE_MS = 6000;
let timer: number | undefined;

export function toast(message: string, action?: { label: string; run: () => void }): void {
  const region = byId("toast", HTMLElement);
  const hide = () => region.replaceChildren();
  const box = element("div", "toast", element("span", "", message));
  if (action) {
    box.append(
      button(action.label, () => {
        hide();
        action.run();
      }),
    );
  }
  region.replaceChildren(box);
  clearTimeout(timer);
  timer = window.setTimeout(hide, VISIBLE_MS);
}
