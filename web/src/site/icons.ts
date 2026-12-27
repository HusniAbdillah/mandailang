// Line icons on a 24-unit grid with rounded ends, like the corners of the
// interface. The GitHub mark comes from Octicons (MIT).

const LINES = {
  play: '<path d="M7 5v14l11-7z" fill="currentColor"/>',
  stop: '<path d="M6 6h12v12H6z" fill="currentColor"/>',
  code: '<path d="M8 6l-6 6 6 6M16 6l6 6-6 6M14 4l-4 16"/>',
  examples: '<path d="M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z"/>',
  report: '<path d="M5 21V4M5 4.500c4-2.5 8 2.5 14 0v9c-6 2.5-10-2.5-14 0"/>',
  script: '<path d="M4 20l1-5L16 4l4 4L9 19zM13.5 6.500l4 4"/>',
  meaning: '<path d="M4 6h16M4 11h9M4 18h16" /><path d="M16 11h4" stroke-dasharray="1.5 2.5"/>',
  tidy: '<path d="M4 5h16M9 10h11M9 15h11M4 20h16"/>',
  link: '<path d="M10 14a4 4 0 0 0 5.7 0l4-4A4 4 0 0 0 14 4.3l-1.5 1.5M14 10a4 4 0 0 0-5.7 0l-4 4A4 4 0 0 0 10 19.7l1.5-1.5"/>',
  image: '<path d="M3 4h18v16H3zM3 17l5.5-5.5 5 5 2.5-2.5 5 5"/><path d="M15 8.5h1.5"/>',
  reset: '<path d="M4 4v6h6M4.5 10a8 8 0 1 1-.5 4"/>',
  search: '<path d="M10.5 4a6.5 6.5 0 1 1 0 13 6.5 6.5 0 0 1 0-13zM15.5 15.5L21 21"/>',
  menu: '<path d="M3 6h18M3 12h18M3 18h18"/>',
  check: '<path d="M4 12.5l5.5 5.5L20 6.5"/>',
} as const;

const GITHUB =
  "M8 0c4.42 0 8 3.58 8 8a8.013 8.013 0 0 1-5.45 7.59c-.4.08-.55-.17-.55-.38 0-.27.01-1.13.01-2.2 0-.75-.25-1.23-.54-1.48 1.78-.2 3.65-.88 3.65-3.95 0-.88-.31-1.59-.82-2.15.08-.2.36-1.02-.08-2.12 0 0-.67-.22-2.2.82-.64-.18-1.32-.27-2-.27-.68 0-1.36.09-2 .27-1.53-1.03-2.2-.82-2.2-.82-.44 1.1-.16 1.92-.08 2.12-.51.56-.82 1.28-.82 2.15 0 3.06 1.86 3.75 3.64 3.95-.23.2-.44.55-.51 1.07-.46.21-1.61.55-2.33-.66-.15-.24-.6-.83-1.23-.82-.67.01-.27.38.01.53.34.19.73.9.82 1.13.16.45.68 1.31 2.69.94 0 .67.01 1.3.01 1.49 0 .21-.15.45-.55.38A7.995 7.995 0 0 1 0 8c0-4.42 3.58-8 8-8Z";

export type IconName = keyof typeof LINES | "github";

/** Markup for an icon. It is decoration: the control around it has the name. */
export function iconMarkup(name: IconName): string {
  const shared = 'class="icon" aria-hidden="true" focusable="false"';
  if (name === "github") return `<svg ${shared} viewBox="0 0 16 16" fill="currentColor"><path d="${GITHUB}"/></svg>`;
  return `<svg ${shared} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">${LINES[name]}</svg>`;
}
