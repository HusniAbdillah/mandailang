// The code editor: CodeMirror plus what is specific to MandaiLang.

import { closeBrackets, closeBracketsKeymap } from "@codemirror/autocomplete";
import { defaultKeymap, history, historyKeymap, indentWithTab, undo } from "@codemirror/commands";
import { EditorState, StateEffect, StateField, Transaction } from "@codemirror/state";
import {
  Decoration,
  type DecorationSet,
  drawSelection,
  EditorView,
  highlightActiveLine,
  keymap,
  lineNumbers,
} from "@codemirror/view";

import type { GlossaryEntry } from "../engine/wasm.ts";
import { annotations } from "./annotations.ts";
import { language } from "./language.ts";
import type { Tokenizer } from "./tokens.ts";

interface Options {
  parent: HTMLElement;
  source: string;
  glossary: readonly GlossaryEntry[];
  tokenizer: Tokenizer;
  onRun: () => void;
  onChange: (source: string) => void;
}

const markError = StateEffect.define<number | null>();
const errorLine = Decoration.line({ class: "error-line" });

/** The line of the latest error, until the program is edited. */
const errorField = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(marks, transaction) {
    let next = transaction.docChanged ? Decoration.none : marks;
    for (const effect of transaction.effects) {
      if (!effect.is(markError)) continue;
      next = effect.value === null ? Decoration.none : Decoration.set(errorLine.range(effect.value));
    }
    return next;
  },
  provide: (field) => EditorView.decorations.from(field),
});

export class Editor {
  readonly #view: EditorView;

  constructor(options: Options) {
    this.#view = new EditorView({
      parent: options.parent,
      state: EditorState.create({
        doc: options.source,
        extensions: [
          keymap.of([
            {
              key: "Mod-Enter",
              run: () => {
                options.onRun();
                return true;
              },
            },
          ]),
          lineNumbers(),
          history(),
          drawSelection(),
          highlightActiveLine(),
          closeBrackets(),
          EditorView.lineWrapping,
          EditorState.tabSize.of(4),
          keymap.of([...closeBracketsKeymap, ...defaultKeymap, ...historyKeymap, indentWithTab]),
          annotations(options.tokenizer),
          language(options.glossary),
          errorField,
          EditorView.contentAttributes.of({
            "aria-label": "Kode program",
            // CodeMirror releases Tab after Escape.
            "aria-description": "Tekan Escape lalu Tab untuk keluar dari editor.",
          }),
          EditorView.updateListener.of((update) => {
            if (update.docChanged) options.onChange(update.state.doc.toString());
          }),
        ],
      }),
    });
  }

  get source(): string {
    return this.#view.state.doc.toString();
  }

  /** Replaces the program in one step that `undo` can revert. */
  set source(text: string) {
    this.#view.dispatch({
      changes: { from: 0, to: this.#view.state.doc.length, insert: text },
      selection: { anchor: 0 },
    });
    this.#view.scrollDOM.scrollTop = 0;
  }

  /** Adds text at the end without moving the page, and not as a step for `undo`. */
  append(text: string): void {
    this.#view.dispatch({
      changes: { from: this.#view.state.doc.length, insert: text },
      annotations: Transaction.addToHistory.of(false),
    });
  }

  undo(): void {
    undo(this.#view);
  }

  showError(line: number): void {
    const { doc } = this.#view.state;
    if (line < 1 || line > doc.lines) return;
    this.#view.dispatch({ effects: markError.of(doc.line(line).from) });
  }

  clearError(): void {
    this.#view.dispatch({ effects: markError.of(null) });
  }

  goToLine(line: number): void {
    const { doc } = this.#view.state;
    const { from, to } = doc.line(Math.min(Math.max(line, 1), doc.lines));
    this.#view.dispatch({ selection: { anchor: to }, effects: EditorView.scrollIntoView(from, { y: "center" }) });
    this.#view.focus();
  }

  /** Call after a style change that affects line height. */
  remeasure(): void {
    this.#view.requestMeasure();
  }
}
