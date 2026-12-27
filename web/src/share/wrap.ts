// Folds a line of code that is too long for a picture.

import type { Token } from "../editor/tokens.ts";

/** A token without its place in the line, which folding changes. */
export type Piece = Omit<Token, "start">;

const HANGING = 4;

const length = (text: string): number => [...text].length;

/**
 * Breaks `line` between tokens, or inside one that is longer than a row, at a
 * space if it has one.
 */
export function wrapLine(line: readonly Piece[], columns: number): Piece[][] {
  const [first] = line;
  const indent = first && first.text.trim() === "" ? length(first.text) : 0;
  const hanging = Math.min(indent + HANGING, Math.floor(columns / 2));
  const rows: Piece[][] = [[]];
  let used = 0;
  for (const token of line) {
    let rest: Piece = token;
    while (used + (rest.gap ?? 0) + length(rest.text) > columns) {
      const room = Math.max(Math.floor(columns - used - (rest.gap ?? 0)), 0);
      const whole = columns - hanging;
      if (length(rest.text) > whole) {
        const characters = [...rest.text];
        const space = characters.lastIndexOf(" ", room - 1);
        const end = space > 0 ? space + 1 : room;
        rows.at(-1)?.push({ ...rest, text: characters.slice(0, end).join("") });
        rest = { ...rest, text: characters.slice(end).join("") };
      }
      rest = { ...rest, text: rest.text.trimStart(), gap: 0 };
      rows.push([{ kind: "plain", text: " ".repeat(hanging) }]);
      used = hanging;
    }
    if (rest.text === "") continue;
    rows.at(-1)?.push(rest);
    used += (rest.gap ?? 0) + length(rest.text);
  }
  return rows;
}
