import { LESSONS, STAGES } from "../content/lessons.ts";
import { Playground } from "../playground/playground.ts";
import { finishedLessons, finishLesson } from "../share/progress.ts";
import { withLanguage } from "../site/start.ts";
import { byId, element } from "../ui/dom.ts";
import { icon } from "../ui/icon.ts";
import { renderBlock } from "../ui/markdown.ts";
import { followPointer } from "../ui/pointer-light.ts";
import { toolButton } from "../ui/tool-button.ts";

const contents = byId("contents", HTMLElement);
const article = byId("lesson", HTMLElement);
const pager = byId("pager", HTMLElement);
const parent = byId("playground", HTMLElement);
const finished = finishedLessons();

let current = lessonFromAddress();

function lessonFromAddress(): (typeof LESSONS)[number] {
  const number = Number(location.hash.slice(1));
  const lesson = LESSONS.find((candidate) => candidate.number === number) ?? LESSONS[0];
  if (!lesson) throw new Error("docs/TUTORIAL.md has no lessons");
  return lesson;
}

const items = LESSONS.map(({ number, title, stage, word }) => {
  const mark = element("span", "lesson-mark");
  const link = element(
    "a",
    "",
    mark,
    element("span", "", title, ...(word ? [element("code", "", word)] : [])),
  );
  link.href = `#${number}`;
  link.addEventListener("click", () => {
    if (contents.matches(":popover-open")) contents.hidePopover();
  });
  return { number, stage, link, mark };
});
const progress = element("p", "caption");
contents.append(progress);
for (const stage of STAGES) {
  const links = items.filter((item) => item.stage === stage).map(({ link }) => element("li", "", link));
  contents.append(element("h2", "", stage), element("ol", "", ...links));
}

function renderContents(): void {
  const steps = LESSONS.filter(({ number }) => finished.has(number)).length;
  progress.textContent = `${steps} dari ${LESSONS.length} selesai`;
  for (const { number, link, mark } of items) {
    if (number === current.number) link.setAttribute("aria-current", "page");
    else link.removeAttribute("aria-current");
    mark.replaceChildren(
      finished.has(number) ? icon("check") : String(number),
      ...(finished.has(number) ? [element("span", "visually-hidden", "Selesai:")] : []),
    );
    mark.classList.toggle("finished", finished.has(number));
  }
}

/** Going on becomes the main action once the program of this lesson has run. */
function renderPager(): void {
  const next = LESSONS.find(({ number }) => number === current.number + 1);
  const forward = element("a", finished.has(current.number) ? "button light" : "button");
  forward.append(next ? (next.word ? "Lanjut" : "Latihan") : "Lihat contoh");
  forward.href = next ? `#${next.number}` : "../examples/";
  pager.replaceChildren(forward);
  if (current.number > 1) {
    const back = element("a", "button", "Sebelumnya");
    back.href = `#${current.number - 1}`;
    pager.prepend(back);
  }
}

function renderLesson(): void {
  document.title = `${current.title} | Belajar MandaiLang`;
  article.replaceChildren(
    element("h1", "", current.title),
    ...current.blocks.flatMap((block) => (block.type === "fence" ? [] : [renderBlock(block)])),
  );
  renderPager();
  renderContents();
}

renderLesson();
followPointer(contents, article.parentElement ?? article);

withLanguage(parent, (language) => {
  const reset = toolButton("reset", "Ulangi dari awal", () => playground.open(current.code));
  const playground = new Playground({
    parent,
    language,
    source: current.code,
    tools: [reset],
    onFinish() {
      finished.add(current.number);
      finishLesson(current.number);
      renderPager();
      renderContents();
    },
  });

  window.addEventListener("hashchange", () => {
    const lesson = lessonFromAddress();
    if (lesson === current) return;
    current = lesson;
    renderLesson();
    playground.open(current.code);
    article.parentElement?.scrollTo(0, 0);
    scrollTo(0, 0);
    article.focus({ preventScroll: true });
  });
});
