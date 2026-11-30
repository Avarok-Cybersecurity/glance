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

export function getElementSource(node: Node | null | undefined, opts: SourceOptions = {}): string {
  if (node === null || node === undefined) return '';
  if (node.nodeType !== Node.ELEMENT_NODE) return node.textContent ?? '';
  const el = node as Element;
  const max = opts.maxLength ?? DEFAULT_MAX_LENGTH;
  // outerHTML is never shorter than textContent, so a long text skips serialising the subtree.
  if ((el.textContent ?? '').length <= max) {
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
