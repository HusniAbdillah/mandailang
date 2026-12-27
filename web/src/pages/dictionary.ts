import type { GlossaryEntry } from "../engine/wasm.ts";
import { withLanguage } from "../site/start.ts";
import { codeView } from "../ui/code-view.ts";
import { button, byId, element } from "../ui/dom.ts";
import { followPointer } from "../ui/pointer-light.ts";

const KINDS: readonly { label: string; includes: (entry: GlossaryEntry) => boolean }[] = [
  { label: "Semua", includes: () => true },
  { label: "Kata kunci", includes: ({ kind }) => kind === "keyword" },
  { label: "Fungsi", includes: ({ kind, source }) => kind === "builtin" && source !== "" },
  { label: "Istilah umum", includes: ({ source }) => source === "" },
];

const list = byId("entries", HTMLUListElement);
const search = byId("search", HTMLInputElement);
const count = byId("count", HTMLElement);

withLanguage(list, ({ about, engine, tokenizer }) => {
  const entries = about.glossary.map((entry) => ({ entry, item: render(entry) }));
  let includes = KINDS[0]?.includes ?? (() => true);

  function render(entry: GlossaryEntry): HTMLLIElement {
    const name = element("h2", "", entry.word);
    const word = element("div", "dictionary-word", name, element("p", "", entry.literal));
    if (entry.source) {
      const script = element("span", "aksara", engine.toBatakScript(entry.word));
      script.lang = "btm-Batk";
      name.lang = "btm";
      word.prepend(script);
    }
    const item = element(
      "li",
      "dictionary-entry",
      word,
      element(
        "div",
        "dictionary-use",
        element("p", "", entry.usage),
        codeView(entry.example, tokenizer),
        element("p", "caption", entry.source ? `Sumber: ${entry.source}` : "Istilah umum pemrograman"),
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
      item.hidden = !text.includes(query) || !includes(entry);
      if (!item.hidden) shown++;
    }
    count.textContent = shown > 0 ? `${shown} kata` : "Tidak ada kata yang cocok. Coba kata lain atau pilih Semua.";
  }

  const choices = KINDS.map((kind, index) => {
    const choice = button(
      kind.label,
      () => {
        includes = kind.includes;
        for (const other of choices) other.ariaPressed = String(other === choice);
        filter();
      },
      "segment",
    );
    choice.ariaPressed = String(index === 0);
    return choice;
  });
  byId("kinds", HTMLElement).append(...choices);
  list.append(...entries.map(({ item }) => item));
  search.addEventListener("input", filter);
  filter();
  followPointer(list);
  // The entries did not exist yet when the browser looked for the address.
  if (location.hash) document.getElementById(decodeURIComponent(location.hash.slice(1)))?.scrollIntoView({ behavior: "instant" });
});
