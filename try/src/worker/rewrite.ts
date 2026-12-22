// Turns the cloud browser's serialized DOM into the inert snapshot the scan frame loads. Removed:
// every <script> and <noscript>, inline event handlers, javascript: URLs, <base>, http-equiv
// metas, form actions, frame and plugin sources, media sources. Stylesheets the page linked are
// inlined as <style> (the frame is an opaque origin, so a linked sheet's rules would be
// unreadable to the engine); their url()s and those of <style> and style="" point at the
// captured copies (assets.ts). Images point at the snapshot's own asset URLs. Links become
// absolute and are collected as crawl candidates.
import { rewriteCssUrls } from '../core/css.js';
import type { AssetMap } from './assets.js';

const ESCAPE_ATTR: Record<string, string> = { '&': '&amp;', '"': '&quot;', '<': '&lt;' };
const attr = (v: string): string => v.replace(/[&"<]/g, (c) => ESCAPE_ATTR[c] ?? c);
/** CSS placed inside <style>: only the end tag could break out of it; `\/` is the same slash to CSS. */
const rawCss = (css: string): string => css.replace(/<\/(style)/gi, '<\\/$1');

const DROP = ['script', 'noscript', 'base', 'meta[http-equiv]', 'track'];
const URL_ATTRS = ['href', 'src', 'action', 'formaction', 'xlink:href', 'data', 'poster', 'background'];

function isJavascriptUrl(v: string): boolean {
  // Browsers ignore ASCII whitespace and control characters inside the scheme.
  return /^javascript:/i.test(v.replace(/[\u0000- ]/g, ''));
}

function rewriteSrcset(value: string, base: URL, assets: AssetMap): string | null {
  const kept: string[] = [];
  for (const candidate of value.split(/,\s+/)) {
    const [href, ...descriptor] = candidate.trim().split(/\s+/);
    if (href === undefined || href === '') continue;
    const mapped = assets.image(new URL(href, base).href);
    if (mapped !== undefined) kept.push([mapped, ...descriptor].join(' '));
  }
  return kept.length === 0 ? null : kept.join(', ');
}

export interface RewriteResult {
  html: string;
  links: string[];
}

export async function rewriteSnapshot(html: string, baseUrl: string, assets: AssetMap, maxLinks: number): Promise<RewriteResult> {
  const base = new URL(baseUrl);
  const links: string[] = [];
  const css = (text: string, sheetBase: URL): string => rewriteCssUrls(text, sheetBase, (abs) => assets.inCss(abs));
  const image = (el: Element, name: string): void => {
    const v = el.getAttribute(name);
    if (v === null) return;
    el.setAttribute(name, assets.image(new URL(v, base).href) ?? assets.missing);
  };
  let styleText = '';
  const rewriter = new HTMLRewriter()
    .on(DROP.join(', '), { element: (el) => void el.remove() })
    .on('*', {
      element(el) {
        for (const [name, value] of [...el.attributes] as Array<[string, string]>) {
          if (/^on/i.test(name)) el.removeAttribute(name);
          else if (URL_ATTRS.includes(name.toLowerCase()) && isJavascriptUrl(value)) {
            if (name.toLowerCase() === 'href') el.setAttribute(name, '#');
            else el.removeAttribute(name);
          }
        }
        const style = el.getAttribute('style');
        if (style !== null && /url\(|@import/i.test(style)) el.setAttribute('style', css(style, base));
      },
    })
    .on('link', {
      element(el) {
        const rel = (el.getAttribute('rel') ?? '').toLowerCase().split(/\s+/);
        const href = el.getAttribute('href');
        const sheet = href === null || !rel.includes('stylesheet') || rel.includes('alternate') || el.hasAttribute('disabled')
          ? undefined : assets.stylesheet(new URL(href, base).href);
        if (sheet === undefined) return void el.remove();
        const media = el.getAttribute('media');
        el.replace(`<style${media === null ? '' : ` media="${attr(media)}"`}>${rawCss(css(sheet.text, sheet.url))}</style>`, { html: true });
      },
    })
    .on('style', {
      text(chunk) {
        styleText += chunk.text;
        if (!chunk.lastInTextNode) return void chunk.remove();
        chunk.replace(rawCss(css(styleText, base)), { html: true });
        styleText = '';
      },
    })
    .on('img, input[type="image" i], video', { element: (el) => image(el, el.tagName === 'video' ? 'poster' : 'src') })
    .on('img[srcset], source[srcset]', {
      element(el) {
        const next = rewriteSrcset(el.getAttribute('srcset') ?? '', base, assets);
        if (next === null) el.removeAttribute('srcset');
        else el.setAttribute('srcset', next);
      },
    })
    .on('image, feImage', { element: (el) => { image(el, 'href'); image(el, 'xlink:href'); } })
    .on('iframe, frame', { element: (el) => { el.removeAttribute('src'); el.removeAttribute('srcdoc'); } })
    .on('object', { element: (el) => void el.removeAttribute('data') })
    .on('embed, audio, video, source:not([srcset])', { element: (el) => void el.removeAttribute('src') })
    .on('form', { element: (el) => void el.removeAttribute('action') })
    .on('[background]', { element: (el) => image(el, 'background') })
    .on('a[href], area[href]', {
      element(el) {
        const href = el.getAttribute('href') ?? '';
        if (href === '#' || href.startsWith('#')) return;
        let abs: URL;
        try {
          abs = new URL(href, base);
        } catch {
          return; // an unparsable href stays as written: the browser treats it as a link to nowhere
        }
        el.setAttribute('href', abs.href);
        if (links.length < maxLinks && /^https?:$/.test(abs.protocol)) links.push(abs.href);
      },
    });
  const out = await rewriter.transform(new Response(html, { headers: { 'Content-Type': 'text/html; charset=utf-8' } })).text();
  return { html: out, links };
}
