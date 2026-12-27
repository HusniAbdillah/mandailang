// The lessons of docs/TUTORIAL.md, with the word each one is about.

import tutorial from "../../../docs/TUTORIAL.md?raw";
import { type Block, parseSections } from "../ui/markdown.ts";

export interface Lesson {
  number: number;
  title: string;
  /** The word the lesson introduces; the exercises have none. */
  word?: string;
  blocks: Block[];
  /** The program to try, which the page puts in the editor. */
  code: string;
}

const WORDS = ["tuliskon", "baen", "sapai", "angko", "anggo", "salolot", "karejo", "bahat", "sala"];
const EXERCISE = "# Tulis jawabanmu di sini\n";

export const LESSONS: Lesson[] = parseSections(tutorial).map(({ title, blocks }, index) => {
  const program = blocks.find((block) => block.type === "fence" && block.info.startsWith("mandailang"));
  return {
    number: index + 1,
    title: title.replace(/^\d+\. /, ""),
    word: WORDS[index],
    blocks: blocks.filter(({ type }) => type !== "fence"),
    code: program?.type === "fence" ? `${program.code}\n` : EXERCISE,
  };
});

/** Lessons that count as steps; the exercises come after them. */
export const STEPS = LESSONS.filter(({ word }) => word !== undefined);
