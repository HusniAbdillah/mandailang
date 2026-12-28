// Messages between the page and the worker that runs programs.

import type { LanguageError } from "./wasm.ts";

export const TIME_LIMIT_SECONDS = 10;

export type ToWorker =
  | { type: "init"; module: WebAssembly.Module }
  | { type: "run"; source: string }
  | { type: "answer"; text: string }
  | { type: "stop" };

export type FromWorker =
  /** `truncated` means earlier output of this batch was left out. */
  | { type: "output"; text: string; truncated: boolean }
  | { type: "ask" }
  | { type: "done" }
  | { type: "failed"; error: LanguageError }
  | { type: "stopped" }
  | { type: "crashed" };
