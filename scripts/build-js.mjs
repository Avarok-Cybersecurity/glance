// Bundles the API with esbuild: dist/glance.js and dist/glance.min.js (one script each, the wasm
// embedded as base64, defining window.axe) and dist/index.cjs (the npm main export).
// Run scripts/build-wasm.sh first.
import { build } from 'esbuild';
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';

const ROOT = resolve(import.meta.dirname, '..');
const pkg = JSON.parse(readFileSync(resolve(ROOT, 'package.json'), 'utf8'));
const wasm = readFileSync(resolve(ROOT, 'js/wasm-pkg/glance_wasm_bg.wasm'));

const wasmPlugin = {
  name: 'glance-wasm',
  setup(b) {
    b.onResolve({ filter: /^glance:wasm-base64$/ }, () => ({ path: 'wasm', namespace: 'glance-wasm' }));
    b.onLoad({ filter: /.*/, namespace: 'glance-wasm' }, () => ({
      contents: `export default ${JSON.stringify(wasm.toString('base64'))};`,
      loader: 'js',
    }));
  },
};

const common = {
  bundle: true,
  target: 'es2022',
  define: { __GLANCE_VERSION__: JSON.stringify(pkg.version), 'import.meta.url': '""' },
  logLevel: 'warning',
  legalComments: 'none',
};

for (const minify of [false, true]) {
  await build({
    ...common,
    entryPoints: [resolve(ROOT, 'js/src/browser.ts')],
    outfile: resolve(ROOT, `dist/glance${minify ? '.min' : ''}.js`),
    format: 'iife',
    platform: 'browser',
    minify,
    plugins: [wasmPlugin],
  });
}

await build({
  ...common,
  entryPoints: [resolve(ROOT, 'js/src/node.ts')],
  outfile: resolve(ROOT, 'dist/index.cjs'),
  format: 'cjs',
  platform: 'node',
  footer: { js: 'module.exports = module.exports.default;' },
});
writeFileSync(resolve(ROOT, 'dist/index.d.ts'), [
  '// glance: the axe-core 4.14.1 interface. Typed loosely until the full .d.ts lands.',
  'declare const glance: { readonly source: string; readonly version: string; [member: string]: unknown };',
  'export = glance;',
  '',
].join('\n'));
const size = (f) => readFileSync(resolve(ROOT, 'dist', f)).length;
console.log(`build-js: glance.js ${size('glance.js')} B, glance.min.js ${size('glance.min.js')} B`);
