// Typed wrapper around crates/wasm. Works in the browser, workers, and Node.

export interface LanguageError {
  code: string;
  line: number;
  message: string;
  meaning: string;
  hint: string;
  /** The whole error exactly as the command line prints it. */
  text: string;
}

export interface Progress {
  status: "done" | "paused" | "needs-input" | "failed";
  output: string;
  error?: LanguageError;
}

export type TextResult = { text: string; error?: undefined } | { text?: undefined; error: LanguageError };

export interface GlossaryEntry {
  word: string;
  kind: "keyword" | "builtin";
  indonesian: string;
  literal: string;
  usage: string;
  example: string;
  /** Empty for terms that programmers everywhere use, such as sqrt. */
  source: string;
}

export interface About {
  version: string;
  glossary: GlossaryEntry[];
  poda: { mandailing: string; indonesian: string }[];
  podaSource: string;
}

interface Exports {
  memory: WebAssembly.Memory;
  mdl_input(length: number): number;
  mdl_result(): number;
  mdl_result_len(): number;
  mdl_load(seed: bigint): void;
  mdl_run(budget: number, now: number): void;
  mdl_answer(): void;
  mdl_time_out(seconds: number): void;
  mdl_end_input(): void;
  mdl_format(): void;
  mdl_batak_script(): void;
  mdl_about(): void;
}

export class Engine {
  readonly #exports: Exports;
  readonly #encoder = new TextEncoder();
  readonly #decoder = new TextDecoder();

  constructor(module: WebAssembly.Module) {
    this.#exports = new WebAssembly.Instance(module).exports as unknown as Exports;
  }

  load(source: string, seed: bigint): Progress {
    this.#send(source);
    this.#exports.mdl_load(seed);
    return this.#receive();
  }

  /** Runs for up to `budget` loop iterations and calls. */
  run(budget: number): Progress {
    this.#exports.mdl_run(budget, Date.now() / 1000);
    return this.#receive();
  }

  answer(text: string): Progress {
    this.#send(text);
    this.#exports.mdl_answer();
    return this.#receive();
  }

  timeOut(seconds: number): Progress {
    this.#exports.mdl_time_out(seconds);
    return this.#receive();
  }

  endInput(): Progress {
    this.#exports.mdl_end_input();
    return this.#receive();
  }

  format(source: string): TextResult {
    this.#send(source);
    this.#exports.mdl_format();
    return this.#receive();
  }

  toBatakScript(text: string): string {
    this.#send(text);
    this.#exports.mdl_batak_script();
    return this.#receive<{ text: string }>().text;
  }

  about(): About {
    this.#exports.mdl_about();
    return this.#receive();
  }

  #send(text: string): void {
    const bytes = this.#encoder.encode(text);
    const address = this.#exports.mdl_input(bytes.length);
    // Memory may have grown, so its buffer is looked up on every call.
    new Uint8Array(this.#exports.memory.buffer, address, bytes.length).set(bytes);
  }

  #receive<T>(): T {
    const address = this.#exports.mdl_result();
    const length = this.#exports.mdl_result_len();
    const bytes = new Uint8Array(this.#exports.memory.buffer, address, length);
    return JSON.parse(this.#decoder.decode(bytes)) as T;
  }
}
