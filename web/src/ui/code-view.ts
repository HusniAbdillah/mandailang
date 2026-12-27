// Read-only code with the same annotations as the editor.

import type { Tokenizer } from "../editor/tokens.ts";
import { element } from "./dom.ts";

export function codeView(source: string, tokenizer: Tokenizer): HTMLElement {
  const block = element("pre", "code-view");
  for (const line of source.trimEnd().split("\n")) {
    const row = element("div", "code-line");
    for (const { kind, text, entry, gap } of tokenizer.line(line)) {
      const piece = element("span", `token-${kind}`, text);
      if (entry) piece.dataset.gloss = entry.indonesian;
      if (gap) piece.style.setProperty("--gap", `${gap}ch`);
      row.append(piece);
    }
    block.append(row);
  }
  return block;
}
