// The words, rules, and lessons as plain HTML, for readers and search engines
// that do not run JavaScript. With JavaScript the pages show a richer version.

import { readFileSync } from "node:fs";

import { Engine } from "../engine/wasm.ts";
import { type Block, parseSections } from "../ui/markdown.ts";

const read = (path: string): Buffer => readFileSync(new URL(path, import.meta.url));

const escape = (text: string): string =>
  text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");

function inline(text: string): string {
  return escape(text)
    .replace(/`([^`]+)`/g, "<code>$1</code>")
    .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1")
    .replace(/\*([^*]+)\*/g, "<em>$1</em>");
}

function block(content: Block): string {
  switch (content.type) {
    case "heading":
      return `<h3>${inline(content.text)}</h3>`;
    case "paragraph":
      return `<p>${inline(content.text)}</p>`;
    case "fence":
      return `<pre>${escape(content.code)}</pre>`;
    case "list": {
      const tag = content.ordered ? "ol" : "ul";
      return `<${tag}>${content.items.map((item) => `<li>${inline(item)}</li>`).join("")}</${tag}>`;
    }
    case "table": {
      const rows = [content.header, ...content.rows];
      return `<table>${rows.map((row) => `<tr>${row.map((cell) => `<td>${inline(cell)}</td>`).join("")}</tr>`).join("")}</table>`;
    }
  }
}

function document(path: string): string {
  return parseSections(read(path).toString("utf8"))
    .map(({ title, blocks }) => `<h2>${inline(title)}</h2>${blocks.map(block).join("")}`)
    .join("");
}

function dictionary(): string {
  const engine = new Engine(new WebAssembly.Module(new Uint8Array(read("../engine/mandailang.wasm"))));
  const words = engine.about().glossary.map(
    ({ word, literal, usage, example, source }) =>
      `<dt>${escape(word)}</dt><dd>${escape(literal)}. ${escape(usage)} <code>${escape(example)}</code>${source ? ` Sumber: ${escape(source)}` : ""}</dd>`,
  );
  return `<dl>${words.join("")}</dl>`;
}

const TEXTS: Record<string, () => string> = {
  dictionary,
  lessons: () => `<h1>Belajar MandaiLang</h1>${document("../../../docs/TUTORIAL.md")}`,
  reference: () => document("../../../docs/SPEC.md"),
};

/** The text called `name`, shown only without JavaScript. */
export function plainText(name: string): string {
  const text = TEXTS[name];
  if (!text) throw new Error(`there is no text called ${name}`);
  return `<noscript>${text()}</noscript>`;
}
