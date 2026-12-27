// The browser build must behave exactly like the command line. Both are
// checked against tests/expected at the repository root.

import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { basename, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import { Engine } from "../src/engine/wasm.ts";

const root = fileURLToPath(new URL("../../", import.meta.url));
const wasmPath = join(root, "web/src/engine/mandailang.wasm");
const module = new WebAssembly.Module(readFileSync(wasmPath));
const SEED = 7n;

const programs = ["examples", "tests/programs", "tests/problems"].flatMap((directory) =>
  readdirSync(join(root, directory))
    .filter((file) => file.endsWith(".mdlg"))
    .map((file) => join(root, directory, file)),
);

function readLines(path: string): string[] {
  return existsSync(path) ? readFileSync(path, "utf8").trimEnd().split("\n") : [];
}

function run(source: string, input: string[], budget: number): string {
  const engine = new Engine(module);
  let output = "";
  let progress = engine.load(source, SEED);
  while (true) {
    output += progress.output;
    if (progress.status === "done") return output;
    if (progress.status === "failed") return `${output}--- error ---\n${progress.error?.text}\n`;
    if (progress.status === "needs-input") {
      const answer = input.shift();
      progress = answer === undefined ? engine.endInput() : engine.answer(answer);
    } else {
      progress = engine.run(budget);
    }
  }
}

for (const path of programs) {
  const name = basename(path, ".mdlg");
  test(`${name} matches the command line`, () => {
    const source = readFileSync(path, "utf8");
    const expected = readFileSync(join(root, "tests/expected", `${name}.out`), "utf8");
    const input = readLines(join(root, "tests/input", `${name}.in`));
    for (const budget of [10, 1_000_000]) {
      assert.equal(run(source, [...input], budget), expected);
    }
  });
}

test("every program was found", () => assert.ok(programs.length >= 70));

test("the download stays under 2 MB", () => assert.ok(statSync(wasmPath).size < 2_000_000));

test("a time limit stops an endless loop on its own line", () => {
  const engine = new Engine(module);
  engine.load("baen i = 0\nsalolot botul\n    i = i + 1\nsidung", SEED);
  assert.equal(engine.run(1000).status, "paused");
  const { status, error } = engine.timeOut(5);
  assert.equal(status, "failed");
  assert.equal(error?.code, "MDL007");
  assert.ok(error.line >= 2 && error.line <= 4);
});

test("huge texts cannot stretch a slice", () => {
  const engine = new Engine(module);
  const source = 'baen t = "xxxxxxxx"\nsalolot bahat(t) < 4000000\n    t = t + t\nsidung\nsalolot botul\n    baen u = t + t\nsidung';
  engine.load(source, SEED);
  while (engine.run(10_000).status === "paused") {
    const started = performance.now();
    engine.run(10_000);
    assert.ok(performance.now() - started < 250);
    if (performance.now() > 5000) break;
  }
});

test("a program cannot use up the device's memory", () => {
  const { memory } = new WebAssembly.Instance(module).exports as { memory: WebAssembly.Memory };
  assert.throws(() => memory.grow(16_384), RangeError);
});

test("deep recursion fails with an error instead of a crash", () => {
  const engine = new Engine(module);
  engine.load("karejo f(n)\n    mulak f(n + 1)\nsidung\ntuliskon f(0)", SEED);
  assert.equal(engine.run(1_000_000).error?.code, "MDL007");
});

test("a program can tell the time but not touch files", () => {
  const engine = new Engine(module);
  engine.load("tuliskon sannari() > 1700000000\nbaca(\"a.txt\")", SEED);
  const { output, error } = engine.run(1000);
  assert.equal(output, "botul\n");
  assert.equal(error?.code, "MDL010");
});

test("deeply nested source is refused instead of crashing", () => {
  const engine = new Engine(module);
  const { error } = engine.load(`tuliskon ${"(".repeat(5000)}1${")".repeat(5000)}`, SEED);
  assert.equal(error?.code, "MDL001");
});

test("tools return text or an error", () => {
  const engine = new Engine(module);
  assert.equal(engine.format("anggo botul\ntuliskon 1\nsidung").text, "anggo botul\n    tuliskon 1\nsidung\n");
  assert.equal(engine.format("anggo botul").error?.line, 1);
  assert.equal(engine.toBatakScript("horas"), "ᯄᯬᯒᯚ᯲");
});

test("about describes the language", () => {
  const about = new Engine(module).about();
  assert.equal(about.glossary.length, 70);
  assert.equal(about.poda.length, 5);
  assert.match(about.version, /^\d+\.\d+\.\d+$/);
});
