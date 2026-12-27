// Indentation and completion.

import { autocompletion, type CompletionContext, type CompletionResult } from "@codemirror/autocomplete";
import { indentOnInput, indentService, indentUnit } from "@codemirror/language";
import { EditorState, type Extension } from "@codemirror/state";

import type { GlossaryEntry } from "../engine/wasm.ts";

const UNIT = "    ";
const OPENS_BLOCK = /^\s*(anggo|salolot|satiop|karejo|cubo)(?![\p{L}\p{N}_])/u;
/** The name after `anggo sala` must not be the beginning of `dohot` or `sanga`. */
const CLOSES_BLOCK =
  /^\s*(sidung|anggo\s+inda|anggo\s+sala\s+(?!(?:do?h?o?t?|sa?n?g?a?)(?![\p{L}\p{N}_]))[\p{L}_][\p{L}\p{N}_]*)\s*(#.*)?$/u;
const OPENS_BRACKET = /[([{]\s*(#.*)?$/;
const CLOSES_BRACKET = /^\s*[)\]}]/;

const indentation = indentService.of((context, position) => {
  const line = context.state.doc.lineAt(position);
  let above = line.number - 1;
  while (above > 0 && !context.state.doc.line(above).text.trim()) above--;
  if (above === 0) return 0;

  const previous = context.state.doc.line(above).text;
  const level = context.lineIndent(context.state.doc.line(above).from);
  const text = context.textAfterPos(position);
  const deeper = OPENS_BLOCK.test(previous) || OPENS_BRACKET.test(previous) ? UNIT.length : 0;
  const shallower = CLOSES_BLOCK.test(text) || CLOSES_BRACKET.test(text) ? UNIT.length : 0;
  return Math.max(0, level + deeper - shallower);
});

/** Re-indents as soon as the word that closes a block is complete. */
const reindent = EditorState.languageData.of(() => [{ indentOnInput: CLOSES_BLOCK }]);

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
  return [
    indentUnit.of(UNIT),
    indentation,
    reindent,
    indentOnInput(),
    autocompletion({ override: [completions(glossary)], icons: false }),
  ];
}
