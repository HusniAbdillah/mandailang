// Runs one program at a time in short slices, so that a stop request or an
// answer can arrive between them.

import { type FromWorker, TIME_LIMIT_SECONDS, type ToWorker } from "./protocol.ts";
import { Engine, type Progress } from "./wasm.ts";

const SLICE_MS = 12;
const FLUSH_MS = 50;
/** Work per engine call; a fraction of a millisecond. */
const BUDGET = 10_000;
/** A page cannot show more than this usefully, so longer batches are cut. */
const MAX_BATCH = 20_000;

interface Session {
  engine: Engine;
  /** Time spent computing. Waiting for an answer does not count. */
  spent: number;
  output: string;
  truncated: boolean;
  flushedAt: number;
}

let module: WebAssembly.Module | undefined;
let session: Session | undefined;

// Unlike setTimeout, a message channel resumes without a minimum delay.
const resume = new MessageChannel();
resume.port1.onmessage = () => guard(step);

self.onmessage = ({ data }: MessageEvent<ToWorker>) => {
  switch (data.type) {
    case "init":
      module = data.module;
      break;
    case "run":
      guard(() => start(data.source));
      break;
    case "answer":
      guard(() => {
        session?.engine.answer(data.text);
        step();
      });
      break;
    case "stop":
      if (session) {
        flush(session);
        finish({ type: "stopped" });
      }
      break;
  }
};

function post(message: FromWorker): void {
  self.postMessage(message);
}

function finish(message: FromWorker): void {
  session = undefined;
  post(message);
}

/** The engine reports its own errors; an exception means it ran out of memory. */
function guard(action: () => void): void {
  try {
    action();
  } catch {
    finish({ type: "crashed" });
  }
}

function start(source: string): void {
  if (!module) return;
  // A fresh instance per run gives back all memory the last one used.
  const engine = new Engine(module);
  const [seed] = crypto.getRandomValues(new BigUint64Array(1));
  session = { engine, spent: 0, output: "", truncated: false, flushedAt: performance.now() };
  const progress = engine.load(source, seed);
  if (progress.status === "failed") settle(session, progress);
  else step();
}

function step(): void {
  const current = session;
  if (!current) return;

  const started = performance.now();
  let now = started;
  let progress: Progress;
  do {
    progress = current.engine.run(BUDGET);
    collect(current, progress.output);
    now = performance.now();
  } while (progress.status === "paused" && now - started < SLICE_MS);

  current.spent += now - started;
  if (progress.status === "paused" && current.spent > TIME_LIMIT_SECONDS * 1000) {
    progress = current.engine.timeOut(TIME_LIMIT_SECONDS);
  }
  if (progress.status !== "paused") {
    settle(current, progress);
    return;
  }
  if (now - current.flushedAt > FLUSH_MS) {
    flush(current);
    current.flushedAt = now;
  }
  resume.port2.postMessage(null);
}

function settle(current: Session, progress: Progress): void {
  flush(current);
  if (progress.status === "needs-input") post({ type: "ask" });
  else if (progress.error) finish({ type: "failed", error: progress.error });
  else finish({ type: "done" });
}

function collect(current: Session, output: string): void {
  current.output += output;
  if (current.output.length > MAX_BATCH) {
    current.output = current.output.slice(-MAX_BATCH / 2);
    current.truncated = true;
  }
}

function flush(current: Session): void {
  if (!current.output) return;
  post({ type: "output", text: current.output, truncated: current.truncated });
  current.output = "";
  current.truncated = false;
}
