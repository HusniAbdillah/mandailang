// The lessons of docs/TUTORIAL.md, with the word each one is about.

import tutorial from "../../../docs/TUTORIAL.md?raw";
import { type Block, parseSections } from "../ui/markdown.ts";

export const STAGES = ["Dasar", "Lanjutan", "Latihan"] as const;
export type Stage = (typeof STAGES)[number];

export interface Lesson {
  number: number;
  title: string;
  stage: Stage;
  /** The word the lesson introduces; the exercises have none. */
  word?: string;
  blocks: Block[];
  /** The program to try, which the page puts in the editor. */
  code: string;
}

const BASICS = ["tuliskon", "baen", "sapai", "angko", "anggo", "salolot", "karejo", "satiop", "sala"];
const WORDS = [...BASICS, "patorus", "sarak", "adong", "bontuk", "pili", "cubo", "etong", "ligi", "ulaki", "totop"];
const EXERCISE = "# Tulis jawabanmu di sini\n";

export const LESSONS: Lesson[] = parseSections(tutorial).map(({ title, blocks }, index) => {
  const program = blocks.find((block) => block.type === "fence" && block.info.startsWith("mandailang"));
  return {
    number: index + 1,
    title: title.replace(/^\d+\. /, ""),
    stage: index < BASICS.length ? "Dasar" : index < WORDS.length ? "Lanjutan" : "Latihan",
    word: WORDS[index],
    blocks: blocks.filter(({ type }) => type !== "fence"),
    code: program?.type === "fence" ? `${program.code}\n` : EXERCISE,
  };
});

/** The first lessons, for people who have never written a program. */
export const STEPS = LESSONS.filter(({ stage }) => stage === "Dasar");
