// axe.utils.shadowSelect / shadowSelectAll (api-utils.md): a cross-tree selector is a string,
// or an array of shadow-host selectors followed by the selector inside the innermost open
// shadow root. Each step runs the browser's querySelectorAll, so invalid selectors throw its
// DOMException.

function steps(sel: unknown): string[] {
  if (Array.isArray(sel)) return sel.map((s) => String(s));
  return [String(sel)];
}

/** Every element `sel` selects, starting in `scope` (a document or shadow root). */
export function shadowSelectAllIn(scope: ParentNode, sel: unknown): Element[] {
  const path = steps(sel);
  let scopes: ParentNode[] = [scope];
  let found: Element[] = [];
  path.forEach((s, i) => {
    found = scopes.flatMap((sc) => Array.from(sc.querySelectorAll(s)));
    if (i < path.length - 1) {
      scopes = found.flatMap((h) => (h.shadowRoot === null ? [] : [h.shadowRoot]));
    }
  });
  return found;
}

export function shadowSelectAll(doc: Document, sel: unknown): Element[] {
  if (typeof sel !== 'string' && !Array.isArray(sel)) {
    doc.querySelectorAll(String(sel));
  }
  return shadowSelectAllIn(doc, sel);
}

export function shadowSelect(doc: Document, sel: unknown): Element | null {
  return shadowSelectAll(doc, sel)[0] ?? null;
}
