// Splits a line of MandaiLang into coloured, translated pieces. The real lexer
// lives in the Rust core; this one only has to be good enough for display, and
// it never fails, because people look at half-typed programs too.

import type { GlossaryEntry } from "../engine/wasm.ts";

export type TokenKind = "keyword" | "builtin" | "text" | "number" | "comment" | "plain";

export interface Token {
  kind: TokenKind;
  text: string;
  /** Offset in the line. */
  start: number;
  /** Set for words of the language. */
  entry?: GlossaryEntry;
}

const PIECES =
  /(?<comment>#.*)|(?<text>"(?:[^"\\]|\\.)*"?)|(?<number>\d+(?:\.\d+)?)|(?<word>anggo[ \t]+inda(?![\p{L}\p{N}_])|[\p{L}_][\p{L}\p{N}_]*)/gu;

export class Tokenizer {
  readonly #entries: Map<string, GlossaryEntry>;

  constructor(glossary: readonly GlossaryEntry[]) {
    this.#entries = new Map(glossary.map((entry) => [entry.word, entry]));
  }

  /** Covers the whole line; gaps between pieces become `plain` tokens. */
  line(line: string): Token[] {
    const tokens: Token[] = [];
    let end = 0;
    for (const match of line.matchAll(PIECES)) {
      if (match.index > end) {
        tokens.push({ kind: "plain", text: line.slice(end, match.index), start: end });
      }
      end = match.index + match[0].length;
      tokens.push(this.#classify(match, line.slice(end)));
    }
    if (end < line.length) tokens.push({ kind: "plain", text: line.slice(end), start: end });
    return tokens;
  }

  #classify(match: RegExpExecArray, rest: string): Token {
    const text = match[0];
    const start = match.index;
    const groups = match.groups ?? {};
    if (groups.comment !== undefined) return { kind: "comment", text, start };
    if (groups.text !== undefined) return { kind: "text", text, start };
    if (groups.number !== undefined) return { kind: "number", text, start };

    const entry = this.#entries.get(text.replace(/\s+/, " "));
    if (entry?.kind === "keyword") return { kind: "keyword", text, start, entry };
    // Built-in names are ordinary names unless they are called.
    if (entry && /^\s*\(/.test(rest)) return { kind: "builtin", text, start, entry };
    return { kind: "plain", text, start };
  }
}
