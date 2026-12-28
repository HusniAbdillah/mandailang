import { button, byId, element } from "../ui/dom.ts";
import { followPointer } from "../ui/pointer-light.ts";
import { toast } from "../ui/toast.ts";

const place = byId("install", HTMLElement);

chooseSystem();
for (const command of place.querySelectorAll("pre.command")) addCopyButton(command);
followPointer(place);

/** Opens the steps for the visitor's own system. Windows is open otherwise. */
function chooseSystem(): void {
  const agent = navigator.userAgent;
  const system = /Mac OS X/.test(agent) ? "macos" : /Linux|X11/.test(agent) ? "linux" : "windows";
  const choice = place.querySelector<HTMLInputElement>(`input[name="system"][value="${system}"]`);
  // A choice that the browser kept from an earlier visit counts more.
  if (choice && place.querySelector<HTMLInputElement>('input[value="windows"]')?.checked) choice.checked = true;
}

function addCopyButton(command: Element): void {
  const text = command.textContent ?? "";
  const copy = button("Salin", async () => {
    try {
      await navigator.clipboard.writeText(text);
      toast("Perintah disalin.");
    } catch {
      toast("Browser tidak mengizinkan menyalin. Pilih teksnya, lalu salin sendiri.");
    }
  });
  copy.ariaLabel = `Salin perintah ${text}`;
  const row = element("div", "command-row");
  command.replaceWith(row);
  row.append(command, copy);
}
