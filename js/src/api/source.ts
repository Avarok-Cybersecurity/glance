// axe.utils.getElementSource (api-utils.md): the element's outer HTML when short. Otherwise the
// opening tag, written from the attributes with their values as they are (no escaping: `&`,
// `"`, `<` and no-break spaces appear raw). When that full tag is longer than the limit, every
// value over `attrLimit` characters is cut and ends "...". Attributes are then added while the
// tag, plus room for " ...>", still fits; a tag holding them all ends ">", one that dropped some
// ends " ...>" (so a full tag 1 to 4 characters under the limit still drops its last attribute).
// Observed in the differential suite (blink/09-18) and on recorded pages (conformance/real-pages).
// Text nodes give their text.

export interface SourceOptions {
  maxLength?: number;
  attrLimit?: number;
}

/** Default length limit (spec gap: the value; 300 agrees with every observed case). */
export const DEFAULT_MAX_LENGTH = 300;
/** Default attribute value limit (blink/11; 20 agrees with every observed case). */
export const DEFAULT_ATTR_LIMIT = 20;
const DROPPED = ' ...>';

const piece = (name: string, value: string): string => ` ${name}="${value}"`;

export function getElementSource(node: Node | null | undefined, opts: SourceOptions = {}): string {
  if (node === null || node === undefined) return '';
  if (node.nodeType !== Node.ELEMENT_NODE) return node.textContent ?? '';
  const el = node as Element;
  const max = opts.maxLength ?? DEFAULT_MAX_LENGTH;
  const limit = opts.attrLimit ?? DEFAULT_ATTR_LIMIT;
  // outerHTML is never shorter than textContent, so a long text skips serialising the subtree.
  if ((el.textContent ?? '').length <= max) {
    const outer = el.outerHTML;
    if (outer.length <= max) return outer;
  }
  const start = `<${el.localName}`;
  const attrs = Array.from(el.attributes);
  const full = attrs.map((a) => piece(a.name, a.value));
  const pieces = start.length + full.join('').length + 1 > max
    ? attrs.map((a) => piece(a.name, a.value.length > limit ? `${a.value.slice(0, limit)}...` : a.value))
    : full;
  let out = start;
  for (const p of pieces) {
    if (out.length + p.length + DROPPED.length > max) return out + DROPPED;
    out += p;
  }
  return `${out}>`;
}
