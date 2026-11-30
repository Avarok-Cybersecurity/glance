// Serves one ACT case to a Playwright page: the case document at CASE_URL and the ACT test
// assets under /test-assets/ (also when a case names act-rules.github.io absolutely); every
// other request is aborted, and a page that navigates itself is held to the case document
// (hold-navigation.mjs), as in the differential harness.
import { extname } from 'node:path';
import { HELD, navigatesAway, watchFailedFrames } from '../hold-navigation.mjs';
import { testAsset } from './fetch.mjs';

const ORIGIN = 'http://act.test';
// The case code and the ACT test assets are UTF-8; without a charset the browser decodes text
// as windows-1252 (HTML, CSS, plain text), so every textual type names it.
const UTF8 = '; charset=utf-8';
const DOC_TYPES = { html: `text/html${UTF8}`, svg: `image/svg+xml${UTF8}`, xml: `application/xml${UTF8}`, xhtml: `application/xhtml+xml${UTF8}` };
const ASSET_TYPES = {
  '.html': `text/html${UTF8}`, '.htm': `text/html${UTF8}`, '.css': `text/css${UTF8}`, '.js': `text/javascript${UTF8}`,
  '.json': `application/json${UTF8}`, '.svg': `image/svg+xml${UTF8}`, '.png': 'image/png', '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg', '.gif': 'image/gif', '.webp': 'image/webp', '.ico': 'image/x-icon', '.mp4': 'video/mp4',
  '.webm': 'video/webm', '.mp3': 'audio/mpeg', '.ogg': 'audio/ogg', '.wav': 'audio/wav', '.vtt': `text/vtt${UTF8}`,
  '.txt': `text/plain${UTF8}`, '.xml': `application/xml${UTF8}`, '.pdf': 'application/pdf', '.woff': 'font/woff',
  '.woff2': 'font/woff2', '.ttf': 'font/ttf',
};
const ASSET_HOSTS = new Set(['act.test', 'act-rules.github.io', 'www.w3.org']);

/** Whether a case's code block language is a document the runner can load. */
export const loadable = (lang) => lang in DOC_TYPES;

export function caseUrl(c) {
  return `${ORIGIN}/testcases/${c.actId}/${c.expected}-${c.n}.${c.lang}`;
}

/** Installs the routes on `page` and navigates it to the case. */
export async function load(page, repoRoot, c) {
  await page.route('**/*', (route) => {
    if (navigatesAway(route.request())) return route.fulfill(HELD);
    const url = new URL(route.request().url());
    if (url.href === caseUrl(c)) return route.fulfill({ status: 200, contentType: DOC_TYPES[c.lang], body: c.code });
    const path = url.pathname.replace(/^\/WAI\/content-assets\/wcag-act-rules/, '');
    if (ASSET_HOSTS.has(url.hostname) && path.startsWith('/test-assets/')) {
      const body = testAsset(repoRoot, path);
      const type = ASSET_TYPES[extname(path).toLowerCase()];
      if (body !== null && type !== undefined) return route.fulfill({ status: 200, contentType: type, body });
    }
    return route.abort();
  });
  const frames = watchFailedFrames(page);
  await page.goto(caseUrl(c), { waitUntil: 'load', timeout: 15000 });
  await frames.settled();
}
