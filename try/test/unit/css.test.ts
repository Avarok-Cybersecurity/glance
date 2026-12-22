import { describe, expect, it } from 'vitest';
import { rewriteCssUrls } from '../../src/core/css.js';

const BASE = new URL('https://cdn.test/assets/css/site.css');
const tag = (abs: string): string => `/try/asset/${abs}`;
const rw = (css: string): string => rewriteCssUrls(css, BASE, tag);

describe('rewriteCssUrls', () => {
  it('rewrites every url() form, resolved against the sheet', () => {
    expect(rw('a{background:url(img/a.png)}')).toBe('a{background:url("/try/asset/https://cdn.test/assets/css/img/a.png")}');
    expect(rw("a{b:url('../b.png')}")).toBe('a{b:url("/try/asset/https://cdn.test/assets/b.png")}');
    expect(rw('a{b:url("/c.png")}')).toBe('a{b:url("/try/asset/https://cdn.test/c.png")}');
    expect(rw('a{b:URL(  d.png  )}')).toBe('a{b:url("/try/asset/https://cdn.test/assets/css/d.png")}');
    expect(rw('a{b:url( "e.png" )}')).toBe('a{b:url("/try/asset/https://cdn.test/assets/css/e.png")}');
    expect(rw('@font-face{src:url(f.woff2) format("woff2"),url(//other.test/g.woff)}')).toBe('@font-face{src:url("/try/asset/https://cdn.test/assets/css/f.woff2") format("woff2"),url("/try/asset/https://other.test/g.woff")}');
  });

  it('decodes CSS escapes in the address', () => {
    expect(rw('a{b:url(a\\ b\\).png)}')).toBe('a{b:url("/try/asset/https://cdn.test/assets/css/a%20b).png")}');
    expect(rw('a{b:url("\\66 .png")}')).toBe('a{b:url("/try/asset/https://cdn.test/assets/css/f.png")}');
  });

  it('rewrites @import forms', () => {
    expect(rw('@import "base.css";')).toBe('@import url("/try/asset/https://cdn.test/assets/css/base.css");');
    expect(rw("@import 'x.css' screen;")).toBe('@import url("/try/asset/https://cdn.test/assets/css/x.css") screen;');
    expect(rw('@import url(y.css);')).toBe('@import url("/try/asset/https://cdn.test/assets/css/y.css");');
    expect(rw('@IMPORT /* c */ "z.css";')).toBe('@IMPORT /* c */ url("/try/asset/https://cdn.test/assets/css/z.css");');
  });

  it('keeps data: URLs, fragment references and empty url() as written', () => {
    const css = 'a{b:url(data:image/png;base64,AAA=)}c{d:url("#grad")}e{f:url()}g{mask:url(DATA:x)}';
    expect(rw(css)).toBe(css);
  });

  it('leaves comments and unrelated strings alone', () => {
    const css = '/* url(x.png) @import "y.css"; */a::before{content:"url(x)"}b{content:\'@import "q"\'}';
    expect(rw(css)).toBe(css);
    expect(rw('a{background-image:myurl(x)}')).toBe('a{background-image:myurl(x)}');
  });

  it('escapes the replacement', () => {
    const out = rewriteCssUrls('a{b:url(x.png)}', BASE, () => 'q"\\\nz');
    expect(out).toBe('a{b:url("q\\"\\\\\\a z")}');
  });

  it('propagates an error from map', () => {
    expect(() => rewriteCssUrls('a{b:url(x.png)}', BASE, () => { throw new Error('over budget'); })).toThrow('over budget');
  });

  it('copies an unterminated url( unchanged', () => {
    expect(rw('a{b:url(x.png')).toBe('a{b:url(x.png');
  });
});
