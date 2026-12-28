import { EXAMPLES } from "../content/examples.ts";
import { LEAF_SOURCES, withMessage } from "../content/leaf-message.ts";
import { STORIES, type Story } from "../content/stories.ts";
import type { About } from "../engine/wasm.ts";
import { MOTIFS } from "../ornament/bolang.ts";
import { DYES, MEANINGS, SOURCES } from "../ornament/bolang-meanings.ts";
import { band, gable } from "../ornament/draw.ts";
import { toHash } from "../share/link.ts";
import { withLanguage } from "../site/start.ts";
import { byId, element, externalLink } from "../ui/dom.ts";
import { leafGame } from "../ui/leaf-game.ts";
import { followPointer } from "../ui/pointer-light.ts";

byId("gable", HTMLElement).append(gable());
renderBolang();
renderLeaves();
followPointer(byId("motifs", HTMLElement), byId("leaves", HTMLElement), byId("story-list", HTMLElement));

const list = byId("story-list", HTMLElement);
withLanguage(list, ({ about }) => {
  list.append(renderPoda(about), ...STORIES.map((story) => renderStory(story)));
  if (location.hash) document.getElementById(location.hash.slice(1))?.scrollIntoView({ behavior: "instant" });
});

function renderPoda({ poda, podaSource }: About): HTMLElement {
  const counsels = element(
    "ol",
    "counsels",
    ...poda.map(({ mandailing, indonesian }) =>
      element("li", "", mandailing, element("span", "literal", indonesian)),
    ),
  );
  const [label = "", url = ""] = podaSource.split(/, (?=https:)/);
  return renderStory(
    {
      title: "Poda Na Lima",
      paragraphs: ["Lima nasihat Mandailing. Semuanya diawali paias, yang berarti bersihkan."],
      sources: [{ label, url }],
      example: "Poda Na Lima",
    },
    counsels,
  );
}

function renderStory(story: Story, extra?: HTMLElement): HTMLElement {
  const article = element("article", "story", element("h3", "", story.title));
  article.append(...story.paragraphs.map((text) => element("p", "", text)));
  if (extra) article.append(extra);
  const example = EXAMPLES.find((candidate) => candidate.title === story.example);
  if (example) {
    const link = element("a", "", "Buka contohnya di editor");
    link.href = `../editor/#contoh=${example.id}`;
    article.append(link);
  }
  article.append(sourceLine(story.sources));
  return article;
}

function renderBolang(): void {
  for (const { motif, shape, meaning } of MEANINGS) {
    byId("motifs", HTMLElement).append(
      element(
        "li",
        "motif",
        band(motif, 72),
        element("h3", "", MOTIFS[motif].name),
        element("p", "", shape),
        element("p", "motif-meaning", meaning),
      ),
    );
  }
  for (const { name, color, dye, meaning } of DYES) {
    byId("dyes", HTMLElement).append(
      element(
        "li",
        `dye swatch-${dye}`,
        element("strong", "", name),
        element("span", "", color),
        element("p", "", meaning),
      ),
    );
  }
  byId("bolang-sources", HTMLElement).replaceWith(sourceLine(SOURCES));
}

function renderLeaves(): void {
  const program = EXAMPLES.find(({ id }) => id === "leaf-language")?.code ?? "";
  byId("leaf-game", HTMLElement).append(
    leafGame((message) => `../editor/${toHash(message.length > 0 ? withMessage(program, message) : program)}`),
  );
  byId("leaves-sources", HTMLElement).replaceWith(sourceLine(LEAF_SOURCES));
}

function sourceLine(sources: readonly { label: string; url: string }[]): HTMLElement {
  const line = element("p", "caption", "Sumber: ");
  for (const [index, { label, url }] of sources.entries()) {
    if (index > 0) line.append(", ");
    line.append(externalLink(label, url));
  }
  return line;
}
