// How each resource the cloud browser loaded reaches the snapshot. Images are served by this
// Worker under the scan's token (snapshot.ts). Fonts become data: URLs inside the CSS, because a
// font is a CORS load and the opaque-origin frame would need Access-Control-Allow-Origin, which
// this Worker never sends. A stylesheet's @import becomes a data: URL of the imported sheet,
// itself rewritten. Anything not captured becomes an empty data: URL, so the frame loads nothing
// from elsewhere.
import { rewriteCssUrls } from '../core/css.js';
import type { Captured } from './intercept.js';

export interface AssetMap {
  /** Path of a captured image, or undefined when the browser did not load it. */
  image(absolute: string): string | undefined;
  /** What a url() in CSS becomes. */
  inCss(absolute: string): string;
  /** A captured stylesheet's text and URL (its url()s resolve against it). */
  stylesheet(absolute: string): { url: URL; text: string } | undefined;
  /** The images to store, by index. */
  readonly images: ReadonlyArray<{ contentType: string; body: Uint8Array }>;
  readonly missing: string;
}

const MISSING = 'data:,';
const IMPORT_DEPTH = 3;
const decoder = new TextDecoder();

export function base64(bytes: Uint8Array): string {
  let s = '';
  const step = 0x8000;
  for (let i = 0; i < bytes.length; i += step) s += String.fromCharCode(...bytes.subarray(i, i + step));
  return btoa(s);
}

export function assetMap(captured: ReadonlyMap<string, Captured>, imagePath: (index: number) => string): AssetMap {
  const images: Array<{ contentType: string; body: Uint8Array }> = [];
  const imageIndex = new Map<string, number>();
  for (const [url, c] of captured) {
    if (c.kind !== 'image') continue;
    imageIndex.set(url, images.length);
    images.push({ contentType: c.contentType, body: c.body });
  }
  const sheet = (absolute: string): { url: URL; text: string } | undefined => {
    const c = captured.get(absolute);
    return c?.kind === 'stylesheet' ? { url: new URL(absolute), text: decoder.decode(c.body) } : undefined;
  };
  const inCss = (absolute: string, depth: number): string => {
    const i = imageIndex.get(absolute);
    if (i !== undefined) return imagePath(i);
    const c = captured.get(absolute);
    if (c?.kind === 'font') return `data:${c.contentType};base64,${base64(c.body)}`;
    const imported = sheet(absolute);
    if (imported !== undefined && depth < IMPORT_DEPTH) {
      const text = rewriteCssUrls(imported.text, imported.url, (abs) => inCss(abs, depth + 1));
      return `data:text/css;base64,${base64(new TextEncoder().encode(text))}`;
    }
    return MISSING;
  };
  return {
    image: (absolute) => {
      const i = imageIndex.get(absolute);
      return i === undefined ? undefined : imagePath(i);
    },
    inCss: (absolute) => inCss(absolute, 0),
    stylesheet: sheet,
    images,
    missing: MISSING,
  };
}
