// A rendered page kept for TRY.snapshot.ttlSeconds in the Cache API of the data centre that
// rendered it: the inert HTML, its images and the thumbnail. Every path handed to the page carries
// the scan's token (token.ts). Nothing else is stored, and nothing outlives the TTL.
import { TRY } from '../core/config.js';
import { assetMap } from './assets.js';
import type { Rendered } from './browser.js';
import { rewriteSnapshot } from './rewrite.js';

/** Where snapshots live (SBIO): the Cache API in the Worker. */
export interface Store {
  put(key: string, res: Response): Promise<void>;
  match(key: string): Promise<Response | undefined>;
}

/** Keys are URLs on this site's own origin under a path no route answers, so a key can never be requested. */
export function cacheStore(cache: Cache, origin: string): Store {
  const url = (key: string): string => `${origin}/try/api/_snapshot/${key}`;
  return {
    put: (key, res) => cache.put(url(key), res),
    match: (key) => cache.match(url(key)),
  };
}

export const paths = Object.freeze({
  frame: (id: string, token: string) => `/try/api/frame/${id}?t=${encodeURIComponent(token)}&mode=scan`,
  image: (id: string, n: number, token: string) => `/try/api/asset/${id}/${n}?t=${encodeURIComponent(token)}`,
  thumbnail: (id: string, token: string) => `/try/api/thumb/${id}?t=${encodeURIComponent(token)}`,
});

export const keys = Object.freeze({
  document: (id: string) => `${id}/document`,
  image: (id: string, n: number) => `${id}/image/${n}`,
  thumbnail: (id: string) => `${id}/thumbnail`,
});

/** Content types an image key may be stored and served with (the frame never receives anything else). */
const IMAGE_TYPE = /^image\/[a-z0-9.+-]+$/;
const MAX_LINKS = 2000;

function stored(body: BodyInit, contentType: string): Response {
  return new Response(body, { headers: { 'Content-Type': contentType, 'Cache-Control': `max-age=${TRY.snapshot.ttlSeconds}` } });
}

/** Rewrites and stores one rendered page; returns the absolute links found in it. */
export async function storeSnapshot(store: Store, id: string, token: string, rendered: Rendered): Promise<string[]> {
  const assets = assetMap(rendered.captured, (n) => paths.image(id, n, token));
  const { html, links } = await rewriteSnapshot(rendered.html, rendered.baseUrl, assets, MAX_LINKS);
  const writes: Promise<void>[] = [
    store.put(keys.document(id), stored(html, 'text/html; charset=utf-8')),
    store.put(keys.thumbnail(id), stored(rendered.screenshot, 'image/webp')),
  ];
  assets.images.forEach((img, n) => {
    if (IMAGE_TYPE.test(img.contentType)) writes.push(store.put(keys.image(id, n), stored(img.body, img.contentType)));
  });
  await Promise.all(writes);
  return links;
}
