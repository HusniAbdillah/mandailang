// Keeps programs in this browser, one draft for each tab, so that two tabs
// never overwrite each other. Storage can be blocked, for example in private
// windows; the playground then simply forgets.

export interface Draft {
  id: string;
  source: string;
  /** When it was last changed, in milliseconds since 1970. */
  saved: number;
}

const PREFIX = "mandailang.draft.";
/** The id of the draft that belongs to this tab. It survives a reload. */
const TAB = "mandailang.tab";
/** Where the only program was kept before every tab had its own. */
const SINGLE = "mandailang.program";
const KEPT = 8;
/** A page that is being left can hold on to its draft for a moment. */
const PATIENCE_MS = 500;

function attempt<T>(action: () => T): T | undefined {
  try {
    return action();
  } catch {
    // The program still lives in the editor.
    return undefined;
  }
}

function read(key: string): Draft | undefined {
  return attempt(() => {
    const { source, saved } = JSON.parse(localStorage.getItem(key) ?? "") as Partial<Draft>;
    if (typeof source !== "string" || typeof saved !== "number") return undefined;
    return { id: key.slice(PREFIX.length), source, saved };
  });
}

/** All drafts in this browser that hold something, newest first. */
export function savedDrafts(): Draft[] {
  const keys = attempt(() => Object.keys(localStorage)) ?? [];
  return keys
    .filter((key) => key.startsWith(PREFIX))
    .flatMap((key) => read(key) ?? [])
    .filter(({ source }) => source.trim())
    .sort((a, b) => b.saved - a.saved);
}

/** Resolves to whether this tab now is the only one that writes to `id`. */
function claim(id: string): Promise<boolean> {
  const locks = globalThis.navigator?.locks;
  if (!locks) return Promise.resolve(true);
  return new Promise((resolve) => {
    // The lock is held until the page goes away.
    const hold = () => {
      resolve(true);
      return new Promise<never>(() => {});
    };
    locks.request(PREFIX + id, { signal: AbortSignal.timeout(PATIENCE_MS) }, hold).catch(() => resolve(false));
  });
}

export class TabDraft {
  /** What this tab had open, or else the newest program in this browser. */
  readonly found: Draft | undefined;
  /** Known once it is certain that no other tab writes to it. */
  #id: string | undefined;
  #waiting: string | undefined;

  /**
   * `fresh` leaves all earlier drafts as they are, for a program from a link.
   * `whenShown` waits for a page that was only prepared in advance, because
   * that one must not take a draft yet.
   */
  constructor(fresh: boolean, whenShown: (begin: () => void) => void) {
    moveSingle();
    const own = attempt(() => sessionStorage.getItem(TAB)) ?? undefined;
    this.found = (own === undefined ? undefined : read(PREFIX + own)) ?? savedDrafts()[0];
    const wanted = fresh ? undefined : this.found?.id;
    whenShown(() => void this.#settle(wanted));
  }

  get id(): string | undefined {
    return this.#id;
  }

  save(source: string): void {
    if (this.#id === undefined) {
      this.#waiting = source;
      return;
    }
    const draft = JSON.stringify({ source, saved: Date.now() });
    attempt(() => localStorage.setItem(PREFIX + this.#id, draft));
  }

  async #settle(wanted: string | undefined): Promise<void> {
    let id = wanted;
    if (id === undefined || !(await claim(id))) {
      id = crypto.randomUUID();
      await claim(id);
    }
    this.#id = id;
    attempt(() => sessionStorage.setItem(TAB, id));
    if (this.#waiting !== undefined) this.save(this.#waiting);
    for (const { id: old } of savedDrafts().slice(KEPT)) {
      if (old !== id) attempt(() => localStorage.removeItem(PREFIX + old));
    }
  }
}

function moveSingle(): void {
  attempt(() => {
    const source = localStorage.getItem(SINGLE);
    if (source === null) return;
    localStorage.setItem(PREFIX + crypto.randomUUID(), JSON.stringify({ source, saved: 0 }));
    localStorage.removeItem(SINGLE);
  });
}
