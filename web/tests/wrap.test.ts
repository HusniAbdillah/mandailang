import assert from "node:assert/strict";
import { test } from "node:test";

import { type Piece, wrapLine } from "../src/share/wrap.ts";

const line = (...texts: string[]): Piece[] => texts.map((text) => ({ kind: "plain", text }));
const rows = (tokens: Piece[], columns: number) => wrapLine(tokens, columns).map((row) => row.map(({ text }) => text).join(""));

test("a line that fits stays as it is", () => {
  assert.deepEqual(rows(line("a", " + ", "b"), 5), ["a + b"]);
  assert.deepEqual(rows([], 5), [""]);
});

test("a long line breaks between tokens and hangs under its indent", () => {
  assert.deepEqual(rows(line("  ", "tuliskon", " ", "barang"), 14), ["  tuliskon ", "      barang"]);
});

test("a token longer than a row is split, and nothing is lost", () => {
  const text = '"abcdefghijklmnopqrstuvwxyz"';
  const wrapped = rows(line(text), 10);
  assert.ok(wrapped.every((row) => row.length <= 10));
  assert.equal(wrapped.map((row) => row.trim()).join(""), text);
});

test("a long text breaks at a space", () => {
  assert.deepEqual(rows(line('"keluarga dari pihak"'), 16), ['"keluarga dari ', '    pihak"']);
});
