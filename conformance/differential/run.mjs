// Differential suite: every case runs in a fresh page under the reference (axe-core 4.14.1,
// black box: only its `source` is injected) and under glance, with the same options; the
// results objects are compared field by field (compare.mjs). Exit 1 on any difference that
// known.json does not list, and on any listed one that no longer occurs (known.mjs).
//
//   node conformance/differential/run.mjs [--rule <id>]... [--mode rule|default|partial|all] [--only <text>]
//
// Modes: `rule` runs each case with runOnly its directory's rules (plus the case's sidecar
// options); `default` runs each case with no options at all, then keeps only the rules glance
// implements (getRules()) in both results, since glance runs fewer rules than the reference;
// `partial` is `rule` driven through runPartial/finishRun from outside the page (drivers.mjs).
// Pages under cases/facts/ belong to no rule and run in the default mode only.
import { createRequire } from 'node:module';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { chromium } from 'playwright';
import { diff, restrictToRules } from './compare.mjs';
import { differences, judge, validate } from './known.mjs';
import { FACTS, loadCases } from './cases.mjs';
import { load, runMessaging, runPartials } from './drivers.mjs';

const ROOT = resolve(import.meta.dirname, '..', '..');
const require = createRequire(resolve(ROOT, 'package.json'));
const REFERENCE = require('axe-core').source;
const GLANCE = readFileSync(resolve(ROOT, 'dist/glance.min.js'), 'utf8');
const glanceRules = new Set(require(resolve(ROOT, 'dist/index.cjs')).getRules().map((r) => r.ruleId));

const args = process.argv.slice(2);
const rules = args.flatMap((a, i) => (args[i - 1] === '--rule' ? [a] : []));
const modeArg = args.flatMap((a, i) => (args[i - 1] === '--mode' ? [a] : []))[0] ?? 'all';
const modes = modeArg === 'all' ? ['rule', 'default', 'partial'] : [modeArg];
// --only keeps the cases whose name contains the text (for iterating on a few cases).
const only = args.flatMap((a, i) => (args[i - 1] === '--only' ? [a] : []))[0];

async function runIn(context, source, c, spec, mode) {
  const page = await context.newPage();
  try {
    await load(page, c);
    return mode === 'partial' ? await runPartials(context, page, source, spec) : await runMessaging(page, source, c, spec);
  } finally {
    await page.close();
  }
}

const known = validate(JSON.parse(readFileSync(resolve(import.meta.dirname, 'known.json'), 'utf8')).known);
const runs = [];
const browser = await chromium.launch();
const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
await context.route('**/*', (route) => route.abort());
let failures = 0;
let total = 0;
for (const c of loadCases(resolve(ROOT, 'conformance/cases'), rules)) {
  if (only !== undefined && !c.name.includes(only)) continue;
  for (const mode of modes) {
    if (c.rule === FACTS && mode !== 'default') continue;
    const spec = mode === 'default'
      ? { options: {} }
      : { configure: c.configure, ctx: c.context, options: c.options ?? { runOnly: { type: 'rule', values: c.rules ?? [c.rule] } } };
    total++;
    const ref = await runIn(context, REFERENCE, c, spec, mode);
    const ours = await runIn(context, GLANCE, c, spec, mode);
    const scope = mode === 'default' ? (r) => restrictToRules(r, glanceRules) : (r) => r;
    const lines = ref.error !== undefined || ours.error !== undefined
      ? (ref.error === ours.error ? [] : [`error: reference ${ref.error}, glance ${ours.error}`])
      : diff(scope(ref.ok), scope(ours.ok));
    const id = `${c.rule}/${c.name}`;
    const errored = ref.error !== undefined || ours.error !== undefined;
    const keys = lines.length === 0 ? [] : errored ? null : differences(scope(ref.ok), scope(ours.ok));
    runs.push({ case: id, mode, keys });
    if (lines.length === 0) continue;
    failures++;
    console.log(`DIFF ${id} [${mode}]${keys === null ? '' : ` ${keys.join(' | ')}`}`);
    for (const l of lines.slice(0, 12)) console.log(`  ${l}`);
    if (lines.length > 12) console.log(`  ... ${lines.length - 12} more`);
  }
}
await browser.close();
console.log(`differential: ${total - failures}/${total} agree (${modes.join(', ')})`);
const problems = judge(runs, known);
for (const p of problems) console.log(`KNOWN ${p}`);
console.log(`known differences: ${problems.length === 0 ? 'all listed, none stale' : `${problems.length} problem(s)`}`);
process.exit(problems.length === 0 ? 0 : 1);
