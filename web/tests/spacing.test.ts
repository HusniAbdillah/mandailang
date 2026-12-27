import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { labelColumns } from "../src/editor/spacing.ts";
import { type Token, Tokenizer } from "../src/editor/tokens.ts";
import { Engine } from "../src/engine/wasm.ts";

const wasm = readFileSync(new URL("../src/engine/mandailang.wasm", import.meta.url));
const { glossary } = new Engine(new WebAssembly.Module(wasm)).about();
const tokenizer = new Tokenizer(glossary);

const gaps = (line: string) => tokenizer.line(line).filter(({ gap }) => gap).map(({ text }) => text);

/** Where each meaning begins and ends, in columns. */
function meanings(tokens: Token[]): [number, number][] {
  const places: [number, number][] = [];
  let column = 0;
  for (const { text, entry, gap = 0 } of tokens) {
    column += gap;
    if (entry) places.push([column, column + labelColumns(entry.indonesian)]);
    column += [...text].length;
  }
  return places;
}

test("only words whose meanings would touch are moved apart", () => {
  assert.deepEqual(gaps('tuliskon "100!", bahat(tulisan(x))'), ["tulisan"]);
  assert.deepEqual(gaps("baen umur = 12"), []);
});

test("no two meanings touch, whichever functions are nested", () => {
  const calls = glossary.filter(({ kind }) => kind !== "keyword").map(({ word }) => word);
  for (const outer of calls) {
    for (const inner of calls) {
      const places = meanings(tokenizer.line(`mulak ${outer}(${inner}(x))`));
      places.forEach(([start], index) => {
        const before = places[index - 1];
        assert.ok(!before || start - before[1] > 0.5, `${outer}(${inner}(x))`);
      });
    }
  }
});
