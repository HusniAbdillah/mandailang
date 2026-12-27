// Keeps the meaning under one word from running into the meaning under the next.

import type { Token } from "./tokens.ts";

/** Least room between two meanings, in columns of code. */
const LEAST_GAP = 0.8;
/** Font size of a meaning relative to the code; see styles/code.css. */
const LABEL_SIZE = 0.75;
/** Width of a column relative to the font size of the code. */
const COLUMN = 0.6;

/** Widths of Host Grotesk relative to its font size, for letters far from the average. */
const NARROW: Record<string, number> = { " ": 0.31, f: 0.33, i: 0.21, j: 0.21, l: 0.21, r: 0.38, t: 0.36 };
const WIDE: Record<string, number> = { m: 0.9, w: 0.81 };
const AVERAGE = 0.57;
const CAPITAL = 0.65;

/** Columns that a meaning takes. An estimate, so that it is known before the fonts are. */
export function labelColumns(label: string): number {
  let width = 0;
  for (const letter of label) {
    width += NARROW[letter] ?? WIDE[letter] ?? (letter === letter.toLowerCase() ? AVERAGE : CAPITAL);
  }
  return (width * LABEL_SIZE) / COLUMN;
}

/** Gives a word a `gap` where the meaning before it would otherwise be in its way. */
export function spaceMeanings(tokens: Token[]): Token[] {
  // The end of the last meaning and the place of the current word, in columns.
  let taken = 0;
  let column = 0;
  for (const token of tokens) {
    if (token.entry) {
      const gap = taken - column;
      if (gap > 0) {
        token.gap = Math.round(gap * 100) / 100;
        column += token.gap;
      }
      taken = column + labelColumns(token.entry.indonesian) + LEAST_GAP;
    }
    column += [...token.text].length;
  }
  return tokens;
}
