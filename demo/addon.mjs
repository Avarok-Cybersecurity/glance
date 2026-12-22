// The site add-on (refresh.toml `addon`, site/README.md "Add-ons"): the live, click-to-load
// comparison of axe-core and glance (docs/design/09-live-demo.md). This module does the I/O:
// it fetches axe-core's published tarball, checks it against the pinned integrity, takes
// axe.min.js out of it unread and unmodified, renders the sample pages and returns what the
// site template injects. Run by `node site/build.mjs` after `npm run build` (dist/glance.min.js).
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { gunzipSync } from 'node:zlib';
import { renderMarkdown } from '../site/lib/markdown.mjs';
import { CSS, SCRIPT, homeMarkup } from './lib/markup.mjs';
import { largePage, smallPage } from './lib/pages.mjs';
import { extractFile } from './lib/tar.mjs';

// npm's dist.integrity for each axe-core version this demo may serve (`npm view axe-core@<v> dist.integrity`).
export const AXE_INTEGRITY = Object.freeze({
  '4.14.1': 'sha512-FHfa+lmNjQZfJz1q8wKqIDwC6DExcHt/pkjNQb09a3NPjCKg2rhu5qb2S4r76ASyFNNtuFooJpZe37OgudVGtQ==',
});
const BUILD = 'demo/.build';
// The large page is glance's own documentation, every markdown file of these directories in order.
const LARGE_DIRS = ['docs', 'docs/design', 'docs/spec'];
const markdownIn = (root, dir) => readdirSync(join(root, dir)).filter((f) => f.endsWith('.md')).sort().map((f) => `${dir}/${f}`);

export const sri = (algorithm, bytes) => `${algorithm}-${createHash(algorithm).update(bytes).digest('base64')}`;

/** axe-core's tarball for `version`, from the cache or the registry, verified before any use. */
async function axeTarball(root, version) {
  const want = AXE_INTEGRITY[version];
  if (want === undefined) throw new Error(`demo/addon.mjs: no pinned integrity for axe-core ${version} (refresh.toml replaces.version)`);
  const cached = join(root, BUILD, `axe-core-${version}.tgz`);
  let bytes = existsSync(cached) ? readFileSync(cached) : undefined;
  if (bytes === undefined) {
    const url = `https://registry.npmjs.org/axe-core/-/axe-core-${version}.tgz`;
    const res = await fetch(url);
    if (!res.ok) throw new Error(`demo/addon.mjs: ${url}: HTTP ${res.status}`);
    bytes = Buffer.from(await res.arrayBuffer());
  }
  const got = sri('sha512', bytes);
  if (got !== want) throw new Error(`demo/addon.mjs: axe-core ${version} tarball integrity ${got} is not the pinned ${want}`);
  writeFileSync(cached, bytes);
  return bytes;
}

/** Rule ids glance implements (rules.json, the SSOT): both engines run exactly these. */
function implementedRules(root) {
  const rules = JSON.parse(readFileSync(join(root, 'rules.json'), 'utf8')).rules.filter((r) => r.implemented).map((r) => r.id);
  if (rules.length === 0) throw new Error('demo/addon.mjs: rules.json marks no rule implemented');
  return rules;
}

function render(root, file) {
  return renderMarkdown(readFileSync(join(root, file), 'utf8'), { from: file, resolve: (href) => href, imageSize: () => undefined }).html;
}

export default async function addon({ root, refresh, pkg }) {
  const glanceFile = 'dist/glance.min.js';
  if (!existsSync(join(root, glanceFile))) throw new Error(`demo/addon.mjs: ${glanceFile} is missing; run npm run build first`);
  mkdirSync(join(root, BUILD), { recursive: true });
  const version = refresh.replaces.version;
  const axe = extractFile(gunzipSync(await axeTarball(root, version)), 'package/axe.min.js');
  writeFileSync(join(root, BUILD, 'axe.min.js'), axe);
  const glance = readFileSync(join(root, glanceFile));
  const rules = implementedRules(root);
  const pages = { small: smallPage(), large: largePage(LARGE_DIRS.flatMap((d) => markdownIn(root, d)).map((f) => render(root, f))) };
  const config = `${JSON.stringify({ rules, pages })}\n`;
  writeFileSync(join(root, BUILD, 'config.json'), config);
  const served = { axe: 'demo/axe.min.js', glance: 'demo/glance.min.js', config: 'demo/config.json' };
  const home = homeMarkup({
    versions: { axe: version, glance: pkg.version },
    sizes: { axe: axe.length, glance: glance.length, config: Buffer.byteLength(config) },
    ruleCount: rules.length,
    files: served,
    integrity: { axe: sri('sha384', axe), glance: sri('sha384', glance) },
    axeSource: `https://github.com/dequelabs/axe-core/tree/v${version}`,
  });
  return {
    css: CSS,
    home,
    script: SCRIPT,
    files: {
      'demo/boot.mjs': 'demo/boot.mjs',
      'demo/harness.mjs': 'demo/harness.mjs',
      'demo/remote/host.mjs': 'demo/remote/host.mjs',
      [served.axe]: `${BUILD}/axe.min.js`,
      [served.glance]: glanceFile,
      [served.config]: `${BUILD}/config.json`,
    },
    csp: { selfScripts: true, wasm: true, workers: false, frames: false },
  };
}
