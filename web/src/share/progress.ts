// Remembers in this browser which lessons have been tried.

const KEY = "mandailang.lessons";

export function finishedLessons(): Set<number> {
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    return new Set(Array.isArray(saved) ? saved.filter((item) => Number.isInteger(item)) : []);
  } catch {
    return new Set();
  }
}

export function finishLesson(number: number): void {
  try {
    localStorage.setItem(KEY, JSON.stringify([...finishedLessons().add(number)]));
  } catch {
    // Storage is blocked: the marks last until the page is closed.
  }
}
