// Vite plugin that puts the shared head, header, and footer around each page,
// so an HTML file holds only what is particular to it.

import { readFileSync } from "node:fs";

import type { Plugin } from "vite";

import { MOTIFS, type MotifId } from "../ornament/bolang.ts";
import { woven } from "../ornament/woven.ts";
import { MARKETPLACE, REPOSITORY, SITE } from "./address.ts";
import { type IconName, iconMarkup } from "./icons.ts";
import { type Page, PAGES, pictureOf } from "./pages.ts";
import { plainText } from "./plain-text.ts";
import { breadcrumbs, OWNERSHIP, structuredData } from "./search-engines.ts";

const REPORT = `${REPOSITORY}/issues/new/choose`;

const { version } = JSON.parse(readFileSync(new URL("../../package.json", import.meta.url), "utf8")) as { version: string };

/** What a page can name in braces, so that an address is written in one place. */
const VALUES = {
  version,
  repository: REPOSITORY,
  release: `${REPOSITORY}/releases/download/v${version}`,
  marketplace: MARKETPLACE,
};

const CONTENT_SECURITY_POLICY = [
  "default-src 'none'",
  "script-src 'self' 'wasm-unsafe-eval' 'inline-speculation-rules'",
  "style-src 'self' 'unsafe-inline'",
  "font-src 'self' data:",
  "img-src 'self' data: blob:",
  "connect-src 'self'",
  "worker-src 'self'",
  "base-uri 'none'",
  "form-action 'none'",
].join("; ");

/** What every page needs, but would otherwise find only after its styles and scripts. */
const PRELOADS = [
  { file: /(host-grotesk|geist-mono)-latin-wght-normal.*\.woff2$/, as: "font", type: "font/woff2" },
  { file: /mandailang-.*\.wasm$/, as: "fetch", type: "application/wasm" },
];

export function preload(): Plugin {
  return {
    name: "mandailang-preload",
    transformIndexHtml: {
      order: "post",
      handler(_, { bundle, path }) {
        const root = path === "/index.html" ? "./" : "../";
        const files = Object.keys(bundle ?? {});
        return PRELOADS.flatMap(({ file: pattern, as, type }) =>
          files
            .filter((file) => pattern.test(file))
            .map((file) => ({
              tag: "link",
              attrs: { rel: "preload", as, type, crossorigin: true, href: root + file },
              injectTo: "head" as const,
            })),
        );
      },
    },
  };
}

export function layout(): Plugin {
  return {
    name: "mandailang-layout",
    transformIndexHtml: {
      order: "pre",
      handler(html, { path }) {
        // Tools for the people who work on the site are not part of it.
        if (path.startsWith("/scripts/")) return html;
        const page = PAGES.find((candidate) => `/${candidate.path}index.html` === path);
        if (!page) throw new Error(`${path} is missing from src/site/pages.ts`);
        const root = page.path ? "../" : "./";
        return html
          .replaceAll("<!-- loading -->", LOADING)
          .replace("<!-- head -->", head(page))
          .replace("<!-- header -->", header(page, root))
          .replace("<!-- footer -->", page.app ? closing() : footer(root) + closing())
          .replace(/<!-- text (\w+) -->/, (_, name: string) => plainText(name))
          .replace(/<!-- woven (\w+) -->/g, (_, motif: string) => strip(motif))
          .replace(/\{(version|repository|release|marketplace)\}/g, (_, name: keyof typeof VALUES) => VALUES[name])
          .replace(/\{icon (\w+)\}/g, (_, name: string) => iconMarkup(name as IconName));
      },
    },
  };
}

// Whether a page takes part in a transition is decided at its first frame, which
// can come before the style sheet has been read. That is why this one is inline.
const TRANSITIONS = "@media (prefers-reduced-motion: no-preference) { @view-transition { navigation: auto; } }";

const LOADING = `<div class="loading" role="status" aria-label="Memuat editor">${[
  [38, 0],
  [30, 0],
  [54, 2],
  [26, 2],
  [16, 0],
]
  .map(([width, indent]) => `<span style="--w: ${width}%; --x: ${indent}rem"></span>`)
  .join("")}</div>`;

// Pages on the way to a click are prepared while the pointer rests on the link,
// so moving between them feels like switching tabs.
const PRERENDER = JSON.stringify({
  prerender: [{ where: { href_matches: "/*" }, eagerness: "moderate" }],
});

// Vite rewrites addresses that start with "/" so that they fit the page's folder.
function head(page: Page): string {
  const { path, title, description, picture } = page;
  return `
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <meta http-equiv="Content-Security-Policy" content="${CONTENT_SECURITY_POLICY}" />
    <title>${title}</title>
    <meta name="description" content="${description}" />
    <link rel="canonical" href="${SITE}${path}" />
    <meta property="og:type" content="website" />
    <meta property="og:site_name" content="MandaiLang" />
    <meta property="og:title" content="${title}" />
    <meta property="og:description" content="${description}" />
    <meta property="og:url" content="${SITE}${path}" />
    <meta property="og:image" content="${SITE}${pictureOf(page)}" />
    <meta property="og:image:type" content="image/jpeg" />
    <meta property="og:image:width" content="1200" />
    <meta property="og:image:height" content="630" />
    <meta property="og:image:alt" content="MandaiLang: ${picture.join(" ")}" />
    <meta property="og:locale" content="id_ID" />
    <meta name="twitter:card" content="summary_large_image" />
    <meta name="theme-color" content="#0e0a09" />
    <link rel="icon" href="/favicon.ico" sizes="48x48" />
    <link rel="icon" href="/favicon.svg" type="image/svg+xml" />
    <link rel="apple-touch-icon" href="/apple-touch-icon.png" />
    <style>${TRANSITIONS}</style>
    <link rel="stylesheet" href="/src/styles/main.css" />
    <script type="speculationrules">${PRERENDER}</script>
    ${path === "" ? OWNERSHIP + structuredData(description) : breadcrumbs(page)}`;
}

function menuLinks(root: string, current?: Page): string {
  return PAGES.filter(({ menu }) => menu)
    .map((page) => {
      const state = page === current ? ' aria-current="page"' : "";
      const main = page.main ? ' class="in-drawer"' : "";
      return `<a href="${root}${page.path}"${main}${state}>${page.menu}</a>`;
    })
    .join("\n          ");
}

function iconLink(address: string, name: IconName, label: string): string {
  return `<a class="icon-button" href="${address}" target="_blank" rel="noopener" aria-label="${label}" title="${label}">${iconMarkup(name)}</a>`;
}

function header(page: Page, root: string): string {
  const main = PAGES.find((candidate) => candidate.main);
  const action =
    main && main !== page ? `<a class="button light header-action" href="${root}${main.path}">Buka editor</a>` : "";
  return `
    <a class="skip-link" href="#content">Langsung ke isi</a>
    <header class="site-header">
      <div class="site-header-inner">
        <a class="site-logo" href="${root}"><img src="/logo.svg" alt="MandaiLang, ke beranda" width="140" height="32" /></a>
        <nav id="site-menu" class="site-menu drawer" aria-label="Menu utama" popover>
          ${menuLinks(root, page)}
        </nav>
        <div class="site-actions">
          ${iconLink(REPOSITORY, "github", "MandaiLang di GitHub")}
          ${action}
          <button type="button" class="icon-button menu-button" popovertarget="site-menu" aria-label="Menu">{icon menu}</button>
        </div>
      </div>
    </header>`;
}

function footer(root: string): string {
  return `
    <footer class="site-footer">
      ${woven("sancangDuri", "footer")}
      <div class="site-footer-inner">
        <p class="site-footer-note">Programmu berjalan di perangkatmu sendiri dan tidak dikirim ke mana pun.</p>
        <nav class="site-footer-links" aria-label="Menu bawah">
          ${menuLinks(root)}
        </nav>
        <div class="site-footer-links">
          <a href="${REPOSITORY}" target="_blank" rel="noopener">GitHub</a>
          <a href="${MARKETPLACE}" target="_blank" rel="noopener">Ekstensi VS Code</a>
          <a href="${REPORT}" target="_blank" rel="noopener">Laporkan masalah</a>
        </div>
      </div>
      ${WORDMARK}
    </footer>`;
}

/**
 * The name as the logo writes it: its last two shapes, without the roof. At
 * this size plain white would outshout the page, so the golden pillar is the
 * lamp, and the letters lose its light with distance.
 */
const WORDMARK = (() => {
  const logo = readFileSync(new URL("../../public/logo.svg", import.meta.url), "utf8");
  const [letters = "", pillar = ""] = logo.match(/<path [^>]*>/g)?.slice(-2) ?? [];
  const stops = [
    [0, "#f6e3cd"],
    [0.1, "#dcc6b1"],
    [0.28, "#9c8575"],
    [0.55, "#5c4b43"],
    [1, "#352a26"],
  ]
    .map(([offset, color]) => `<stop offset="${offset}" stop-color="${color}"/>`)
    .join("");
  return `<svg class="site-footer-name" viewBox="270 90 833 147" aria-hidden="true" focusable="false">
        <radialGradient id="footer-light" cx="0" cy="0" r="1" gradientUnits="userSpaceOnUse" gradientTransform="translate(754.6 124) scale(540 310)">${stops}</radialGradient>
        ${letters.replace(/fill="[^"]*"/, 'fill="url(#footer-light)"')}${pillar}
      </svg>`;
})();

function strip(motif: string): string {
  if (!(motif in MOTIFS)) throw new Error(`there is no motif called ${motif}`);
  return woven(motif as MotifId, "strip");
}

function closing(): string {
  return `
    <div id="toast" class="toast-region" role="status"></div>
    <noscript>MandaiLang memerlukan JavaScript untuk menjalankan program.</noscript>`;
}
