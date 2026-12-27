import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { iconMarkup, type IconName } from "../src/site/icons.ts";
import { PAGES } from "../src/site/pages.ts";
import { parseSections } from "../src/ui/markdown.ts";

const read = (path: string) => readFileSync(new URL(path, import.meta.url), "utf8");

test("every page has a file that takes the shared head, header, and footer", () => {
  for (const { path } of PAGES) {
    const html = read(`../${path}index.html`);
    for (const slot of ["head", "header", "footer"]) assert.ok(html.includes(`<!-- ${slot} -->`), `${path}: ${slot}`);
    assert.equal(html.match(/<h1/g)?.length ?? 0, path === "learn/" ? 0 : 1, `${path}: one main heading`);
  }
});

test("every icon named in a page exists", () => {
  for (const { path } of PAGES) {
    for (const [, name] of read(`../${path}index.html`).matchAll(/\{icon (\w+)\}/g)) {
      assert.ok(!iconMarkup(name as IconName).includes("undefined"), `${path}: ${name}`);
    }
  }
});

test("the reference is parsed with its lists and tables", () => {
  const sections = parseSections(read("../../docs/SPEC.md"));
  const functions = sections.find(({ title }) => title === "Fungsi bawaan");
  const table = functions?.blocks[0];
  assert.equal(table?.type, "table");
  assert.deepEqual(table?.type === "table" && table.header, ["Fungsi", "Hasil"]);
  assert.equal(table?.type === "table" && table.rows.length, 5);
  const syntax = sections.find(({ title }) => title === "Teks program");
  assert.deepEqual(syntax?.blocks[0]?.type === "list" && syntax.blocks[0].ordered, false);
});
