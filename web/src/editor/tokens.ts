// Splits a line of MandaiLang into coloured, translated pieces. The real lexer
// lives in the Rust core; this one only has to be good enough for display, and
// it never fails, because people look at half-typed programs too.

import type { GlossaryEntry } from "../engine/wasm.ts";
import { spaceMeanings } from "./spacing.ts";

export type TokenKind = "keyword" | "builtin" | "text" | "number" | "comment" | "plain";

export interface Token {
  kind: TokenKind;
  text: string;
  /** Offset in the line. */
  start: number;
  /** Set for words of the language. */
  entry?: GlossaryEntry;
  /** Room to leave before the word when meanings are shown, in columns. */
  gap?: number;
}

const PIECES =
  /(?<comment>#.*)|(?<quote>")|(?<number>\d+(?:\.\d+)?)|(?<word>anggo[ \t]+inda(?![\p{L}\p{N}_])|[\p{L}_][\p{L}\p{N}_]*)|(?<bracket>[()])/gu;

/** Text up to its closing quote, or to a `\(` that begins a value in it. */
const TEXT = /(?:[^"\\]|\\[^(]|\\$)*(?<end>"|\\\(|$)/uy;

export class Tokenizer {
  readonly #entries: Map<string, GlossaryEntry>;

  constructor(glossary: readonly GlossaryEntry[]) {
    this.#entries = new Map(glossary.map((entry) => [entry.word, entry]));
  }

  /** Covers the whole line; gaps between pieces become `plain` tokens. */
  line(line: string): Token[] {
    const tokens: Token[] = [];
    // For every value inside a text: how many brackets of its own are open.
    const values: number[] = [];
    let end = 0;

    const readText = (start: number, from: number): void => {
      TEXT.lastIndex = from;
      const match = TEXT.exec(line);
      const opens = match?.groups?.end === "\\(";
      end = TEXT.lastIndex - (opens ? 2 : 0);
      if (end > start) tokens.push({ kind: "text", text: line.slice(start, end), start });
      if (!opens) return;
      tokens.push({ kind: "plain", text: "\\(", start: end });
      end += 2;
      values.push(0);
    };

    PIECES.lastIndex = 0;
    for (let match = PIECES.exec(line); match; match = PIECES.exec(line)) {
      if (match.index > end) {
        tokens.push({ kind: "plain", text: line.slice(end, match.index), start: end });
      }
      end = match.index + match[0].length;
      const depth = values.at(-1);
      if (match.groups?.quote !== undefined) {
        readText(match.index, end);
      } else if (match[0] === ")" && depth === 0) {
        tokens.push({ kind: "plain", text: ")", start: match.index });
        values.pop();
        readText(end, end);
      } else {
        if (match.groups?.bracket !== undefined && depth !== undefined) {
          values[values.length - 1] = depth + (match[0] === "(" ? 1 : -1);
        }
        tokens.push(this.#classify(match, line.slice(end)));
      }
      PIECES.lastIndex = end;
    }
    if (end < line.length) tokens.push({ kind: "plain", text: line.slice(end), start: end });
    return spaceMeanings(tokens);
  }

  #classify(match: RegExpExecArray, rest: string): Token {
    const text = match[0];
    const start = match.index;
    const groups = match.groups ?? {};
    if (groups.comment !== undefined) return { kind: "comment", text, start };
    if (groups.bracket !== undefined) return { kind: "plain", text, start };
    if (groups.number !== undefined) return { kind: "number", text, start };

    const entry = this.#entries.get(text.replace(/\s+/, " "));
    if (entry?.kind === "keyword") return { kind: "keyword", text, start, entry };
    // Built-in names are ordinary names unless they are called.
    if (entry && /^\s*\(/.test(rest)) return { kind: "builtin", text, start, entry };
    return { kind: "plain", text, start };
  }
}
