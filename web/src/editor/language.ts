// Completion, and what else the editor knows about the language.

import { autocompletion, type CompletionContext, type CompletionResult } from "@codemirror/autocomplete";
import type { Extension } from "@codemirror/state";

import type { GlossaryEntry } from "../engine/wasm.ts";
import { indentation } from "./indentation.ts";

function completions(glossary: readonly GlossaryEntry[]) {
  const options = glossary.map((entry) => ({
    label: entry.word,
    detail: entry.indonesian,
    info: entry.usage,
    type: entry.kind,
  }));
  return (context: CompletionContext): CompletionResult | null => {
    const word = context.matchBefore(/[\p{L}_][\p{L}\p{N}_]*/u);
    if (!word || (word.text.length < 2 && !context.explicit)) return null;
    // Offering a finished word would only make Enter need a second press.
    if (options.some((option) => option.label === word.text)) return null;
    const before = context.state.doc.lineAt(word.from).text.slice(0, word.from - context.state.doc.lineAt(word.from).from);
    const inComment = before.includes("#");
    const inText = (before.match(/"/g)?.length ?? 0) % 2 === 1;
    return inComment || inText ? null : { from: word.from, options };
  };
}

export function language(glossary: readonly GlossaryEntry[]): Extension {
  return [indentation(), autocompletion({ override: [completions(glossary)], icons: false })];
}
