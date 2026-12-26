// The output pane: program output, the answer box for `sapai`, and errors.

import type { LanguageError } from "../engine/wasm.ts";
import { button, element } from "./dom.ts";

/** Older output is dropped beyond this many characters to keep the page fast. */
const MAX_LENGTH = 50_000;

export class Output {
  readonly #root: HTMLElement;
  #text = element("div", "output-text");
  #form: HTMLFormElement | undefined;
  #length = 0;

  constructor(root: HTMLElement) {
    this.#root = root;
  }

  /** What the pane shows, including the user's answers. */
  get transcript(): string {
    return this.#text.textContent ?? "";
  }

  clear(): void {
    this.#text = element("div", "output-text");
    this.#form = undefined;
    this.#length = 0;
    this.#root.replaceChildren(this.#text);
  }

  write(text: string, truncated = false): void {
    if (truncated) this.#noteTruncation();
    this.#text.append(text);
    this.#length += text.length;
    while (this.#length > MAX_LENGTH && this.#text.childNodes.length > 1) {
      this.#length -= this.#text.firstChild?.textContent?.length ?? 0;
      this.#text.firstChild?.remove();
      this.#noteTruncation();
    }
    this.#root.scrollTop = this.#root.scrollHeight;
  }

  ask(onAnswer: (answer: string) => void): void {
    const input = element("input", "answer-input");
    input.setAttribute("aria-label", "Jawabanmu");
    input.autocomplete = "off";
    input.autocapitalize = "off";
    input.spellcheck = false;
    input.enterKeyHint = "send";
    const send = element("button", "button", "Kirim");
    const form = element("form", "answer", input, send);
    form.addEventListener("submit", (event) => {
      event.preventDefault();
      this.#endQuestion();
      this.write(`${input.value}\n`);
      onAnswer(input.value);
    });
    this.#form = form;
    this.#root.append(form);
    input.focus();
    form.scrollIntoView({ block: "nearest" });
  }

  finish(message: string): void {
    this.#endQuestion();
    this.#root.append(element("p", "output-note", message));
    this.#root.scrollTop = this.#root.scrollHeight;
  }

  fail(error: LanguageError, onGoToLine: (line: number) => void): void {
    this.#endQuestion();
    const box = element(
      "div",
      "output-error",
      element("p", "error-title", `Sala [${error.code}] baris ${error.line}: ${error.message}`),
      element("p", "", `Artinya: ${error.meaning}.`),
      element("p", "", `Saran: ${error.hint}`),
      button(`Lihat baris ${error.line}`, () => onGoToLine(error.line)),
    );
    this.#root.append(box);
    box.scrollIntoView({ block: "nearest" });
  }

  #endQuestion(): void {
    this.#form?.remove();
    this.#form = undefined;
  }

  #noteTruncation(): void {
    if (this.#root.querySelector(".output-truncated")) return;
    this.#root.prepend(
      element("p", "output-note output-truncated", "Keluarannya sangat panjang, jadi bagian awalnya tidak ditampilkan."),
    );
  }
}
