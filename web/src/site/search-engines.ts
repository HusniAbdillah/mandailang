// What search engines read besides the pages themselves.

import type { Plugin } from "vite";

import { PAGES } from "./pages.ts";

export const SITE = "https://mandailang.pages.dev/";
export const REPOSITORY = "https://github.com/mandailang/mandailang";
export const MARKETPLACE = "https://marketplace.visualstudio.com/items?itemName=husniabdillah.mandailang";

/** Proves to Google Search Console who runs the site. It has to stay in place. */
export const OWNERSHIP =
  '<meta name="google-site-verification" content="Hz1gp48LUKhyZc4nKoRRXg4vFZMGOoY4H9u22_J4-Dg" />';

/** Describes the language to search engines, in the terms of schema.org. */
export function structuredData(description: string): string {
  const graph = [
    { "@type": "WebSite", "@id": `${SITE}#site`, name: "MandaiLang", url: SITE, inLanguage: "id" },
    {
      "@type": "SoftwareApplication",
      name: "MandaiLang",
      description,
      url: SITE,
      image: `${SITE}social.png`,
      applicationCategory: "DeveloperApplication",
      operatingSystem: "Browser, Windows, macOS, Linux",
      inLanguage: ["id", "btm"],
      isAccessibleForFree: true,
      offers: { "@type": "Offer", price: 0, priceCurrency: "IDR" },
      license: `${REPOSITORY}/blob/main/LICENSE`,
      downloadUrl: `${REPOSITORY}/releases/latest`,
      sameAs: REPOSITORY,
    },
  ];
  const data = JSON.stringify({ "@context": "https://schema.org", "@graph": graph });
  return `<script type="application/ld+json">${data.replaceAll("<", "\\u003c")}</script>`;
}

export function sitemap(): string {
  const addresses = PAGES.map(({ path }) => `  <url><loc>${SITE}${path}</loc></url>`);
  return [
    '<?xml version="1.0" encoding="UTF-8"?>',
    '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">',
    ...addresses,
    "</urlset>\n",
  ].join("\n");
}

/** Adds the two files that search engines look for at the root of a site. */
export function searchFiles(): Plugin {
  return {
    name: "mandailang-search-files",
    generateBundle() {
      this.emitFile({ type: "asset", fileName: "sitemap.xml", source: sitemap() });
      this.emitFile({
        type: "asset",
        fileName: "robots.txt",
        source: `User-agent: *\nAllow: /\n\nSitemap: ${SITE}sitemap.xml\n`,
      });
    },
  };
}
