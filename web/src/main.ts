import "./styles/main.css";

import { EXAMPLES } from "./content/examples.ts";
import { Editor } from "./editor/editor.ts";
import { Tokenizer } from "./editor/tokens.ts";
import wasmUrl from "./engine/mandailang.wasm?url";
import type { FromWorker } from "./engine/protocol.ts";
import { Runner } from "./engine/runner.ts";
import { Engine } from "./engine/wasm.ts";
import { band, gable } from "./ornament/draw.ts";
import { renderGallery } from "./panels/gallery.ts";
import { renderGlossary } from "./panels/glossary.ts";
import { renderMotifs } from "./panels/motifs.ts";
import { renderStories } from "./panels/stories.ts";
import { renderTutorial } from "./panels/tutorial.ts";
import { loadDraft, saveDraft } from "./share/draft.ts";
import { fromHash, toHash } from "./share/link.ts";
import { upgrade } from "./share/upgrade.ts";
import { setUpCardDialog } from "./ui/card-dialog.ts";
import { byId } from "./ui/dom.ts";
import { Output } from "./ui/output.ts";
import { setUpTabs } from "./ui/tabs.ts";
import { toast } from "./ui/toast.ts";

const UPGRADED = "Kata-kata di program ini sudah disesuaikan dengan MandaiLang terbaru.";

function decorate(): void {
  byId("gable", HTMLElement).append(gable());
  for (const frieze of document.querySelectorAll("[data-frieze]")) {
    frieze.append(band("bindu", 20), band("sancangDuri", 40), band("bindu", 20));
  }
  renderMotifs(byId("motifs", HTMLElement), byId("dyes", HTMLElement), byId("bolang-sources", HTMLElement));
}

async function start(): Promise<void> {
  const response = await fetch(wasmUrl);
  if (!response.ok) throw new Error(`The engine could not be loaded: ${response.status}`);
  const module = await WebAssembly.compile(await response.arrayBuffer());

  const engine = new Engine(module);
  const about = engine.about();
  const tokenizer = new Tokenizer(about.glossary);

  const workspace = byId("workspace", HTMLElement);
  const codePane = byId("code", HTMLElement);
  const scriptPane = byId("script", HTMLElement);
  const runButton = byId("run", HTMLButtonElement);
  const stopButton = byId("stop", HTMLButtonElement);
  const glossToggle = byId("toggle-gloss", HTMLButtonElement);
  const scriptToggle = byId("toggle-script", HTMLButtonElement);
  const output = new Output(byId("output", HTMLElement));
  const openCard = setUpCardDialog();

  const linked = fromHash(location.hash);
  const saved = linked === undefined ? loadDraft() : undefined;
  const found = linked ?? saved ?? EXAMPLES[0]?.code ?? "";
  const source = upgrade(found);
  if (source !== found) {
    if (saved !== undefined) saveDraft(source);
    toast(UPGRADED);
  }

  const editor = new Editor({
    parent: codePane,
    source,
    glossary: about.glossary,
    tokenizer,
    onRun: run,
    onChange: saveDraft,
  });

  const runner = new Runner(module, receive);

  function run(): void {
    if (!runButton.hidden) {
      editor.clearError();
      output.clear();
      setRunning(true);
      runner.run(editor.source);
    }
  }

  function receive(message: FromWorker): void {
    switch (message.type) {
      case "output":
        output.write(message.text, message.truncated);
        return;
      case "ask":
        output.ask((answer) => runner.answer(answer));
        return;
      case "done":
        output.finish(output.transcript ? "Selesai." : "Selesai. Pakai tuliskon untuk menampilkan sesuatu di sini.");
        break;
      case "stopped":
        output.finish("Dihentikan.");
        break;
      case "failed":
        output.fail(message.error, goToLine);
        editor.showError(message.error.line);
        break;
      case "crashed":
        output.finish("Programnya kehabisan memori, jadi dihentikan. Kurangi panjang teks atau isi daftarnya.");
        break;
    }
    setRunning(false);
  }

  function setRunning(running: boolean): void {
    const hadFocus = document.activeElement === runButton || document.activeElement === stopButton;
    runButton.hidden = running;
    stopButton.hidden = !running;
    if (hadFocus) (running ? stopButton : runButton).focus();
  }

  function goToLine(line: number): void {
    showScript(false);
    editor.goToLine(line);
  }

  /** Replaces the program but keeps the old one within reach. */
  function open(source: string, notice = ""): void {
    if (!stopButton.hidden) runner.stop();
    showScript(false);
    const previous = editor.source;
    editor.source = source;
    workspace.scrollIntoView({ block: "start" });
    if (previous !== source && previous.trim()) {
      toast(notice || "Program di editor diganti.", { label: "Kembalikan", run: () => editor.undo() });
    } else if (notice) {
      toast(notice);
    }
  }

  function showGloss(on: boolean): void {
    glossToggle.setAttribute("aria-pressed", String(on));
    workspace.classList.toggle("with-gloss", on);
    editor.remeasure();
  }

  function showScript(on: boolean): void {
    scriptToggle.setAttribute("aria-pressed", String(on));
    if (on) scriptPane.textContent = engine.toBatakScript(editor.source);
    scriptPane.hidden = !on;
    codePane.hidden = on;
  }

  runButton.addEventListener("click", run);
  stopButton.addEventListener("click", () => runner.stop());
  glossToggle.addEventListener("click", () => showGloss(glossToggle.ariaPressed !== "true"));
  scriptToggle.addEventListener("click", () => showScript(scriptToggle.ariaPressed !== "true"));

  byId("format", HTMLButtonElement).addEventListener("click", () => {
    showScript(false);
    const { text, error } = engine.format(editor.source);
    if (error) {
      editor.showError(error.line);
      toast(`Belum bisa dirapikan: ${error.meaning} (baris ${error.line}).`);
    } else if (text === editor.source) {
      toast("Sudah rapi.");
    } else {
      editor.source = text;
    }
  });

  byId("share", HTMLButtonElement).addEventListener("click", async () => {
    history.replaceState(null, "", toHash(editor.source));
    try {
      await navigator.clipboard.writeText(location.href);
      toast("Tautan disalin. Yang membukanya akan melihat program ini.");
    } catch {
      toast("Tautannya ada di bilah alamat. Salin dari sana.");
    }
  });

  byId("card", HTMLButtonElement).addEventListener("click", () => {
    void openCard({ source: editor.source, output: output.transcript, tokenizer });
  });

  window.addEventListener("hashchange", () => {
    const source = fromHash(location.hash);
    if (source !== undefined) {
      const upgraded = upgrade(source);
      open(upgraded, upgraded === source ? "" : UPGRADED);
    } else if (location.hash.startsWith("#kode=")) toast("Tautan ini rusak, jadi programnya tidak bisa dibuka.");
  });

  byId("version", HTMLElement).textContent = about.version;
  renderTutorial(byId("panel-tutorial", HTMLElement), tokenizer, open);
  renderGallery(byId("panel-gallery", HTMLElement), ({ code }) => open(code));
  renderGlossary(byId("panel-glossary", HTMLElement), about.glossary);
  renderStories(byId("panel-stories", HTMLElement), about, ({ code }) => open(code));
  setUpTabs(byId("tabs", HTMLElement));
  showGloss(true);
  runButton.disabled = false;
  // Someone who follows a shared link came for the program.
  if (linked !== undefined) workspace.scrollIntoView({ block: "start" });
}

decorate();
start().catch((error: unknown) => {
  console.error(error);
  byId("output", HTMLElement).textContent =
    "MandaiLang gagal dimuat. Periksa koneksimu, lalu muat ulang halaman ini. Kalau tetap gagal, coba peramban versi terbaru.";
});
