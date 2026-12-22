// The Try now section of the home page (site/README.md "Add-ons"; docs/design/11-try-now.md).
// Bundles the page's client (src/web/app.ts) and the scan frame's runner (src/web/runner.ts) with
// esbuild, with each implemented rule's impact from rules.json (the score weighs passing elements
// by it), and returns the section. The engine the frame loads is the live comparison's
// /demo/glance.min.js (TRY.frameScripts.engine): one copy of glance is served.
import { build } from 'esbuild';
import { mkdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { TRY } from './src/core/config.ts';
import { TRY_CSS, TRY_SCRIPT, tryMarkup } from './markup.mjs';

const OUT = 'try/.build';

/** rule id → impact, for every rule glance implements (rules.json is the single source). */
export function ruleImpacts(rulesJson) {
  const impacts = {};
  for (const r of rulesJson.rules) if (r.implemented) impacts[r.id] = r.impact;
  if (Object.keys(impacts).length === 0) throw new Error('try/addon.mjs: rules.json marks no rule implemented');
  return impacts;
}

export default async function tryAddon({ root }) {
  const impacts = ruleImpacts(JSON.parse(readFileSync(join(root, 'rules.json'), 'utf8')));
  mkdirSync(join(root, OUT), { recursive: true });
  const common = { bundle: true, minify: true, target: 'es2022', platform: 'browser', legalComments: 'none', logLevel: 'warning' };
  await build({ ...common, entryPoints: [join(root, 'try/src/web/app.ts')], outfile: join(root, OUT, 'app.js'), format: 'esm', define: { __TRY_IMPACTS__: JSON.stringify(impacts) } });
  await build({ ...common, entryPoints: [join(root, 'try/src/web/runner.ts')], outfile: join(root, OUT, 'runner.js'), format: 'iife' });
  return {
    css: TRY_CSS,
    home: { afterStats: tryMarkup(), endOfMain: '' },
    script: TRY_SCRIPT,
    files: { 'try/app.js': `${OUT}/app.js`, [TRY.frameScripts.runner.slice(1)]: `${OUT}/runner.js` },
    csp: { selfScripts: true, wasm: false, workers: false, frames: true },
  };
}
