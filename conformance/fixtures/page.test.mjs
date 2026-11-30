import { describe, expect, it } from 'vitest';
import { wrapperHtml } from './page.mjs';

describe('wrapperHtml', () => {
  it('puts the fragment inside a container of a complete top-level document', () => {
    const html = wrapperHtml('<b id="a">x</b>');
    expect(html.startsWith('<!doctype html>')).toBe(true);
    expect(html).toContain('<div id="glance-fixture"><b id="a">x</b></div>');
  });
});
