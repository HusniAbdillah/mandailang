import type { GlossaryEntry } from "../engine/wasm.ts";
import { element } from "../ui/dom.ts";

export function renderGlossary(panel: HTMLElement, glossary: readonly GlossaryEntry[]): void {
  panel.append(
    element("p", "intro", "Setiap kata diambil dari kamus atau karya akademik. Kalau ada yang keliru, koreksimu sangat berarti."),
  );
  const groups = [
    { title: "Kata kunci", kind: "keyword" },
    { title: "Fungsi bawaan", kind: "builtin" },
  ];
  for (const { title, kind } of groups) {
    const list = element("dl", "words");
    for (const entry of glossary.filter((candidate) => candidate.kind === kind)) {
      list.append(
        element("dt", "", entry.word, element("span", "literal", entry.literal)),
        element(
          "dd",
          "",
          element("p", "", entry.usage),
          element("code", "", entry.example),
          element("p", "caption", `Sumber: ${entry.source}`),
        ),
      );
    }
    panel.append(element("h3", "group-title", title), list);
  }
}
