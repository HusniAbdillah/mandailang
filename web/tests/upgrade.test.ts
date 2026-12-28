import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

import { upgrade } from "../src/share/upgrade.ts";

test("replaced words are brought up to date", () => {
  assert.equal(
    upgrade('baen t = tutu\nanggo t dohot !gabus\n    suratkon surat(ginjang("ab")) + surat (acak(1, 6))\nsidung\nbaen n = angka("1")'),
    'baen t = botul\nanggo t dohot !sala\n    tuliskon tulisan(bahat("ab")) + tulisan (parbaeni(1, 6))\nsidung\nbaen n = angko("1")',
  );
});

test("the loop words of version 1.0.0 are replaced", () => {
  assert.equal(upgrade("satiop i : 1..=9\n    torus\n    honti\nsidung"), "satiop i : 1..=9\n    patorus\n    saima\nsidung");
  assert.equal(upgrade("baen honti = 1\nbaen saima = 2\ntuliskon honti + saima"), "baen honti_ = 1\nbaen saima_ = 2\ntuliskon honti_ + saima_");
});

test("text and comments keep their words", () => {
  assert.equal(
    upgrade('suratkon "tutu \\" surat(1)" # gabus angka(2)\nsuratkon "tutu'),
    'tuliskon "tutu \\" surat(1)" # gabus angka(2)\ntuliskon "tutu',
  );
});

test("names chosen by the author are kept", () => {
  for (const source of [
    "baen tutu = 1\ntuliskon tutu",
    "karejo surat(gabus)\n    mulak gabus\nsidung\ntuliskon surat(2)",
    "baen angka = [1, 2]\ntuliskon angka[0]",
    "karejo bahat(d)\n    mulak 1\nsidung\ntuliskon ginjang(2)",
  ]) {
    assert.equal(upgrade(source), source);
  }
});

test("names that became keywords get another spelling", () => {
  assert.equal(upgrade("baen sala = 0\nbaen sala_ = 1\nsala = sala + 1\nsuratkon sala"), "baen sala__ = 0\nbaen sala_ = 1\nsala__ = sala__ + 1\ntuliskon sala__");
});

test("names that new versions made keywords get another spelling", () => {
  assert.equal(upgrade("baen kosong = 0\nkosong = kosong + 1"), "baen kosong_ = 0\nkosong_ = kosong_ + 1");
  assert.equal(upgrade("baen hasil = kosong"), "baen hasil = kosong");
});

test("the keywords of 1.1 were free names in 1.0", () => {
  assert.equal(
    upgrade("baen a, cocok = 1, sala\nanggo cocok\n    tuliskon a\nsidung"),
    "baen a, cocok_ = 1, sala\nanggo cocok_\n    tuliskon a\nsidung",
  );
  assert.equal(upgrade("satiop ligi : 0..3\n    tuliskon ligi\nsidung"), "satiop ligi_ : 0..3\n    tuliskon ligi_\nsidung");
  assert.equal(upgrade("tuliskon gonti(d, karejo(totop): totop * 2)"), "tuliskon gonti(d, karejo(totop_): totop_ * 2)");
  assert.equal(upgrade("bontuk Tes(ulaki)\ntuliskon t.ulaki"), "bontuk Tes(ulaki_)\ntuliskon t.ulaki_");
});

test("default values are not taken for parameters", () => {
  for (const source of [
    "karejo f(a, b = [1, sala], c = g(2, kosong))\n    mulak kosong\nsidung",
    "ligi x\ncocok 1, 2\n    tuliskon kosong,\nsidung",
    "ulaki\n    x++\nsidung salolot x < 3 dohot botul",
  ]) {
    assert.equal(upgrade(source), source);
  }
});

test("current programs stay exactly as they are", () => {
  let checked = 0;
  for (const directory of ["../../examples/", "../../tests/programs/"]) {
    const folder = new URL(directory, import.meta.url);
    for (const file of readdirSync(folder).filter((name) => name.endsWith(".mdlg"))) {
      const source = readFileSync(new URL(file, folder), "utf8");
      assert.equal(upgrade(source), source, file);
      checked++;
    }
  }
  assert.ok(checked >= 15);
});
