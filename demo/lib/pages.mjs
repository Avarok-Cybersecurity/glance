// The two sample pages both engines audit in the live comparison. Pure: the add-on passes in the
// rendered markdown. Each page is { title, html, css }: `html` becomes an iframe's srcdoc and `css`
// a constructed stylesheet, because the site's CSP (inherited by the srcdoc frame) admits no
// inline <style> or style attribute.

const doc = (title, body) => `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>${title}</title></head><body>${body}</body></html>`;

/**
 * The small page: the ~300-element chat app page of the phase 0 profile (bench/phase0/small.mjs),
 * with its inline colour moved into a class. It keeps that page's grey notes, which fail contrast.
 */
export function smallPage() {
  const item = (i) => `<li><a href="#r${i}">Room ${i}</a> <button aria-label="Mute ${i}">x</button><span class="note">note ${i}</span></li>`;
  const rooms = Array.from({ length: 40 }, (_, i) => item(i)).join('');
  const messages = Array.from({ length: 40 }, (_, i) => `<p>Message <strong>${i}</strong> <a href="#">link</a></p>`).join('');
  return {
    title: 'Chat (sample app page)',
    html: doc('Chat', `<header><nav><ul>${rooms}</ul></nav></header><main><h1>Chat</h1><form><label for="m">Message</label><input id="m"><button>Send</button></form>${messages}</main>`),
    css: '.note { color: #777; }',
  };
}

const LARGE_CSS = [
  'body { font: 16px/1.5 system-ui, sans-serif; color: #1c1917; background: #fff; margin: 0; padding: 0 24px; }',
  'main { max-width: 900px; margin: 0 auto; }',
  'table { border-collapse: collapse; } th, td { border: 1px solid #d6d3d1; padding: 4px 8px; text-align: left; vertical-align: top; }',
  'code { font-family: ui-monospace, monospace; background: #f4f2ef; }',
  'a { color: #5b21b6; }',
].join('\n');

/**
 * The large page: glance's own documentation (rendered markdown sections, in order) as one long
 * page, so its content is ours to serve. `sections` is an array of HTML strings.
 */
export function largePage(sections) {
  if (!Array.isArray(sections) || sections.length === 0) throw new Error('largePage: needs at least one rendered section');
  const body = sections.map((html) => `<article>${html}</article>`).join('\n');
  return { title: 'glance documentation (sample docs page)', html: doc('glance documentation', `<main>${body}</main>`), css: LARGE_CSS };
}
