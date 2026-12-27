import { EXAMPLE_GROUPS, EXAMPLES } from "../content/examples.ts";
import { Playground } from "../playground/playground.ts";
import { savedDrafts, TabDraft } from "../share/draft.ts";
import { fromHash, toHash } from "../share/link.ts";
import { upgrade } from "../share/upgrade.ts";
import { whenShown, withLanguage } from "../site/start.ts";
import { setUpCardDialog } from "../ui/card-dialog.ts";
import { byId, element } from "../ui/dom.ts";
import { toast } from "../ui/toast.ts";
import { toggleButton, toolButton } from "../ui/tool-button.ts";

const UPGRADED = "Kata-kata di program ini sudah disesuaikan dengan MandaiLang terbaru.";
const SAVED_AT = new Intl.DateTimeFormat("id", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
const parent = byId("playground", HTMLElement);
const menu = byId("example-menu", HTMLElement);
const openCard = setUpCardDialog();

/** The program that the address asks for, if any. */
function fromAddress(): string | undefined {
  const [, id] = /^#contoh=([\w-]+)$/.exec(location.hash) ?? [];
  return id === undefined ? fromHash(location.hash) : EXAMPLES.find((example) => example.id === id)?.code;
}

withLanguage(parent, (language) => {
  const linked = fromAddress();
  const tab = new TabDraft(linked !== undefined, whenShown);
  const draft = tab.found?.source;
  const saved = draft === undefined ? undefined : upgrade(draft);
  const found = linked ?? draft ?? EXAMPLES[0]?.code ?? "";
  const source = upgrade(found);
  if (linked === undefined && saved !== undefined && saved !== draft) tab.save(saved);

  const examples = toolButton("examples", "Contoh");
  examples.setAttribute("popovertarget", menu.id);
  const gloss = toggleButton("meaning", "Arti kata", true, (on) => {
    playground.showGloss(on);
    gloss.ariaPressed = String(on);
  });
  const script = toggleButton("script", "Aksara", false, showScript);

  const playground = new Playground({
    parent,
    language,
    source,
    tools: [examples, gloss, script, toolButton("tidy", "Rapikan", tidy)],
    resultTools: [
      toolButton("link", "Salin link", () => void share()),
      toolButton("image", "Jadikan gambar", () => {
        void openCard({ source: playground.source, output: playground.transcript, tokenizer: language.tokenizer });
      }),
    ],
    onChange(text) {
      tab.save(text);
      // The address still names the program as it was before this change.
      if (location.hash) history.replaceState(null, "", location.pathname + location.search);
    },
  });

  if (source !== found) {
    toast(UPGRADED);
  } else if (linked !== undefined && saved?.trim() && saved !== source) {
    toast("Programmu yang terakhir masih tersimpan.", { label: "Buka", run: () => open(saved) });
  }

  function showScript(on: boolean): void {
    playground.showScript(on);
    script.ariaPressed = String(on);
  }

  /** Replaces the program but keeps the old one within reach. */
  function open(source: string, notice = ""): void {
    const previous = playground.source;
    playground.open(source);
    script.ariaPressed = "false";
    if (previous !== source && previous.trim()) {
      toast(notice || "Program di editor diganti.", { label: "Kembalikan", run: () => playground.undo() });
    } else if (notice) {
      toast(notice);
    }
  }

  function tidy(): void {
    showScript(false);
    const { text, error } = language.engine.format(playground.source);
    if (error) {
      playground.showError(error.line);
      toast(`Belum bisa dirapikan: ${error.meaning} (baris ${error.line}).`);
    } else if (text === playground.source) {
      toast("Sudah rapi.");
    } else {
      playground.open(text);
    }
  }

  async function share(): Promise<void> {
    history.replaceState(null, "", toHash(playground.source));
    try {
      await navigator.clipboard.writeText(location.href);
      toast("Link disalin. Yang membukanya akan melihat program ini.");
    } catch {
      toast("Linknya ada di address bar. Salin dari sana.");
    }
  }

  const drafts = element("div");
  menu.append(drafts);

  /** Programs from other tabs and earlier visits. */
  function listDrafts(): void {
    const sources = new Set([playground.source]);
    const rows = savedDrafts().flatMap(({ id, source, saved }) => {
      if (id === tab.id || sources.has(source)) return [];
      sources.add(source);
      const [firstLine = ""] = source.trim().split("\n");
      const time = saved > 0 ? [element("span", "caption", SAVED_AT.format(saved))] : [];
      const choice = element("button", "saved-draft", element("span", "", firstLine), ...time);
      choice.type = "button";
      choice.addEventListener("click", () => {
        menu.hidePopover();
        open(upgrade(source));
      });
      return [element("li", "", choice)];
    });
    drafts.replaceChildren(
      ...(rows.length > 0 ? [element("h2", "", "Tersimpan di browser ini"), element("ul", "", ...rows)] : []),
    );
  }

  for (const { title, examples } of EXAMPLE_GROUPS) {
    const list = element("ul");
    for (const { title, code } of examples) {
      const choice = element("button", "", title);
      choice.type = "button";
      choice.addEventListener("click", () => {
        menu.hidePopover();
        open(code);
      });
      list.append(element("li", "", choice));
    }
    menu.append(element("h2", "", title), list);
  }
  // Popovers sit in the top layer, so the menu is placed under its button here.
  menu.addEventListener("beforetoggle", ({ newState }) => {
    if (newState === "open") listDrafts();
    const { left, bottom } = examples.getBoundingClientRect();
    menu.style.left = `${left}px`;
    menu.style.top = `${bottom + 6}px`;
  });

  window.addEventListener("hashchange", () => {
    const source = fromAddress();
    if (source !== undefined) {
      const upgraded = upgrade(source);
      open(upgraded, upgraded === source ? "" : UPGRADED);
    } else if (location.hash.startsWith("#kode=")) {
      toast("Link ini rusak, jadi programnya tidak bisa dibuka.");
    }
  });
  if (linked === undefined && location.hash.startsWith("#kode=")) {
    toast("Link ini rusak, jadi programnya tidak bisa dibuka.");
  }
});
