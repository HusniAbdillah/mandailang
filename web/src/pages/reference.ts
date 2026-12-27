import spec from "../../../docs/SPEC.md?raw";
import { withLanguage } from "../site/start.ts";
import { codeView } from "../ui/code-view.ts";
import { byId, element } from "../ui/dom.ts";
import { parseSections, renderBlock, renderInline } from "../ui/markdown.ts";
import { followPointer } from "../ui/pointer-light.ts";

const contents = byId("contents", HTMLElement);
const place = byId("reference", HTMLElement);

withLanguage(place, ({ tokenizer }) => {
  const links = new Map<Element, HTMLAnchorElement>();
  for (const { title, blocks } of parseSections(spec)) {
    const section = element("section", "", element("h2", "", ...renderInline(title)));
    section.id = title.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, "-").replace(/^-|-$/g, "");
    for (const block of blocks) {
      if (block.type !== "fence") section.append(renderBlock(block));
      else if (block.info === "mandailang") section.append(codeView(block.code, tokenizer));
      else section.append(element("pre", "expected", block.code));
    }
    place.append(section);

    const link = element("a", "", ...renderInline(title));
    link.href = `#${section.id}`;
    link.addEventListener("click", () => {
      if (contents.matches(":popover-open")) contents.hidePopover();
    });
    links.set(section, link);
  }
  contents.append(element("ul", "", ...[...links.values()].map((link) => element("li", "", link))));

  // Marks the section that crosses the upper part of the window.
  const observer = new IntersectionObserver(
    (changes) => {
      for (const { target, isIntersecting } of changes) {
        if (isIntersecting) links.get(target)?.setAttribute("aria-current", "true");
        else links.get(target)?.removeAttribute("aria-current");
      }
    },
    { rootMargin: "-20% 0px -79%" },
  );
  for (const section of links.keys()) observer.observe(section);
  followPointer(contents, place);
  if (location.hash) document.getElementById(decodeURIComponent(location.hash.slice(1)))?.scrollIntoView({ behavior: "instant" });
});
