import assert from "node:assert/strict";
import { test } from "node:test";
import { MEANINGS } from "../src/ornament/bolang-meanings.ts";
import { MOTIFS, TILE_HEIGHT } from "../src/ornament/bolang.ts";

test("every motif is explained exactly once", () => {
  assert.deepEqual(MEANINGS.map(({ motif }) => motif).sort(), Object.keys(MOTIFS).sort());
});

test("motif paths are well formed and stay within the tile height", () => {
  for (const [id, { shapes }] of Object.entries(MOTIFS)) {
    for (const { path } of shapes) {
      assert.doesNotMatch(path, /NaN|undefined/, id);
      // H takes an x and V a y; M and L take both.
      for (const [, y] of path.matchAll(/(?:[ML]-?[\d.]+ |V)(-?[\d.]+)/g)) {
        assert.ok(Number(y) >= 0 && Number(y) <= TILE_HEIGHT, `${id}: ${y}`);
      }
    }
  }
});
