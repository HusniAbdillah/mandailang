// Indents a line after the one above it, the way `mdl fmt` does.

import { indentOnInput, indentService, indentUnit } from "@codemirror/language";
import { EditorState, type Extension } from "@codemirror/state";

const UNIT = "    ";
/** Inside brackets, `anggo x: 1` is a value and opens nothing. */
const OPENS_BLOCK = /^\s*(anggo(?![^"#{(]*:)|ligi|cocok|salolot|ulaki|satiop|karejo|cubo)(?![\p{L}\p{N}_])/u;
/** The name after `anggo sala` must not be the beginning of `dohot` or `sanga`. */
const CLOSES_BLOCK =
  /^\s*(sidung(\s+salolot\b.*)?|cocok\b.*|anggo\s+inda(\s+anggo\b.*)?|anggo\s+sala\s+(?!(?:do?h?o?t?|sa?n?g?a?)(?![\p{L}\p{N}_]))[\p{L}_][\p{L}\p{N}_]*)\s*(#.*)?$/u;
const OPENS_BRACKET = /[([{]\s*(#.*)?$/;
const CLOSES_BRACKET = /^\s*[)\]}]/;

const service = indentService.of((context, position) => {
  const { doc } = context.state;
  const line = doc.lineAt(position);
  // Enter asks before the line is broken: what is left of the cursor then is
  // the line above.
  const breaks = context.simulatedBreak === position;
  let above = breaks ? line.number : line.number - 1;
  let previous = breaks ? line.text.slice(0, position - line.from) : "";
  while (!previous.trim()) {
    if (above === 0) return 0;
    if (!breaks || above < line.number) previous = doc.line(above).text;
    if (!previous.trim()) above--;
  }

  const level = context.lineIndent(doc.line(above).from);
  const text = context.textAfterPos(position);
  const deeper = OPENS_BLOCK.test(previous) || OPENS_BRACKET.test(previous) ? UNIT.length : 0;
  const shallower = CLOSES_BLOCK.test(text) || CLOSES_BRACKET.test(text) ? UNIT.length : 0;
  return Math.max(0, level + deeper - shallower);
});

/** Re-indents as soon as the word that closes a block is complete. */
const reindent = EditorState.languageData.of(() => [{ indentOnInput: CLOSES_BLOCK }]);

export function indentation(): Extension {
  return [indentUnit.of(UNIT), service, reindent, indentOnInput()];
}
