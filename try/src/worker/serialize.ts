// Evaluated inside the cloud browser after the page settles: the rendered DOM as HTML, with what
// plain serialization would lose written back into it first. Form state becomes attributes;
// style rules inserted through the CSSOM (CSS-in-JS) replace their <style> element's text;
// constructed (adopted) style sheets become <style> elements; open shadow roots are serialized
// as declarative shadow DOM. Kept as source text: it runs in the page, not in the Worker.
// Not kept: canvas pixels, closed shadow roots, images the page had not loaded yet (lazy).

export interface Serialized {
  html: string;
  baseUrl: string;
  title: string;
}

export const SERIALIZE_DOM = `(() => {
  const sheetText = (sheet) => {
    try { return Array.from(sheet.cssRules, (r) => r.cssText).join('\\n'); } catch { return null; }
  };
  const fixStyles = (root) => {
    for (const style of root.querySelectorAll('style')) {
      const text = style.sheet ? sheetText(style.sheet) : null;
      if (text !== null) style.textContent = text;
    }
  };
  const adopt = (root, into) => {
    const sheets = root.adoptedStyleSheets || [];
    if (sheets.length === 0) return;
    const style = document.createElement('style');
    style.textContent = sheets.map(sheetText).filter((t) => t !== null).join('\\n');
    into.prepend(style);
  };
  for (const el of document.querySelectorAll('input')) {
    if (el.type === 'checkbox' || el.type === 'radio') el.toggleAttribute('checked', el.checked);
    else if (el.type !== 'password' && el.type !== 'file') el.setAttribute('value', el.value);
  }
  for (const el of document.querySelectorAll('textarea')) el.textContent = el.value;
  for (const el of document.querySelectorAll('option')) el.toggleAttribute('selected', el.selected);
  fixStyles(document);
  adopt(document, document.head || document.documentElement);
  const roots = [];
  const walk = (root) => {
    for (const el of root.querySelectorAll('*')) {
      const shadow = el.shadowRoot;
      if (shadow === null) continue;
      roots.push(shadow);
      fixStyles(shadow);
      adopt(shadow, shadow);
      walk(shadow);
    }
  };
  walk(document);
  const root = document.documentElement;
  const esc = (v) => v.replace(/&/g, '&amp;').replace(/"/g, '&quot;');
  const attrs = Array.from(root.attributes, (a) => ' ' + a.name + '="' + esc(a.value) + '"').join('');
  const doctype = document.doctype ? '<!DOCTYPE ' + document.doctype.name + '>' : '';
  const inner = typeof root.getHTML === 'function'
    ? root.getHTML({ serializableShadowRoots: true, shadowRoots: roots })
    : root.innerHTML;
  return { html: doctype + '<html' + attrs + '>' + inner + '</html>', baseUrl: document.baseURI, title: document.title };
})()`;
