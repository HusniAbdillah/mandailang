// Saved programs and shared links can predate the vocabulary review of
// December 2026. Their words are brought up to date when they are opened.

const KEYWORDS = new Map([
  ["suratkon", "tuliskon"],
  ["tutu", "botul"],
  ["gabus", "sala"],
]);

const BUILTINS = new Map([
  ["surat", "tulisan"],
  ["angka", "angko"],
  ["acak", "parbaeni"],
  ["ginjang", "bahat"],
]);

/** Words that older programs could still use as names. */
const NEW_KEYWORDS = new Set([
  ...KEYWORDS.values(),
  "satiop",
  "honti",
  "torus",
  "bontuk",
  "cubo",
  "pake",
  "kosong",
]);

const TEXT_OR_COMMENT = /"(?:[^"\\\n]|\\.)*"?|#.*/g;
const TEXT_COMMENT_OR_WORD = /"(?:[^"\\\n]|\\.)*"?|#.*|[\p{L}_][\p{L}\p{N}_]*/gu;
const VARIABLE = /(?<![\p{L}\p{N}_])baen\s+([\p{L}_][\p{L}\p{N}_]*)/gu;
const FUNCTION = /(?<![\p{L}\p{N}_])karejo\s+([\p{L}_][\p{L}\p{N}_]*)[ \t]*(?:\(([^)]*)\))?/gu;

/**
 * Replaces words that no longer belong to the language. A program that already
 * works comes back unchanged, because an old word it uses must be a name of
 * its own.
 */
export function upgrade(source: string): string {
  const code = source.replace(TEXT_OR_COMMENT, "");
  const functions = new Set<string>();
  const names = new Set<string>();
  for (const [, name = ""] of code.matchAll(VARIABLE)) names.add(name);
  for (const [, name = "", parameters = ""] of code.matchAll(FUNCTION)) {
    functions.add(name);
    names.add(name);
    for (const parameter of parameters.split(",")) names.add(parameter.trim());
  }

  return source.replace(TEXT_COMMENT_OR_WORD, (piece, offset: number) => {
    const keyword = KEYWORDS.get(piece);
    if (keyword !== undefined) return names.has(piece) ? piece : keyword;
    // A name that has since become a keyword needs another spelling.
    if (NEW_KEYWORDS.has(piece)) return names.has(piece) ? freeName(piece, names) : piece;

    const builtin = BUILTINS.get(piece);
    if (builtin === undefined || functions.has(piece) || functions.has(builtin)) return piece;
    return /^[ \t]*\(/.test(source.slice(offset + piece.length, offset + piece.length + 80)) ? builtin : piece;
  });
}

function freeName(name: string, taken: ReadonlySet<string>): string {
  let candidate = `${name}_`;
  while (taken.has(candidate)) candidate += "_";
  return candidate;
}
