import { MOTIFS } from "../ornament/bolang.ts";
import { DYES, MEANINGS, SOURCES } from "../ornament/bolang-meanings.ts";
import { band } from "../ornament/draw.ts";
import { element, externalLink } from "../ui/dom.ts";

export function renderMotifs(motifs: HTMLElement, dyes: HTMLElement, sources: HTMLElement): void {
  for (const { motif, shape, meaning } of MEANINGS) {
    motifs.append(
      element(
        "li",
        "motif",
        band(motif, 72),
        element("h3", "", MOTIFS[motif].name),
        element("p", "", shape),
        element("p", "motif-meaning", meaning),
      ),
    );
  }
  for (const { name, color, dye, meaning } of DYES) {
    dyes.append(
      element(
        "li",
        `dye swatch-${dye}`,
        element("strong", "", name),
        element("span", "", color),
        element("p", "", meaning),
      ),
    );
  }
  sources.append("Sumber: ");
  for (const [index, { label, url }] of SOURCES.entries()) {
    if (index > 0) sources.append("; ");
    sources.append(externalLink(label, url));
  }
}
