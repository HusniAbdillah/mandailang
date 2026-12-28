// Hata bulung-bulung, the Mandailing language of leaves: every leaf stands for
// a word that sounds like its name. docs/VOCABULARY.md lists the sources.

export interface Leaf {
  name: string;
  word: string;
  meaning: string;
}

export const LEAVES: readonly Leaf[] = [
  { name: "podom-podom", word: "modom", meaning: "tidur" },
  { name: "sitata", word: "hita", meaning: "kita" },
  { name: "sitanggis", word: "tangis", meaning: "menangis" },
  { name: "pau", word: "di au", meaning: "padaku" },
  { name: "hadungdung", word: "dung", meaning: "setelah" },
  { name: "sitarak", word: "marsarak", meaning: "berpisah" },
];

/** The one message whose reading is recorded, with the words a reader fills in. */
export const RECORDED = {
  leaves: ["hadungdung", "sitata", "sitarak", "sitanggis", "podom-podom"],
  reading: "dung hita marsarak tangis au jolo anso modom",
  meaning: "setelah kita berpisah, aku menangis dulu baru bisa tidur",
} as const;

export const LEAF_SOURCES = [
  {
    label: "Edi Nasution (2014)",
    url: "https://edi-nasution.blogspot.com/2014/09/nasal-sound-on-mandailing-people-when.html",
  },
  { label: "Kamus Angkola Mandailing 2016", url: "https://repositori.kemendikdasmen.go.id/16142/" },
];

export interface Reading {
  words: string;
  meaning: string;
  /** Whether this is the recorded message, whose reading is a full sentence. */
  recorded: boolean;
}

export function read(message: readonly Leaf[]): Reading {
  if (message.map(({ name }) => name).join() === RECORDED.leaves.join()) {
    return { words: RECORDED.reading, meaning: RECORDED.meaning, recorded: true };
  }
  return {
    words: message.map(({ word }) => word).join(" "),
    meaning: message.map(({ meaning }) => meaning).join(" "),
    recorded: false,
  };
}

/** The example program with its message replaced by this one. */
export function withMessage(program: string, message: readonly Leaf[]): string {
  const names = message.map(({ name }) => JSON.stringify(name)).join(", ");
  return program.replace(/^baen pesan = \[.*\]$/m, `baen pesan = [${names}]`);
}
