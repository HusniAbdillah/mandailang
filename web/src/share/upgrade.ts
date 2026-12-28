// Saved programs and shared links can hold words that the language has since
// replaced. They are brought up to date when they are opened.

const KEYWORDS = new Map([
  ["suratkon", "tuliskon"],
  ["tutu", "botul"],
  ["gabus", "sala"],
  ["honti", "saima"],
  ["torus", "patorus"],
]);

const BUILTINS = new Map([
  ["surat", "tulisan"],
  ["angka", "angko"],
  ["acak", "parbaeni"],
  ["ginjang", "bahat"],
]);

/** Words that older programs could still use as names, and no longer can. */
const RESERVED = new Set([
  ...KEYWORDS.values(),
  "satiop",
  "honti",
  "torus",
  "bontuk",
  "cubo",
  "pake",
  "kosong",
  "totop",
  "ligi",
  "cocok",
  "ulaki",
]);

const TEXT_OR_COMMENT = /"(?:[^"\\\n]|\\.)*"?|#.*/g;
const TEXT_COMMENT_OR_WORD = /"(?:[^"\\\n]|\\.)*"?|#.*|[\p{L}_][\p{L}\p{N}_]*/gu;
/** `baen a, b`, `satiop k, v`, or the error of `anggo sala e`. */
const VARIABLES =
  /(?<![\p{L}\p{N}_])(?:baen|totop|satiop|ganop|anggo[ \t]+(?:sala|gabus))[ \t]+([\p{L}_][\p{L}\p{N}_]*(?:[ \t]*,[ \t]*[\p{L}_][\p{L}\p{N}_]*)*)(?=[ \t]*(?:[=:]|$))/gmu;
/** A function, with or without a name, or a shape, up to its parameters. */
const WITH_PARAMETERS = /(?<![\p{L}\p{N}_])(karejo|bontuk)(?:[ \t]+([\p{L}_][\p{L}\p{N}_]*))?[ \t]*(\(?)/gu;
const NAME = /^\s*([\p{L}_][\p{L}\p{N}_]*)/u;

/**
 * Replaces words that no longer belong to the language. A program that already
 * works comes back unchanged, because an old word it uses must be a name of
 * its own.
 */
export function upgrade(source: string): string {
  const code = source.replace(TEXT_OR_COMMENT, "");
  const functions = new Set<string>();
  const names = new Set<string>();
  for (const [, list = ""] of code.matchAll(VARIABLES)) {
    for (const name of list.split(",")) names.add(name.trim());
  }
  for (const match of code.matchAll(WITH_PARAMETERS)) {
    const [head, , name, bracket] = match;
    if (name) {
      functions.add(name);
      names.add(name);
    }
    if (bracket) for (const parameter of parameters(code, match.index + head.length)) names.add(parameter);
  }

  return source.replace(TEXT_COMMENT_OR_WORD, (piece, offset: number) => {
    const keyword = KEYWORDS.get(piece);
    if (keyword !== undefined && !names.has(piece)) return keyword;
    // A name that has since become a keyword needs another spelling.
    if (RESERVED.has(piece)) return names.has(piece) ? freeName(piece, names) : piece;

    const builtin = BUILTINS.get(piece);
    if (builtin === undefined || functions.has(piece) || functions.has(builtin)) return piece;
    return /^[ \t]*\(/.test(source.slice(offset + piece.length, offset + piece.length + 80)) ? builtin : piece;
  });
}

/** The names between a bracket and the one that closes it, without their default values. */
function parameters(code: string, start: number): string[] {
  const pieces = [""];
  let depth = 0;
  for (const letter of code.slice(start)) {
    if ("([{".includes(letter)) depth++;
    if (")]}".includes(letter) && depth-- === 0) break;
    if (letter === "," && depth === 0) pieces.push("");
    else pieces[pieces.length - 1] += letter;
  }
  return pieces.flatMap((piece) => NAME.exec(piece)?.[1] ?? []);
}

function freeName(name: string, taken: ReadonlySet<string>): string {
  let candidate = `${name}_`;
  while (taken.has(candidate)) candidate += "_";
  return candidate;
}
