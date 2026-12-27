// Loads the language once per page: the compiled engine and its vocabulary.

import { Tokenizer } from "../editor/tokens.ts";
import wasmUrl from "./mandailang.wasm?url";
import { type About, Engine } from "./wasm.ts";

export interface Language {
  module: WebAssembly.Module;
  engine: Engine;
  about: About;
  tokenizer: Tokenizer;
}

export async function loadLanguage(): Promise<Language> {
  const response = await fetch(wasmUrl);
  if (!response.ok) throw new Error(`The engine could not be loaded: ${response.status}`);
  const module = await WebAssembly.compile(await response.arrayBuffer());
  const engine = new Engine(module);
  const about = engine.about();
  return { module, engine, about, tokenizer: new Tokenizer(about.glossary) };
}
