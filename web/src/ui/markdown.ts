// Renders the subset of Markdown that docs/TUTORIAL.md and docs/SPEC.md use:
// second- and third-level headings, paragraphs, lists, tables, fenced code, `code`,
// *emphasis*, and links.

import { element, externalLink } from "./dom.ts";

export interface Section {
  title: string;
  blocks: Block[];
}

export type Block =
  | { type: "heading"; text: string }
  | { type: "paragraph"; text: string }
  | { type: "list"; ordered: boolean; items: string[] }
  | { type: "table"; header: string[]; rows: string[][] }
  | { type: "fence"; info: string; code: string };

const ITEM = /^(?:\d+\.|-) /;

function cells(row: string): string[] {
  const inner = row.replace(/^\||\|\s*$/g, "");
  return inner.split(/(?<!\\)\|/).map((cell) => cell.trim().replaceAll("\\|", "|"));
}

/** Splits a document at its second-level headings and drops what precedes them. */
export function parseSections(markdown: string): Section[] {
  const sections: Section[] = [];
  const lines = markdown.replaceAll("\r\n", "\n").split("\n");
  let i = 0;
  while (i < lines.length) {
    const line = lines[i++] ?? "";
    if (line.startsWith("## ")) {
      sections.push({ title: line.slice(3).trim(), blocks: [] });
      continue;
    }
    const blocks = sections.at(-1)?.blocks;
    if (!blocks || !line.trim()) continue;

    if (line.startsWith("```")) {
      const code: string[] = [];
      while (i < lines.length && !lines[i]?.startsWith("```")) code.push(lines[i++] ?? "");
      i++;
      blocks.push({ type: "fence", info: line.slice(3).trim(), code: code.join("\n") });
    } else if (line.startsWith("### ")) {
      blocks.push({ type: "heading", text: line.slice(4).trim() });
    } else if (ITEM.test(line)) {
      const items = [line.replace(ITEM, "")];
      while (ITEM.test(lines[i] ?? "")) items.push((lines[i++] ?? "").replace(ITEM, ""));
      blocks.push({ type: "list", ordered: !line.startsWith("- "), items });
    } else if (line.startsWith("|")) {
      const rows = [cells(line)];
      while (lines[i]?.startsWith("|")) rows.push(cells(lines[i++] ?? ""));
      // The second row only draws the rule under the header.
      const [header = [], , ...body] = rows;
      blocks.push({ type: "table", header, rows: body });
    } else {
      blocks.push({ type: "paragraph", text: line });
    }
  }
  return sections;
}

/** Where the documents that the text links to can be read. */
const DOCUMENTS: Record<string, string> = {
  "SPEC.md": "../reference/",
  "VOCABULARY.md": "../dictionary/",
  "DECISIONS.md": "https://github.com/mandailang/mandailang/blob/main/docs/DECISIONS.md",
};

export function renderInline(text: string): Node[] {
  return text.split(/(`[^`]+`|\*[^*]+\*|\[[^\]]+\]\([^)]+\))/).map((part) => {
    if (part.startsWith("`")) return element("code", "", part.slice(1, -1));
    if (part.startsWith("*") && part.length > 2) return element("em", "", part.slice(1, -1));
    const [, label, target = ""] = /^\[([^\]]+)\]\(([^)]+)\)$/.exec(part) ?? [];
    if (label === undefined) return document.createTextNode(part);
    const address = target.startsWith("#") ? target : DOCUMENTS[target];
    if (address === undefined) return document.createTextNode(label);
    if (address.startsWith("https:")) return externalLink(label, address);
    const link = element("a", "", label);
    link.href = address;
    return link;
  });
}

/** Everything but fenced code, which each page presents in its own way. */
export function renderBlock(block: Exclude<Block, { type: "fence" }>): HTMLElement {
  switch (block.type) {
    case "heading":
      return element("h3", "", ...renderInline(block.text));
    case "paragraph":
      return element("p", "", ...renderInline(block.text));
    case "list":
      return element(
        block.ordered ? "ol" : "ul",
        "",
        ...block.items.map((item) => element("li", "", ...renderInline(item))),
      );
    case "table": {
      const row = (tag: "th" | "td") => (texts: string[]) =>
        element("tr", "", ...texts.map((text) => element(tag, "", ...renderInline(text))));
      const table = element(
        "table",
        "",
        element("thead", "", row("th")(block.header)),
        element("tbody", "", ...block.rows.map(row("td"))),
      );
      return element("div", "table-scroll", table);
    }
  }
}
