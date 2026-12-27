import type { GlossaryEntry } from "../engine/wasm.ts";
import { withLanguage } from "../site/start.ts";
import { codeView } from "../ui/code-view.ts";
import { button, byId, element } from "../ui/dom.ts";

const KINDS = [
  { label: "Semua", kind: undefined },
  { label: "Kata kunci", kind: "keyword" },
  { label: "Fungsi", kind: "builtin" },
] as const;

const list = byId("entries", HTMLUListElement);
const search = byId("search", HTMLInputElement);
const count = byId("count", HTMLElement);

withLanguage(list, ({ about, engine, tokenizer }) => {
  const entries = about.glossary.map((entry) => ({ entry, item: render(entry) }));
  let kind: GlossaryEntry["kind"] | undefined;

  function render(entry: GlossaryEntry): HTMLLIElement {
    const script = element("span", "aksara", engine.toBatakScript(entry.word));
    script.lang = "btm-Batk";
    const name = element("h2", "", entry.word);
    name.lang = "btm";
    const item = element(
      "li",
      "dictionary-entry",
      element("div", "dictionary-word", script, name, element("p", "", entry.literal)),
      element(
        "div",
        "dictionary-use",
        element("p", "", entry.usage),
        codeView(entry.example, tokenizer),
        element("p", "caption", `Sumber: ${entry.source}`),
      ),
    );
    item.id = entry.word.replace(" ", "-");
    return item;
  }

  function filter(): void {
    const query = search.value.trim().toLowerCase();
    let shown = 0;
    for (const { entry, item } of entries) {
      const text = [entry.word, entry.literal, entry.indonesian, entry.usage].join(" ").toLowerCase();
      item.hidden = !text.includes(query) || (kind !== undefined && entry.kind !== kind);
      if (!item.hidden) shown++;
    }
    count.textContent = shown > 0 ? `${shown} kata` : "Tidak ada kata yang cocok. Coba kata lain atau pilih Semua.";
  }

  const choices = KINDS.map(({ label, kind: value }) => {
    const choice = button(
      label,
      () => {
        kind = value;
        for (const other of choices) other.ariaPressed = String(other === choice);
        filter();
      },
      "segment",
    );
    choice.ariaPressed = String(value === undefined);
    return choice;
  });
  byId("kinds", HTMLElement).append(...choices);
  list.append(...entries.map(({ item }) => item));
  search.addEventListener("input", filter);
  filter();
  // The entries did not exist yet when the browser looked for the address.
  if (location.hash) document.getElementById(decodeURIComponent(location.hash.slice(1)))?.scrollIntoView({ behavior: "instant" });
});
