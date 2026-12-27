import assert from "node:assert/strict";
import { beforeEach, test } from "node:test";

import { savedDrafts, TabDraft } from "../src/share/draft.ts";

/** Behaves like the browser's: the keys are properties, the methods are not. */
class Memory {
  [key: string]: unknown;
  getItem(key: string): string | null {
    return Object.hasOwn(this, key) ? String(this[key]) : null;
  }
  setItem(key: string, value: string): void {
    this[key] = value;
  }
  removeItem(key: string): void {
    delete this[key];
  }
}

const held = new Set<string>();
const locks = {
  request(name: string, _: unknown, hold: () => unknown): Promise<unknown> {
    if (held.has(name)) return Promise.reject(new DOMException("too late", "TimeoutError"));
    held.add(name);
    return Promise.resolve(hold());
  },
};

const define = (name: string, value: unknown) =>
  Object.defineProperty(globalThis, name, { value, configurable: true, writable: true });
const settled = () => new Promise((resolve) => setTimeout(resolve, 5));

/** Opens the editor in a tab, whose own storage is `session`. */
async function open(session = new Memory(), fresh = false) {
  define("sessionStorage", session);
  const tab = new TabDraft(fresh, (begin) => begin());
  await settled();
  return tab;
}

beforeEach(() => {
  held.clear();
  define("navigator", { locks });
  define("localStorage", new Memory());
});

test("two tabs do not overwrite each other", async () => {
  const [one, two] = [new Memory(), new Memory()];
  const first = await open(one);
  first.save("tuliskon 1");
  const second = await open(two);
  assert.equal(second.found?.source, "tuliskon 1");
  second.save("tuliskon 2");
  first.save("tuliskon 11");
  assert.deepEqual(savedDrafts().map(({ source }) => source).sort(), ["tuliskon 11", "tuliskon 2"]);

  held.clear();
  assert.equal((await open(one)).found?.source, "tuliskon 11", "a reload keeps the program of its tab");
  assert.equal((await open(two)).found?.source, "tuliskon 2");
});

test("a later visit goes on with the same draft", async () => {
  (await open()).save("tuliskon 1");
  held.clear();
  (await open()).save("tuliskon 2");
  assert.deepEqual(savedDrafts().map(({ source }) => source), ["tuliskon 2"]);
});

test("a program from a link leaves the saved one alone", async () => {
  const session = new Memory();
  (await open(session)).save("tuliskon 1");
  held.clear();
  (await open(session, true)).save("tuliskon 2");
  assert.equal(savedDrafts().length, 2);
});

test("a change made before the tab has its draft is not lost", async () => {
  define("sessionStorage", new Memory());
  new TabDraft(false, (begin) => begin()).save("tuliskon 1");
  await settled();
  assert.equal(savedDrafts()[0]?.source, "tuliskon 1");
});

test("the program from before tabs had their own is kept", async () => {
  localStorage.setItem("mandailang.program", "tuliskon 1");
  assert.equal((await open()).found?.source, "tuliskon 1");
  assert.equal(localStorage.getItem("mandailang.program"), null);
});

test("only the newest drafts are kept", async () => {
  for (let i = 0; i < 12; i++) {
    localStorage.setItem(`mandailang.draft.${i}`, JSON.stringify({ source: `tuliskon ${i}`, saved: i + 1 }));
  }
  await open();
  assert.deepEqual(savedDrafts().map(({ saved }) => saved), [12, 11, 10, 9, 8, 7, 6, 5]);
});

test("damaged and blocked storage is not an error", async () => {
  localStorage.setItem("mandailang.draft.x", "{");
  assert.equal((await open()).found, undefined);
  define("localStorage", undefined);
  (await open()).save("tuliskon 1");
  assert.deepEqual(savedDrafts(), []);
});
