import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

import { getIndentation, IndentContext } from "@codemirror/language";
import { EditorState } from "@codemirror/state";

import { indentation } from "../src/editor/indentation.ts";

const open = (doc: string) => EditorState.create({ doc, extensions: indentation() });

/** The indent of the line that Enter makes at the `|`. */
function afterEnter(marked: string): number | null {
  const position = marked.indexOf("|");
  const state = open(marked.replace("|", ""));
  return getIndentation(new IndentContext(state, { simulateBreak: position }), position);
}

test("Enter goes one level deeper after a line that opens a block", () => {
  for (const line of ["anggo x > 1", "anggo inda", "satiop i : 0..3", "ulaki", "cubo", "ligi x", "cocok 1, 2", "baen d = ["]) {
    assert.equal(afterEnter(`${line}|`), 4, line);
    assert.equal(afterEnter(`cubo\n    ${line}|`), 8, line);
  }
});

test("Enter keeps the level after any other line", () => {
  for (const line of ["x++", "tuliskon x,", "sidung", "sidung salolot x < 3", "# cubo"]) {
    assert.equal(afterEnter(`${line}|`), 0, line);
    assert.equal(afterEnter(`cubo\n    ${line}|`), 4, line);
  }
  assert.equal(afterEnter("|cubo"), 0);
  assert.equal(afterEnter("cubo\n\n|"), 4);
  assert.equal(afterEnter("cubo\n    x = 1|\nsidung"), 4);
});

test("every line of the examples keeps its indent", () => {
  let checked = 0;
  for (const directory of ["../../examples/", "../../tests/programs/"]) {
    const folder = new URL(directory, import.meta.url);
    for (const file of readdirSync(folder).filter((name) => name.endsWith(".mdlg"))) {
      const state = open(readFileSync(new URL(file, folder), "utf8").replaceAll("\r\n", "\n"));
      for (let number = 1; number <= state.doc.lines; number++) {
        const { from, text } = state.doc.line(number);
        if (!text.trim()) continue;
        assert.equal(getIndentation(state, from), text.length - text.trimStart().length, `${file}:${number}`);
        checked++;
      }
    }
  }
  assert.ok(checked > 500);
});
