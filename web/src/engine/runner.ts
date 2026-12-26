// The page's side of the worker.

import type { FromWorker, ToWorker } from "./protocol.ts";

/** Normally the worker stops within one slice; past this it is replaced. */
const STOP_GRACE_MS = 1000;

export class Runner {
  readonly #module: WebAssembly.Module;
  readonly #onMessage: (message: FromWorker) => void;
  #worker: Worker;
  #stopTimer: number | undefined;

  constructor(module: WebAssembly.Module, onMessage: (message: FromWorker) => void) {
    this.#module = module;
    this.#onMessage = onMessage;
    this.#worker = this.#spawn();
  }

  run(source: string): void {
    this.#post({ type: "run", source });
  }

  answer(text: string): void {
    this.#post({ type: "answer", text });
  }

  stop(): void {
    this.#post({ type: "stop" });
    this.#stopTimer ??= window.setTimeout(() => this.#replace("stopped"), STOP_GRACE_MS);
  }

  #spawn(): Worker {
    const worker = new Worker(new URL("./worker.ts", import.meta.url), { type: "module" });
    worker.onmessage = ({ data }: MessageEvent<FromWorker>) => {
      if (data.type !== "output" && data.type !== "ask") this.#cancelStopTimer();
      this.#onMessage(data);
    };
    worker.onerror = () => this.#replace("crashed");
    worker.postMessage({ type: "init", module: this.#module } satisfies ToWorker);
    return worker;
  }

  #replace(reason: "stopped" | "crashed"): void {
    this.#cancelStopTimer();
    this.#worker.terminate();
    this.#worker = this.#spawn();
    this.#onMessage({ type: reason });
  }

  #cancelStopTimer(): void {
    clearTimeout(this.#stopTimer);
    this.#stopTimer = undefined;
  }

  #post(message: ToWorker): void {
    this.#worker.postMessage(message);
  }
}
