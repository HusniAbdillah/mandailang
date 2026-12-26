// Keeps the current program in this browser. Storage can be blocked, for
// example in private windows; the playground then simply forgets.

const KEY = "mandailang.program";

export function saveDraft(source: string): void {
  try {
    localStorage.setItem(KEY, source);
  } catch {
    // Nothing to do: the program still lives in the editor.
  }
}

export function loadDraft(): string | undefined {
  try {
    return localStorage.getItem(KEY) ?? undefined;
  } catch {
    return undefined;
  }
}
