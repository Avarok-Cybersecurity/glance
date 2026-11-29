// Entry of dist/index.cjs, the npm main export: the API plus `source`, the injectable script.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { createAxe } from './api/index.js';

const api = createAxe({
  win: null,
  loadEngine: () => Promise.reject(new Error('glance: the engine runs in a page; inject `source`')),
  log: (line) => console.log(line),
});

let cached: string | null = null;
const glance = Object.defineProperty(api, 'source', {
  enumerable: true,
  get(): string {
    cached ??= readFileSync(join(__dirname, 'glance.min.js'), 'utf8');
    return cached;
  },
}) as typeof api & { readonly source: string };

export default glance;
