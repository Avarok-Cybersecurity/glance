// axe.utils.getElementSource (api-utils.md): the element's outer HTML when short; otherwise its
// opening tag; when even that is too long, attribute values over 20 characters are cut, and if
// it still does not fit, attributes are added while they fit and the tag ends " ...>". The
// steps after the first were observed in the differential suite. Text nodes give their text.

export interface SourceOptions {
  maxLength?: number;
}

/** Default length limit (spec gap: the value; 300 agrees with every observed case). */
export const DEFAULT_MAX_LENGTH = 300;
const VALUE_LIMIT = 20;

const HTML_NS = 'http://www.w3.org/1999/xhtml';
/** HTML, "serializes as void": no end tag, children not serialised. */
const VOID = new Set(['area', 'base', 'basefont', 'bgsound', 'br', 'col', 'embed', 'frame', 'hr', 'img',
  'input', 'keygen', 'link', 'meta', 'param', 'source', 'track', 'wbr']);

const escapeAttr = (v: string): string =>
  v.replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/ /g, '&nbsp;');

/** The serialised start tag. In an XML document the serialiser declares the element's
 * namespace on the clone (` xmlns="…"`); that declaration is not one of its attributes and is
 * left out (differential html-has-lang/20, 21). */
function openingTag(el: Element): string {
  const shallow = el.cloneNode(false) as Element;
  const html = shallow.outerHTML;
  const close = `</${el.localName}>`;
  const open = html.endsWith(close) ? html.slice(0, html.length - close.length) : html;
  const declared = ` xmlns="${el.namespaceURI ?? ''}"`;
  const start = `<${el.nodeName}`;
  return !el.hasAttribute('xmlns') && open.startsWith(start + declared)
    ? start + open.slice(start.length + declared.length)
    : open;
}

/** Whether `el`'s serialisation is certainly longer than `max`, found by summing a lower bound on
 * it over the subtree and stopping as soon as the sum passes `max`, so a large subtree is never
 * serialised just to learn that it does not fit. Each term is at most what the serialiser
 * writes: `<name>` per element and `</name>` unless it is an HTML void element, whose children
 * the serialiser skips (so the walk does too), ` name="value"` per attribute, a text node's
 * characters (escaping only lengthens), a comment's text and `<!---->`. Template contents and
 * shadow trees are left out, which only lowers the bound. */
function exceeds(el: Element, max: number): boolean {
  let total = 0;
  const stack: Node[] = [el];
  for (let n = stack.pop(); n !== undefined; n = stack.pop()) {
    if (n.nodeType === Node.ELEMENT_NODE) {
      const e = n as Element;
      const isVoid = e.namespaceURI === HTML_NS && VOID.has(e.localName);
      total += isVoid ? e.localName.length + 2 : 2 * e.localName.length + 5;
      const attrs = e.attributes;
      for (let i = 0; i < attrs.length; i++) {
        const a = attrs[i] as Attr;
        total += a.localName.length + a.value.length + 4;
      }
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
  if (!exceeds(el, max)) {
    const outer = el.outerHTML;
    if (outer.length <= max) return outer;
  }
  const open = openingTag(el);
  if (open.length <= max) return open;
  const attrs = Array.from(el.attributes).map((a) => {
    const v = a.value.length > VALUE_LIMIT ? `${a.value.slice(0, VALUE_LIMIT)}...` : a.value;
    return ` ${a.name}="${escapeAttr(v)}"`;
  });
  const cut = `<${el.localName}${attrs.join('')}>`;
  if (cut.length <= max) return cut;
  let out = `<${el.localName}`;
  for (const piece of attrs) {
    if (out.length + piece.length + ' ...>'.length > max) break;
    out += piece;
  }
  return `${out} ...>`;
}
