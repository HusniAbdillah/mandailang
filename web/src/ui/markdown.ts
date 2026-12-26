// Renders the subset of Markdown that docs/TUTORIAL.md uses: headings,
// paragraphs, numbered lists, fenced code, `code`, *emphasis*, and links.

import { element } from "./dom.ts";

export interface Section {
  title: string;
  blocks: Block[];
}

type Block =
  | { type: "paragraph"; text: string }
  | { type: "list"; items: string[] }
  | { type: "fence"; info: string; code: string };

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
    } else if (/^\d+\. /.test(line)) {
      const items = [line.replace(/^\d+\. /, "")];
      while (/^\d+\. /.test(lines[i] ?? "")) items.push((lines[i++] ?? "").replace(/^\d+\. /, ""));
      blocks.push({ type: "list", items });
    } else {
      blocks.push({ type: "paragraph", text: line });
    }
  }
  return sections;
}

export function renderInline(text: string): Node[] {
  return text.split(/(`[^`]+`|\*[^*]+\*|\[[^\]]+\]\([^)]+\))/).map((part) => {
    if (part.startsWith("`")) return element("code", "", part.slice(1, -1));
    if (part.startsWith("*") && part.length > 2) return element("em", "", part.slice(1, -1));
    // Links point at repository files that the site does not serve.
    const link = /^\[([^\]]+)\]/.exec(part);
    return document.createTextNode(link?.[1] ?? part);
  });
}
