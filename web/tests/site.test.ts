import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { iconMarkup, type IconName } from "../src/site/icons.ts";
import { PAGES, pictureOf } from "../src/site/pages.ts";
import { plainText } from "../src/site/plain-text.ts";
import { breadcrumbs, sitemap, structuredData } from "../src/site/search-engines.ts";
import { parseSections } from "../src/ui/markdown.ts";

const read = (path: string) => readFileSync(new URL(path, import.meta.url), "utf8");

test("every page has a file that takes the shared head, header, and footer", () => {
  for (const { path } of PAGES) {
    const html = read(`../${path}index.html`);
    for (const slot of ["head", "header", "footer"]) assert.ok(html.includes(`<!-- ${slot} -->`), `${path}: ${slot}`);
    assert.equal(html.match(/<h1/g)?.length ?? 0, path === "learn/" ? 0 : 1, `${path}: one main heading`);
  }
});

test("the install page offers what the release workflow builds", () => {
  const workflow = read("../../.github/workflows/release.yml");
  const page = read("../install/index.html");
  for (const [, target] of workflow.matchAll(/target: ([\w-]+-(?:windows|apple|linux)-?[\w-]*)/g)) {
    // The shell fills in the processor where one command serves two.
    const system = target?.replace(/^[^-]+-/, "");
    assert.match(page, new RegExp(`mandailang-\\{version\\}-(x86_64|\\$\\([^)]*\\))-${system}\\.(zip|tar\\.gz)`), target);
  }
});

test("every page has a picture for the apps that show its link", () => {
  for (const page of PAGES) {
    const picture = readFileSync(new URL(`../public/${pictureOf(page)}`, import.meta.url));
    // The start of a baseline frame, then its height and width.
    const frame = picture.indexOf(Buffer.from([0xff, 0xc0]));
    assert.deepEqual([picture.readUInt16BE(frame + 7), picture.readUInt16BE(frame + 5)], [1200, 630], page.path);
    assert.ok(picture.length < 300_000, `${page.path}: WhatsApp leaves out larger pictures`);
  }
});

test("every page but the first tells its place in the site", () => {
  for (const page of PAGES.filter(({ path }) => path)) {
    const data = JSON.parse(breadcrumbs(page).replace(/<[^>]*>/g, ""));
    assert.deepEqual(data.itemListElement[1], {
      "@type": "ListItem",
      position: 2,
      name: page.menu,
      item: `https://mandailang.pages.dev/${page.path}`,
    });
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
  assert.deepEqual(functions?.blocks[0], { type: "heading", text: "Semua jenis" });
  const table = functions?.blocks[1];
  assert.equal(table?.type, "table");
  assert.deepEqual(table?.type === "table" && table.header, ["Fungsi", "Hasil"]);
  assert.equal(table?.type === "table" && table.rows.length, 6);
  const operators = sections.find(({ title }) => title === "Operator")?.blocks.find(({ type }) => type === "table");
  assert.ok(operators?.type === "table" && operators.rows.some(([sign]) => sign === "`|`"), "a cell may hold a |");
  const syntax = sections.find(({ title }) => title === "Teks program");
  assert.deepEqual(syntax?.blocks[0]?.type === "list" && syntax.blocks[0].ordered, false);
});

test("the words, rules, and lessons can be read without JavaScript", () => {
  const dictionary = plainText("dictionary");
  for (const word of ["baen", "tuliskon", "satiop"]) assert.ok(dictionary.includes(`<dt>${word}</dt>`), word);
  assert.ok(plainText("reference").includes("<h2>Fungsi bawaan</h2>"));
  assert.ok(plainText("lessons").includes("<h1>Belajar MandaiLang</h1>"));
  assert.throws(() => plainText("poem"));
});

test("search engines find every page and one description of the language", () => {
  const map = sitemap();
  for (const { path } of PAGES) assert.ok(map.includes(`<loc>https://mandailang.pages.dev/${path}</loc>`), path);
  const titles = PAGES.map(({ title }) => title);
  assert.equal(new Set(titles).size, titles.length, "every title is different");
  for (const { path, title, description } of PAGES) {
    assert.ok(title.length <= 60, `${path}: the title fits in a search result`);
    assert.ok(description.length >= 60 && description.length <= 160, `${path}: ${description.length} letters`);
  }
  const json = /<script[^>]*>(.*)<\/script>/.exec(structuredData("Tentang <bahasa>"))?.[1] ?? "";
  assert.equal(JSON.parse(json)["@graph"][1].description, "Tentang <bahasa>");
});
