import tutorial from "../../../docs/TUTORIAL.md?raw";
import type { Tokenizer } from "../editor/tokens.ts";
import { codeView } from "../ui/code-view.ts";
import { button, element } from "../ui/dom.ts";
import { parseSections, renderInline } from "../ui/markdown.ts";

export function renderTutorial(panel: HTMLElement, tokenizer: Tokenizer, open: (code: string) => void): void {
  for (const [index, { title, blocks }] of parseSections(tutorial).entries()) {
    const lesson = element("details", "lesson", element("summary", "", title));
    // Opening one lesson closes the previous one.
    lesson.name = "lesson";
    lesson.open = index === 0;
    for (const block of blocks) {
      if (block.type === "paragraph") {
        lesson.append(element("p", "", ...renderInline(block.text)));
      } else if (block.type === "list") {
        lesson.append(element("ol", "", ...block.items.map((item) => element("li", "", ...renderInline(item)))));
      } else if (block.info.startsWith("mandailang")) {
        lesson.append(
          codeView(block.code, tokenizer),
          button("Coba di editor", () => open(`${block.code}\n`)),
        );
      } else {
        lesson.append(element("p", "caption", "Hasilnya:"), element("pre", "expected", block.code));
      }
    }
    panel.append(lesson);
  }
}
