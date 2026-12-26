// Example programs from examples/ at the repository root. Files in
// examples/pending-review/ are left out until a cultural reviewer agrees.

export interface Example {
  title: string;
  about: string;
  /** Where the words or facts come from. */
  origin?: string;
  code: string;
}

/** Easiest first. A file that is not listed here goes to the end. */
const ORDER = [
  "hello",
  "gordang-sambilan",
  "counting",
  "poda-na-lima",
  "village-map",
  "market",
  "rice-field",
  "family-terms",
  "vocabulary-quiz",
  "guess-number",
  "house-stairs",
  "sort-prices",
];

const files = import.meta.glob<string>("../../../examples/*.mdlg", {
  query: "?raw",
  import: "default",
  eager: true,
});

export const EXAMPLES: Example[] = Object.entries(files)
  .map(([path, text]) => ({ rank: rank(path), example: parse(text) }))
  .sort((a, b) => a.rank - b.rank)
  .map(({ example }) => example);

function rank(path: string): number {
  const name = path.replace(/^.*\/|\.mdlg$/g, "");
  const index = ORDER.indexOf(name);
  return index < 0 ? ORDER.length : index;
}

/** Splits the `# key: value` lines at the top from the program below them. */
function parse(text: string): Example {
  const lines = text.replaceAll("\r\n", "\n").split("\n");
  const fields = new Map<string, string>();
  let i = 0;
  for (; i < lines.length; i++) {
    const field = /^# (\w+): (.+)$/.exec(lines[i] ?? "");
    if (!field?.[1] || !field[2]) break;
    fields.set(field[1], field[2]);
  }
  return {
    title: fields.get("title") ?? "Tanpa judul",
    about: fields.get("about") ?? "",
    origin: fields.get("source"),
    code: lines.slice(i).join("\n").trimStart(),
  };
}
