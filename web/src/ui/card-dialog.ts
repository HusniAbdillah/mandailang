// Preview and download of the code card.

import { drawCard } from "../share/card/card.ts";
import type { CardContent } from "../share/card/fit.ts";
import type { Shape } from "../share/card/layout.ts";
import { SITE } from "../site/address.ts";
import { byId } from "./dom.ts";
import { toast } from "./toast.ts";

const FILE_NAME = "mandailang.png";
/** Goes along with the image. The link is part of it because apps drop a separate one. */
const CAPTION = `Program dalam bahasa Mandailing, ditulis di MandaiLang.\n\nCoba juga: ${SITE}`;

export function setUpCardDialog(): (content: CardContent) => Promise<void> {
  const dialog = byId("card-dialog", HTMLDialogElement);
  const canvas = byId("card-canvas", HTMLCanvasElement);
  const hint = byId("card-hint", HTMLParagraphElement);
  const share = byId("card-share", HTMLButtonElement);

  const shapes = [...dialog.querySelectorAll<HTMLInputElement>("input[name=card-shape]")];
  let content: CardContent | undefined;

  async function redraw(): Promise<void> {
    if (!content) return;
    await drawCard(canvas, content, shapes.find(({ checked }) => checked)?.value as Shape);
    share.hidden = !navigator.canShare?.({ files: [await toFile(canvas)] });
  }
  for (const shape of shapes) shape.addEventListener("change", () => void redraw());

  byId("card-close", HTMLButtonElement).addEventListener("click", () => dialog.close());
  byId("card-download", HTMLButtonElement).addEventListener("click", async () => {
    const link = document.createElement("a");
    link.href = URL.createObjectURL(await toBlob(canvas));
    link.download = FILE_NAME;
    link.click();
    URL.revokeObjectURL(link.href);
  });
  share.addEventListener("click", async () => {
    try {
      await navigator.share({ files: [await toFile(canvas)], text: CAPTION });
    } catch (error) {
      if (error instanceof DOMException && error.name === "AbortError") return;
      toast("Gambarnya tidak bisa dibagikan dari sini. Download dulu, lalu bagikan filenya.");
    }
  });

  return async (next) => {
    content = next;
    hint.hidden = next.output !== "";
    await redraw();
    dialog.showModal();
  };
}

async function toFile(canvas: HTMLCanvasElement): Promise<File> {
  return new File([await toBlob(canvas)], FILE_NAME, { type: "image/png" });
}

function toBlob(canvas: HTMLCanvasElement): Promise<Blob> {
  return new Promise((resolve, reject) => {
    canvas.toBlob((blob) => (blob ? resolve(blob) : reject(new Error("The canvas is empty"))), "image/png");
  });
}
