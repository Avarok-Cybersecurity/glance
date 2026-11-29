// axe.utils.getElementSource (api-utils.md): the element's outer HTML when short; otherwise
// its opening tag with as many attributes as fit, ending " ...>". Text nodes give their text.

export interface SourceOptions {
  maxLength?: number;
}

/** Default length limit; the spec's 269-character example fits under it (spec gap: value). */
export const DEFAULT_MAX_LENGTH = 300;

export function getElementSource(node: Node | null | undefined, opts: SourceOptions = {}): string {
  if (node === null || node === undefined) return '';
  if (node.nodeType !== Node.ELEMENT_NODE) return node.textContent ?? '';
  const el = node as Element;
  const max = opts.maxLength ?? DEFAULT_MAX_LENGTH;
  const outer = el.outerHTML;
  if (outer.length <= max) return outer;
  let out = `<${el.localName}`;
  for (const a of Array.from(el.attributes)) {
    const piece = ` ${a.name}="${a.value.replace(/&/g, '&amp;').replace(/"/g, '&quot;')}"`;
    if (out.length + piece.length + ' ...>'.length > max) break;
    out += piece;
  }
  return `${out} ...>`;
}
