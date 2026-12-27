// A quiet button with an icon. On small screens only the icon shows, so the
// label is also the tooltip.

import type { IconName } from "../site/icons.ts";
import { element } from "./dom.ts";
import { icon } from "./icon.ts";

export function toolButton(name: IconName, label: string, onClick?: () => void): HTMLButtonElement {
  const button = element("button", "tool", icon(name), element("span", "tool-label", label));
  button.type = "button";
  button.title = label;
  if (onClick) button.addEventListener("click", onClick);
  return button;
}

/** A tool that stays on until it is pressed again. */
export function toggleButton(name: IconName, label: string, on: boolean, onToggle: (on: boolean) => void): HTMLButtonElement {
  const button = toolButton(name, label, () => onToggle(button.ariaPressed !== "true"));
  button.ariaPressed = String(on);
  return button;
}
