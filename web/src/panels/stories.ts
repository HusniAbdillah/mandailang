import { EXAMPLES, type Example } from "../content/examples.ts";
import { STORIES, type Story } from "../content/stories.ts";
import type { About } from "../engine/wasm.ts";
import { button, element, externalLink } from "../ui/dom.ts";

export function renderStories(panel: HTMLElement, about: About, open: (example: Example) => void): void {
  const counsels = element(
    "ol",
    "counsels",
    ...about.poda.map(({ mandailing, indonesian }) =>
      element("li", "", mandailing, element("span", "literal", indonesian)),
    ),
  );
  const [label = "", url = ""] = about.podaSource.split(/, (?=https:)/);
  const poda: Story = {
    title: "Poda Na Lima",
    paragraphs: ["Lima nasihat Mandailing. Semuanya diawali paias, yang berarti bersihkan."],
    sources: [{ label, url }],
    example: "Poda Na Lima",
  };
  panel.append(renderStory(poda, open, counsels), ...STORIES.map((story) => renderStory(story, open)));
}

function renderStory(story: Story, open: (example: Example) => void, extra?: HTMLElement): HTMLElement {
  const article = element("article", "story", element("h3", "", story.title));
  article.append(...story.paragraphs.map((text) => element("p", "", text)));
  if (extra) article.append(extra);

  const sources = element("p", "caption", "Sumber: ");
  for (const [index, { label, url }] of story.sources.entries()) {
    if (index > 0) sources.append("; ");
    sources.append(externalLink(label, url));
  }
  article.append(sources);

  const example = EXAMPLES.find((candidate) => candidate.title === story.example);
  if (example) article.append(button(`Buka contoh ${example.title}`, () => open(example)));
  return article;
}
