// Colours tokens and puts the Indonesian meaning under Mandailing words.

import { type Extension, RangeSetBuilder } from "@codemirror/state";
import { Decoration, type DecorationSet, type EditorView, ViewPlugin, type ViewUpdate } from "@codemirror/view";

import type { Tokenizer } from "./tokens.ts";

export function annotations(tokenizer: Tokenizer): Extension {
  return ViewPlugin.fromClass(
    class {
      decorations: DecorationSet;

      constructor(view: EditorView) {
        this.decorations = decorate(view, tokenizer);
      }

      update(update: ViewUpdate): void {
        if (update.docChanged || update.viewportChanged) {
          this.decorations = decorate(update.view, tokenizer);
        }
      }
    },
    { decorations: (plugin) => plugin.decorations },
  );
}

function decorate(view: EditorView, tokenizer: Tokenizer): DecorationSet {
  const builder = new RangeSetBuilder<Decoration>();
  for (const { from, to } of view.visibleRanges) {
    let line = view.state.doc.lineAt(from);
    while (true) {
      for (const { kind, text, start, entry, gap } of tokenizer.line(line.text)) {
        if (kind === "plain") continue;
        const at = line.from + start;
        const attributes: Record<string, string> = {};
        if (entry) attributes["data-gloss"] = entry.indonesian;
        if (gap) attributes["style"] = `--gap: ${gap}ch`;
        builder.add(at, at + text.length, Decoration.mark({ class: `token-${kind}`, attributes }));
      }
      if (line.to >= to || line.number === view.state.doc.lines) break;
      line = view.state.doc.line(line.number + 1);
    }
  }
  return builder.finish();
}
