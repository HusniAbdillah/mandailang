import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { LEAVES, RECORDED, read, withMessage } from "../src/content/leaf-message.ts";

const program = readFileSync(new URL("../../examples/leaf-language.mdlg", import.meta.url), "utf8").replaceAll("\r\n", "\n");
const pick = (...names: string[]) => names.flatMap((name) => LEAVES.filter((leaf) => leaf.name === name));

test("the leaves on the page are those of the example program", () => {
  for (const { name, word, meaning } of LEAVES) {
    assert.ok(program.includes(`    "${name}": "${word}"`), name);
    assert.ok(program.includes(`    "${word}": "${meaning}"`), word);
  }
});

test("a message is read leaf by leaf, in its order", () => {
  assert.deepEqual(read(pick("sitata", "podom-podom")), { words: "hita modom", meaning: "kita tidur", recorded: false });
  assert.deepEqual(read([]), { words: "", meaning: "", recorded: false });
});

test("only the recorded order gives the recorded sentence", () => {
  assert.equal(read(pick(...RECORDED.leaves)).words, RECORDED.reading);
  assert.equal(read(pick(...RECORDED.leaves).reverse()).recorded, false);
});

test("the editor opens with the message of the reader", () => {
  assert.equal(withMessage(program, pick(...RECORDED.leaves)), program);
  assert.ok(withMessage(program, pick("pau", "sitata")).includes('\nbaen pesan = ["pau", "sitata"]\n'));
});
