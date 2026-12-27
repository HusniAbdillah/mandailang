// A list of examples beside the program of the one being pointed at. Opening
// an example always leads to the editor, so the preview is only an extra, and
// small screens do without it.

import type { Example } from "../content/examples.ts";
import type { Tokenizer } from "../editor/tokens.ts";
import { codeView } from "./code-view.ts";
import { element } from "./dom.ts";

export interface ShowcaseGroup {
  title?: string;
  examples: readonly Example[];
}

/** `root` leads from the current page to the top of the site. */
export function showcase(groups: readonly ShowcaseGroup[], tokenizer: Tokenizer, root: string): HTMLElement {
  const list = element("div", "showcase-list");
  const preview = element("div", "showcase-preview");
  // The title names the link; the program would only be read out as noise.
  preview.ariaHidden = "true";
  let chosen: HTMLElement | undefined;

  function choose(row: HTMLElement, example: Example): void {
    if (row === chosen) return;
    chosen?.classList.remove("chosen");
    chosen = row;
    row.classList.add("chosen");
    preview.replaceChildren(codeView(example.code, tokenizer), ...origin(example));
  }

  for (const { title, examples } of groups) {
    if (title) list.append(element("h2", "", title));
    const rows = examples.map((example) => {
      const link = element("a", "", element("strong", "", example.title), element("span", "", example.about));
      link.href = `${root}editor/#contoh=${example.id}`;
      const row = element("li", "", link, ...origin(example));
      row.addEventListener("pointerenter", () => choose(row, example));
      link.addEventListener("focus", () => choose(row, example));
      if (!chosen) choose(row, example);
      return row;
    });
    list.append(element("ul", "", ...rows));
  }
  return element("div", "showcase", list, preview);
}

function origin(example: Example): HTMLElement[] {
  return example.origin ? [element("p", "caption", `Sumber: ${example.origin}`)] : [];
}
