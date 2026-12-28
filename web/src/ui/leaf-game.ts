// Lets the reader arrange leaves into a message and shows how it is read.

import { LEAVES, type Leaf, RECORDED, read } from "../content/leaf-message.ts";
import { button, element } from "./dom.ts";

const INVITATION = "Pilih daun satu per satu. Urutannya menentukan pesannya.";

/** `editorLink` gives the address that opens a message as a program. */
export function leafGame(editorLink: (message: readonly Leaf[]) => string): HTMLElement {
  let message: Leaf[] = [];

  const choices = new Map(
    LEAVES.map((leaf) => {
      const choice = button(leaf.name, () => toggle(leaf), "leaf");
      choice.ariaPressed = "false";
      return [leaf, choice] as const;
    }),
  );
  const arranged = element("ol", "leaf-message");
  const words = element("p", "leaf-words");
  words.lang = "btm";
  const meaning = element("p", "leaf-meaning");
  const reading = element("div", "leaf-reading", words, meaning);
  reading.role = "status";
  const open = element("a", "button", "Buka di editor");
  const clear = button("Kosongkan", () => show([]));
  const example = button("Lihat jawabannya", () =>
    show(RECORDED.leaves.flatMap((name) => LEAVES.filter((leaf) => leaf.name === name))),
  );

  function toggle(leaf: Leaf): void {
    show(message.includes(leaf) ? message.filter((other) => other !== leaf) : [...message, leaf]);
  }

  function show(next: Leaf[]): void {
    message = next;
    for (const [leaf, choice] of choices) choice.ariaPressed = String(message.includes(leaf));
    arranged.replaceChildren(
      ...message.map(({ name, word }) => element("li", "", name, element("span", "leaf-word", word))),
    );
    const { words: said, meaning: meant, recorded } = read(message);
    words.textContent = said;
    meaning.textContent = message.length > 0 ? meant : INVITATION;
    reading.classList.toggle("recorded", recorded);
    clear.disabled = message.length === 0;
    open.href = editorLink(message);
  }

  show([]);
  return element(
    "div",
    "leaf-game",
    element("p", "leaf-task", `Coba kirim pesan ini: “${RECORDED.meaning}”.`),
    element("div", "leaf-choices", ...choices.values()),
    arranged,
    reading,
    element("div", "leaf-actions", example, clear, open),
  );
}
