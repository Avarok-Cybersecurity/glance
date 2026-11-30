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

const HTML_NS = 'http://www.w3.org/1999/xhtml';
/** HTML, "serializes as void": no end tag, children not serialised. */
const VOID = new Set(['area', 'base', 'basefont', 'bgsound', 'br', 'col', 'embed', 'frame', 'hr', 'img',
  'input', 'keygen', 'link', 'meta', 'param', 'source', 'track', 'wbr']);

/** Whether `el`'s serialisation is certainly longer than `max`, found by summing a lower bound on
 * it over the subtree and stopping as soon as the sum passes `max`, so a large subtree is never
 * serialised just to learn that it does not fit. Each term is at most what the serialiser
 * writes: `<name>` per element and `</name>` unless it is an HTML void element, whose children
 * the serialiser skips (so the walk does too), a text node's characters (escaping only
 * lengthens), a comment's text and `<!---->`. Attributes, template contents and shadow trees
 * are left out, which only lowers the bound: reading attributes made the walk slower than the
 * few outerHTML reads they save (bench, real pages). */
function exceeds(el: Element, max: number): boolean {
  let total = 0;
  const stack: Node[] = [el];
  for (let n = stack.pop(); n !== undefined; n = stack.pop()) {
    if (n.nodeType === Node.ELEMENT_NODE) {
      const e = n as Element;
      const isVoid = e.namespaceURI === HTML_NS && VOID.has(e.localName);
      total += isVoid ? e.localName.length + 2 : 2 * e.localName.length + 5;
      if (!isVoid) for (let c = e.lastChild; c !== null; c = c.previousSibling) stack.push(c);
    } else if (n.nodeType === Node.TEXT_NODE || n.nodeType === Node.CDATA_SECTION_NODE) {
      total += (n as CharacterData).data.length;
    } else if (n.nodeType === Node.COMMENT_NODE) {
      total += (n as CharacterData).data.length + 7;
    }
    if (total > max) return true;
  }
  return false;
}

export function getElementSource(node: Node | null | undefined, opts: SourceOptions = {}): string {
  if (node === null || node === undefined) return '';
  if (node.nodeType !== Node.ELEMENT_NODE) return node.textContent ?? '';
  const el = node as Element;
  const max = opts.maxLength ?? DEFAULT_MAX_LENGTH;
  const limit = opts.attrLimit ?? DEFAULT_ATTR_LIMIT;
  if (!exceeds(el, max)) {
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
