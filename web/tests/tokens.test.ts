import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { Tokenizer } from "../src/editor/tokens.ts";
import { Engine } from "../src/engine/wasm.ts";

const wasm = readFileSync(new URL("../src/engine/mandailang.wasm", import.meta.url));
const tokenizer = new Tokenizer(new Engine(new WebAssembly.Module(wasm)).about().glossary);

const brief = (line: string) =>
  tokenizer
    .line(line)
    .filter(({ kind }) => kind !== "plain")
    .map(({ kind, text, entry }) => [kind, text, entry?.indonesian].filter(Boolean).join(":"));

test("words of the language carry their meaning", () => {
  assert.deepEqual(brief("anggo  inda"), ["keyword:anggo  inda:jika tidak"]);
  assert.deepEqual(brief("anggo indah"), ["keyword:anggo:jika"]);
  assert.deepEqual(brief("baen x = tulisan(12)"), ["keyword:baen:buat", "builtin:tulisan:teks", "number:12"]);
});

test("text, comments, and plain names are left alone", () => {
  assert.deepEqual(brief('tuliskon "anggo \\" # x" # sidung'), [
    "keyword:tuliskon:tampilkan",
    'text:"anggo \\" # x"',
    "comment:# sidung",
  ]);
  assert.deepEqual(brief("tulisan = 1"), ["number:1"]);
  assert.deepEqual(brief('"belum ditutup'), ['text:"belum ditutup']);
});

test("values inside a text are code", () => {
  assert.deepEqual(brief('"a \\(tulisan((1) + b)) \\n)" + "\\(x)"'), [
    'text:"a ',
    "builtin:tulisan:teks",
    "number:1",
    'text: \\n)"',
    'text:"',
    'text:"',
  ]);
  assert.deepEqual(brief('"\\(m) # x" # y'), ['text:"', 'text: # x"', "comment:# y"]);
});

test("tokens always cover the whole line", () => {
  for (const line of ["", "   ", 'baen a = "x', "salolot i<=3 # y", "ᯄ @ é", '"\\(a)\\', '"\\((1)) x" ) "\\\\']) {
    assert.equal(tokenizer.line(line).map(({ text }) => text).join(""), line);
  }
});
