// Prints, for one case and mode, each result group's rules with their node targets and
// impacts, under both engines: a summary of the results objects only (never of internals).
//   node conformance/differential/peek.mjs <dir>/<name> [rule|default|partial]
import { createRequire } from 'node:module';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { chromium } from 'playwright';
import { loadCases } from './cases.mjs';
import { load, runMessaging, runPartials } from './drivers.mjs';

const ROOT = resolve(import.meta.dirname, '..', '..');
const require = createRequire(resolve(ROOT, 'package.json'));
const ENGINES = { reference: require('axe-core').source, glance: readFileSync(resolve(ROOT, 'dist/glance.min.js'), 'utf8') };
const [which, mode = 'rule'] = process.argv.slice(2);
const [dir, name] = which.split('/');
const c = loadCases(resolve(ROOT, 'conformance/cases'), [dir]).find((x) => x.name === name);
const spec = mode === 'default' ? { options: {} }
  : { configure: c.configure, ctx: c.context, options: c.options ?? { runOnly: { type: 'rule', values: c.rules ?? [c.rule] } } };
const browser = await chromium.launch();
const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
await context.route('**/*', (route) => route.abort());
for (const [label, source] of Object.entries(ENGINES)) {
  const page = await context.newPage();
  await load(page, c);
  const r = mode === 'partial' ? await runPartials(context, page, source, spec) : await runMessaging(page, source, c, spec);
  await page.close();
  console.log(`== ${label}`);
  if (r.error !== undefined) { console.log(`  error ${r.error}`); continue; }
  for (const g of ['violations', 'incomplete', 'passes', 'inapplicable']) {
    for (const rule of r.ok[g]) {
      console.log(`  ${g} ${rule.id} impact=${rule.impact}`);
      for (const n of rule.nodes) console.log(`    ${JSON.stringify(n.target)} impact=${n.impact} any=${n.any.map((x) => x.id)} all=${n.all.map((x) => x.id)} none=${n.none.map((x) => x.id)}`);
    }
  }
}
await browser.close();
