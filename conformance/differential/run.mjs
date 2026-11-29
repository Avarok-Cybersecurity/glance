// Differential suite: every case runs in a fresh page under the reference (axe-core 4.14.1,
// black box: only its `source` is injected) and under glance, with the same options; the
// results objects are compared field by field (compare.mjs). Exit 1 on any difference.
//
//   node conformance/differential/run.mjs [--rule <id>]... [--mode rule|default|all] [--only <text>]
//
// Modes: `rule` runs each case with runOnly its directory's rule (plus the case's sidecar
// options); `default` runs each case with no options at all, then keeps only the rules glance
// implements (getRules()) in both results, since glance runs fewer rules than the reference.
import { createRequire } from 'node:module';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { chromium } from 'playwright';
import { diff, restrictToRules } from './compare.mjs';
import { loadCases } from './cases.mjs';

const ROOT = resolve(import.meta.dirname, '..', '..');
const require = createRequire(resolve(ROOT, 'package.json'));
const REFERENCE = require('axe-core').source;
const GLANCE = readFileSync(resolve(ROOT, 'dist/glance.min.js'), 'utf8');
const glanceRules = new Set(require(resolve(ROOT, 'dist/index.cjs')).getRules().map((r) => r.ruleId));

const args = process.argv.slice(2);
const rules = args.flatMap((a, i) => (args[i - 1] === '--rule' ? [a] : []));
const modeArg = args.flatMap((a, i) => (args[i - 1] === '--mode' ? [a] : []))[0] ?? 'all';
const modes = modeArg === 'all' ? ['rule', 'default'] : [modeArg];
// --only keeps the cases whose name contains the text (for iterating on a few cases).
const only = args.flatMap((a, i) => (args[i - 1] === '--only' ? [a] : []))[0];

async function runIn(context, source, html, spec) {
  const page = await context.newPage();
  try {
    await page.setContent(html);
    await page.evaluate(source);
    return await page.evaluate(async ({ configure, ctx, options }) => {
      if (configure !== undefined) window.axe.configure(configure);
      try {
        return { ok: await window.axe.run(ctx ?? document, options) };
      } catch (e) {
        return { error: `${e.name}: ${e.message}` }; // the message only, never the stack
      }
    }, spec);
  } finally {
    await page.close();
  }
}

const browser = await chromium.launch();
const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
await context.route('**/*', (route) => route.abort());
let failures = 0;
let total = 0;
for (const c of loadCases(resolve(ROOT, 'conformance/cases'), rules)) {
  if (only !== undefined && !c.name.includes(only)) continue;
  for (const mode of modes) {
    const spec = mode === 'rule'
      ? { configure: c.configure, ctx: c.context, options: c.options ?? { runOnly: { type: 'rule', values: [c.rule] } } }
      : { options: {} };
    total++;
    const ref = await runIn(context, REFERENCE, c.html, spec);
    const ours = await runIn(context, GLANCE, c.html, spec);
    const scope = mode === 'default' ? (r) => restrictToRules(r, glanceRules) : (r) => r;
    const lines = ref.error !== undefined || ours.error !== undefined
      ? (ref.error === ours.error ? [] : [`error: reference ${ref.error}, glance ${ours.error}`])
      : diff(scope(ref.ok), scope(ours.ok));
    if (lines.length === 0) continue;
    failures++;
    console.log(`DIFF ${c.rule}/${c.name} [${mode}]`);
    for (const l of lines.slice(0, 12)) console.log(`  ${l}`);
    if (lines.length > 12) console.log(`  ... ${lines.length - 12} more`);
  }
}
await browser.close();
console.log(`differential: ${total - failures}/${total} agree (${modes.join(', ')})`);
process.exit(failures === 0 ? 0 : 1);
