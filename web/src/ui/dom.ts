// Small helpers for building elements. Text always goes in as text nodes, so
// nothing a program or a link contains can become markup.

type Child = Node | string;

export function element<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  className = "",
  ...children: Child[]
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (className) node.className = className;
  node.append(...children);
  return node;
}

export function button(label: string, onClick: () => void, className = "button"): HTMLButtonElement {
  const node = element("button", className, label);
  node.type = "button";
  node.addEventListener("click", onClick);
  return node;
}

export function externalLink(label: string, url: string): HTMLAnchorElement {
  const node = element("a", "", label);
  node.href = url;
  node.target = "_blank";
  node.rel = "noopener";
  return node;
}

/** Finds an element that `index.html` is known to contain. */
export function byId<T extends HTMLElement>(id: string, type: new () => T): T {
  const node = document.getElementById(id);
  if (!(node instanceof type)) throw new Error(`index.html has no ${type.name} with id "${id}"`);
  return node;
}
