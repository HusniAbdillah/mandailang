import assert from "node:assert/strict";
import { test } from "node:test";

import { fromHash, toHash } from "../src/share/link.ts";

test("a program survives the trip through a link", () => {
  for (const source of ["", 'suratkon "Horas"\n', "# ᯄᯬᯒᯚ᯲ ÿ?>~\n".repeat(50)]) {
    const hash = toHash(source);
    assert.match(hash, /^#kode=[\w-]*$/);
    assert.equal(fromHash(hash), source);
  }
});

test("other and damaged hashes are ignored", () => {
  for (const hash of ["", "#", "#bagian", "#kode=%%%", "#kode=_w"]) {
    assert.equal(fromHash(hash), undefined);
  }
});
