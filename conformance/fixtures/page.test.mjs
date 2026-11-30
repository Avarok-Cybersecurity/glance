import { describe, expect, it } from 'vitest';
import { RUN_CONTEXT, wrapperHtml } from './page.mjs';

describe('wrapperHtml', () => {
  it('puts the fragment inside the #fixture container of a complete top-level document', () => {
    const html = wrapperHtml('<b id="a">x</b>');
    expect(html.startsWith('<!doctype html>')).toBe(true);
    expect(html).toContain('<div id="fixture"><b id="a">x</b></div>');
  });
  it('runs on the container, not the document', () => {
    expect(RUN_CONTEXT).toBe('#fixture');
  });
  it('loads the engine in the head, before the fragment parses', () => {
    const html = wrapperHtml('<b id="a">x</b>');
    const script = html.indexOf('<script src="/axe.js"></script>');
    expect(script).toBeGreaterThan(-1);
    expect(script).toBeLessThan(html.indexOf('</head>'));
    expect(script).toBeLessThan(html.indexOf('<b id="a">'));
  });
});
