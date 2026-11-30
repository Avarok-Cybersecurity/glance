// Bundles the API with esbuild: dist/glance.js and dist/glance.min.js (one script each, the wasm
// embedded as base64, defining window.axe) and dist/index.cjs (the npm main export).
// Run scripts/build-wasm.sh first.
//   node scripts/build-js.mjs                          the shipped build
//   node scripts/build-js.mjs --profile <wasm-dir>     only glance.js, unminified, with the wasm
//                                                      from <wasm-dir> (build-wasm.sh --names),
//                                                      written to <wasm-dir>/glance.js
import { build } from 'esbuild';
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';

const ROOT = resolve(import.meta.dirname, '..');
const pkg = JSON.parse(readFileSync(resolve(ROOT, 'package.json'), 'utf8'));
const args = process.argv.slice(2);
if (args.length !== 0 && (args.length !== 2 || args[0] !== '--profile')) throw new Error('usage: build-js.mjs [--profile <wasm-dir>]');
const profileDir = args.length === 2 ? resolve(args[1]) : undefined;
const wasm = readFileSync(resolve(profileDir ?? resolve(ROOT, 'js/wasm-pkg'), 'glance_wasm_bg.wasm'));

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

for (const minify of profileDir === undefined ? [false, true] : [false]) {
  await build({
    ...common,
    entryPoints: [resolve(ROOT, 'js/src/browser.ts')],
    outfile: profileDir === undefined ? resolve(ROOT, `dist/glance${minify ? '.min' : ''}.js`) : resolve(profileDir, 'glance.js'),
    format: 'iife',
    platform: 'browser',
    minify,
    plugins: [wasmPlugin],
  });
}
if (profileDir !== undefined) {
  console.log(`build-js: profile build ${resolve(profileDir, 'glance.js')}`);
  process.exit(0);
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
