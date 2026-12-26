import { EXAMPLES, type Example } from "../content/examples.ts";
import { button, element } from "../ui/dom.ts";

export function renderGallery(panel: HTMLElement, open: (example: Example) => void): void {
  const list = element("ul", "entries");
  for (const example of EXAMPLES) {
    const item = element(
      "li",
      "entry",
      element("h3", "", example.title),
      element("p", "", example.about),
    );
    if (example.origin) item.append(element("p", "caption", `Sumber: ${example.origin}`));
    const openButton = button("Buka", () => open(example));
    openButton.setAttribute("aria-label", `Buka ${example.title}`);
    item.append(openButton);
    list.append(item);
  }
  panel.append(list);
}
