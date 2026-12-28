// Example programs from examples/ at the repository root.

export interface Example {
  /** The file name without its extension; also used in links to the editor. */
  id: string;
  title: string;
  about: string;
  /** Where the words or facts come from. */
  origin?: string;
  code: string;
}

export interface ExampleGroup {
  title: string;
  examples: Example[];
}

/** Easiest first within a group. A file that is not listed goes to the last one. */
const GROUPS = [
  { title: "Langkah pertama", files: ["hello", "counting", "gordang-sambilan", "poda-na-lima"] },
  {
    title: "Kehidupan di huta",
    files: ["market", "rice-field", "work-exchange", "river-harvest", "village-map", "house-stairs", "sort-prices"],
  },
  { title: "Keluarga dan permainan", files: ["family-terms", "dalihan-na-tolu", "leaf-language", "vocabulary-quiz", "guess-number"] },
  { title: "Struktur data dan algoritma", files: ["savings", "word-count", "maze", "shortest-path", "groups", "segment-tree", "photo-order", "seedlings", "big-factorial"] },
];

const files = import.meta.glob<string>("../../../examples/*.mdlg", {
  query: "?raw",
  import: "default",
  eager: true,
});

const examples = new Map(
  Object.entries(files).map(([path, text]) => {
    const id = path.replace(/^.*\/|\.mdlg$/g, "");
    return [id, parse(id, text)];
  }),
);

export const EXAMPLE_GROUPS: ExampleGroup[] = GROUPS.map(({ title, files }, index) => {
  const listed = files.flatMap((id) => examples.get(id) ?? []);
  if (index < GROUPS.length - 1) return { title, examples: listed };
  const known = new Set(GROUPS.flatMap((group) => group.files));
  return { title, examples: [...listed, ...[...examples.values()].filter(({ id }) => !known.has(id))] };
});

export const EXAMPLES: Example[] = EXAMPLE_GROUPS.flatMap((group) => group.examples);

/** Splits the `# key: value` lines at the top from the program below them. */
function parse(id: string, text: string): Example {
  const lines = text.replaceAll("\r\n", "\n").split("\n");
  const fields = new Map<string, string>();
  let i = 0;
  for (; i < lines.length; i++) {
    const field = /^# (\w+): (.+)$/.exec(lines[i] ?? "");
    if (!field?.[1] || !field[2]) break;
    fields.set(field[1], field[2]);
  }
  return {
    id,
    title: fields.get("title") ?? "Tanpa judul",
    about: fields.get("about") ?? "",
    origin: fields.get("source"),
    code: lines.slice(i).join("\n").trimStart(),
  };
}
