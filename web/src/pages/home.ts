import { EXAMPLES } from "../content/examples.ts";
import { STEPS } from "../content/lessons.ts";
import type { Language } from "../engine/load.ts";
import { lightRoof } from "../ornament/roof-light.ts";
import { Playground } from "../playground/playground.ts";
import { toHash } from "../share/link.ts";
import { finishedLessons } from "../share/progress.ts";
import { prefersStillness, whenShown, withLanguage } from "../site/start.ts";
import { byId, element } from "../ui/dom.ts";
import { followPointer } from "../ui/pointer-light.ts";
import { showcase } from "../ui/showcase.ts";
import { toolButton } from "../ui/tool-button.ts";

const DEMO = `baen i = 1
salolot i <= 3
    tuliskon "Horas, dongan!"
    i = i + 1
sidung`;
const FEATURED = ["market", "gordang-sambilan", "work-exchange", "house-stairs", "vocabulary-quiz"];
const WORDS = ["baen", "sapai", "anggo", "karejo", "mulak", "sidung"];

// Links from before the editor had its own page carry a program to this one.
if (location.hash.startsWith("#kode=")) location.replace(`./editor/${location.hash}`);

const roof = byId("roof", HTMLCanvasElement);
whenShown(() =>
  lightRoof(roof, (width) => {
    if (width < 768) return { x: width * 0.72, y: 96 };
    return { x: width * (width < 1200 ? 0.82 : 0.745), y: 150 };
  }),
);
renderStairs();

const demo = byId("demo", HTMLElement);
withLanguage(demo, (language) => {
  const openInEditor = toolButton("code", "Buka di editor", () => {
    location.href = `./editor/${toHash(playground.source)}`;
  });
  const still = prefersStillness();
  const playground = new Playground({
    parent: demo,
    language,
    source: still ? DEMO : "",
    tools: [openInEditor],
  });
  whenShown(() => {
    if (still) playground.run();
    else void playground.type(DEMO, 900);
  });
  renderShowcase(language);
  renderWords(language);
  followPointer(...["stairs", "featured", "words"].map((id) => byId(id, HTMLElement)));
});

function renderStairs(): void {
  const stairs = byId("stairs", HTMLOListElement);
  const finished = finishedLessons();
  for (const { number, title, word = "" } of STEPS) {
    const link = element("a", "stair", element("strong", "", word), element("span", "", title));
    link.href = `./learn/#${number}`;
    if (finished.has(number)) {
      link.classList.add("finished");
      link.append(element("span", "visually-hidden", "(selesai)"));
    }
    const item = element("li", "", link);
    item.style.setProperty("--step", String(number));
    stairs.append(item);
  }
  if (prefersStillness()) return;
  // The steps are put in place one after another when they come into view.
  stairs.classList.add("waiting");
  const observer = new IntersectionObserver(
    ([entry]) => {
      if (!entry?.isIntersecting) return;
      stairs.classList.remove("waiting");
      observer.disconnect();
    },
    { threshold: 0.25 },
  );
  observer.observe(stairs);
}

function renderShowcase({ tokenizer }: Language): void {
  const examples = FEATURED.flatMap((id) => EXAMPLES.find((example) => example.id === id) ?? []);
  byId("featured", HTMLElement).append(showcase([{ examples }], tokenizer, "./"));
}

function renderWords({ about, engine }: Language): void {
  for (const word of WORDS) {
    const entry = about.glossary.find((candidate) => candidate.word === word);
    if (!entry) continue;
    const script = element("span", "aksara", engine.toBatakScript(word));
    script.lang = "btm-Batk";
    script.ariaHidden = "true";
    const link = element("a", "", element("strong", "", word), element("span", "", entry.literal), script);
    link.href = `./dictionary/#${word}`;
    byId("words", HTMLUListElement).append(element("li", "", link));
  }
}
