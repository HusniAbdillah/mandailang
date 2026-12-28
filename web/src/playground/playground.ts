// The editor with its results: used on the home page, in lessons, and full size.

import { Editor } from "../editor/editor.ts";
import type { Language } from "../engine/load.ts";
import type { FromWorker } from "../engine/protocol.ts";
import { Runner } from "../engine/runner.ts";
import { element } from "../ui/dom.ts";
import { icon } from "../ui/icon.ts";
import { Output } from "../ui/output.ts";

interface Options {
  parent: HTMLElement;
  language: Language;
  source: string;
  /** Controls on the left of the bar. */
  tools?: HTMLElement[];
  /** Controls next to the heading of the results. */
  resultTools?: HTMLElement[];
  onChange?: (source: string) => void;
  /** Called when a run ends by itself, with or without an error in the program. */
  onFinish?: () => void;
}

export class Playground {
  readonly #language: Language;
  readonly #editor: Editor;
  readonly #runner: Runner;
  readonly #output: Output;
  readonly #onFinish: (() => void) | undefined;
  readonly #root = element("div", "playground");
  readonly #code = element("div", "code");
  readonly #script = element("pre", "script");
  readonly #run = runButton("play", "Jalankan", "dalankon", "run");
  readonly #stop = runButton("stop", "Hentikan", "antak", "run stop");

  constructor({ parent, language, source, tools = [], resultTools = [], onChange, onFinish }: Options) {
    this.#language = language;
    this.#onFinish = onFinish;

    const log = element("div", "output", element("p", "output-note", "Tekan Jalankan untuk melihat hasilnya di sini."));
    log.role = "log";
    log.ariaLabel = "Hasil program";
    log.tabIndex = 0;
    this.#output = new Output(log);
    this.#script.lang = "btm-Batk";
    this.#script.hidden = true;
    this.#stop.hidden = true;
    this.#run.title = "Ctrl + Enter";
    this.#run.addEventListener("click", () => this.run());
    this.#stop.addEventListener("click", () => this.#runner.stop());

    this.#root.append(
      element("div", "playground-bar", element("div", "tools", ...tools), this.#run, this.#stop),
      element(
        "div",
        "playground-panes",
        element("div", "code-pane", this.#code, this.#script),
        element(
          "div",
          "results",
          element("div", "results-bar", element("h2", "", "Hasil"), element("div", "tools", ...resultTools)),
          log,
        ),
      ),
    );
    parent.replaceChildren(this.#root);

    this.#editor = new Editor({
      parent: this.#code,
      source,
      glossary: language.about.glossary,
      tokenizer: language.tokenizer,
      onRun: () => this.run(),
      onChange: (text) => onChange?.(text),
    });
    this.#runner = new Runner(language.module, (message) => this.#receive(message));
    this.showGloss(true);
  }

  get source(): string {
    return this.#editor.source;
  }

  /** Everything the last run showed. */
  get transcript(): string {
    return this.#output.transcript;
  }

  get showsGloss(): boolean {
    return this.#root.classList.contains("with-gloss");
  }

  get showsScript(): boolean {
    return !this.#script.hidden;
  }

  run(): void {
    if (this.#run.hidden) return;
    this.#editor.clearError();
    this.#output.clear();
    this.#setRunning(true);
    this.#runner.run(this.#editor.source);
  }

  /** Replaces the program in one step that `undo` can revert. */
  open(source: string): void {
    if (this.#run.hidden) this.#runner.stop();
    this.showScript(false);
    this.#output.clear();
    this.#editor.source = source;
  }

  /** Writes the program letter by letter, then runs it. Any touch finishes it at once. */
  async type(source: string, delay: number): Promise<void> {
    let written = 0;
    const pause = (time: number) => new Promise((resolve) => setTimeout(resolve, time));
    const hurry = new AbortController();
    for (const event of ["pointerdown", "keydown", "click"]) {
      const finish = (): void => {
        this.#editor.append(source.slice(written));
        written = source.length;
        hurry.abort();
      };
      this.#root.addEventListener(event, finish, { capture: true, signal: hurry.signal });
    }
    await pause(delay);
    while (written < source.length) {
      this.#editor.append(source.charAt(written++));
      await pause(source[written] === "\n" ? 190 : 34);
    }
    if (hurry.signal.aborted) return;
    hurry.abort();
    this.run();
  }

  undo(): void {
    this.#editor.undo();
  }

  showError(line: number): void {
    this.showScript(false);
    this.#editor.showError(line);
  }

  showGloss(on: boolean): void {
    this.#root.classList.toggle("with-gloss", on);
    this.#editor.remeasure();
  }

  showScript(on: boolean): void {
    if (on) this.#script.textContent = this.#language.engine.toBatakScript(this.#editor.source);
    this.#script.hidden = !on;
    this.#code.hidden = on;
  }

  #receive(message: FromWorker): void {
    switch (message.type) {
      case "output":
        this.#output.write(message.text, message.truncated);
        return;
      case "ask":
        this.#output.ask((answer) => this.#runner.answer(answer));
        return;
      case "done":
        this.#output.finish(
          this.#output.transcript ? "Selesai." : "Selesai. Pakai tuliskon untuk menampilkan sesuatu di sini.",
        );
        this.#onFinish?.();
        break;
      case "stopped":
        this.#output.finish("Dihentikan.");
        break;
      case "failed":
        this.#output.fail(message.error, (line) => {
          this.showScript(false);
          this.#editor.goToLine(line);
        });
        this.#editor.showError(message.error.line);
        this.#onFinish?.();
        break;
      case "crashed":
        this.#output.finish("Programnya kehabisan memori, jadi dihentikan. Kurangi panjang teks atau isi listnya.");
        break;
    }
    this.#setRunning(false);
  }

  #setRunning(running: boolean): void {
    const hadFocus = document.activeElement === this.#run || document.activeElement === this.#stop;
    this.#run.hidden = running;
    this.#stop.hidden = !running;
    if (hadFocus) (running ? this.#stop : this.#run).focus();
  }
}

function runButton(name: "play" | "stop", label: string, mandailing: string, className: string): HTMLButtonElement {
  const companion = element("span", "companion", mandailing);
  companion.lang = "btm";
  const button = element("button", className, icon(name), element("span", "", label, companion));
  button.type = "button";
  return button;
}
