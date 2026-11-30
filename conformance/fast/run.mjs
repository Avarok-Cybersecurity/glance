// Fast-mode subset harness: every differential case (conformance/cases, run the way
// conformance/differential/run.mjs runs it, in each mode) under glance in exact mode and in
// fast mode (`fast: true` added to the case's options). Exit 1 on any (rule, node) fast mode
// reports in `violations` that exact mode does not, and on any rule that differs without a
// trade in trades.json listing it. Nothing measured is committed: the log prints, per rule
// that differs, how often its results and its node sets agree with exact mode.
//
//   node conformance/fast/run.mjs [--rule <id>]... [--mode rule|default|partial|all] [--only <text>]
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { chromium } from 'playwright';
import { FACTS, loadCases } from '../differential/cases.mjs';
import { load, runMessaging, runPartials } from '../differential/drivers.mjs';
import { count, fastOnlyViolations, judge, ruleAgreement, sorted, validateTrades } from './subset.mjs';

const ROOT = resolve(import.meta.dirname, '..', '..');
const GLANCE = readFileSync(resolve(ROOT, 'dist/glance.min.js'), 'utf8');
const trades = validateTrades(JSON.parse(readFileSync(resolve(import.meta.dirname, 'trades.json'), 'utf8')).trades);

const args = process.argv.slice(2);
const values = (flag) => args.flatMap((a, i) => (args[i - 1] === flag ? [a] : []));
const rules = values('--rule');
const modeArg = values('--mode')[0] ?? 'all';
const modes = modeArg === 'all' ? ['rule', 'default', 'partial'] : [modeArg];
const only = values('--only')[0];

async function runIn(context, c, spec, mode) {
  const page = await context.newPage();
  try {
    await load(page, c);
    return mode === 'partial' ? await runPartials(context, page, GLANCE, spec) : await runMessaging(page, GLANCE, c, spec);
  } finally {
    await page.close();
  }
}

const browser = await chromium.launch();
const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
await context.route('**/*', (route) => route.abort());
const violations = [];
const errors = [];
const tally = {};
const runs = { total: 0, identical: 0 };
for (const c of loadCases(resolve(ROOT, 'conformance/cases'), rules)) {
  if (only !== undefined && !c.name.includes(only)) continue;
  for (const mode of modes) {
    if (c.rule === FACTS && mode !== 'default') continue;
    const options = mode === 'default' ? {} : (c.options ?? { runOnly: { type: 'rule', values: c.rules ?? [c.rule] } });
    const spec = (o) => (mode === 'default' ? { options: o } : { configure: c.configure, ctx: c.context, options: o });
    const exact = await runIn(context, c, spec(options), mode);
    const fast = await runIn(context, c, spec({ ...options, fast: true }), mode);
    const id = `${c.rule}/${c.name}`;
    runs.total++;
    if (exact.error !== undefined || fast.error !== undefined) {
      if (exact.error !== fast.error) errors.push(`${id} [${mode}]: error: exact ${exact.error}, fast ${fast.error}`);
      else runs.identical++;
      continue;
    }
    for (const key of fastOnlyViolations(exact.ok, fast.ok)) violations.push({ case: id, mode, key });
    const agreement = ruleAgreement(exact.ok, fast.ok);
    if (agreement.every((r) => r.identical)) runs.identical++;
    count(tally, agreement);
  }
}
await browser.close();

const pct = (n, d) => `${Math.floor((1000 * n) / d) / 10}%`;
for (const [id, t] of Object.entries(sorted(tally))) {
  if (t.identical < t.runs) console.log(`RATE ${id}: ${t.runs} runs, identical results ${pct(t.identical, t.runs)}, same nodes ${pct(t.sameNodes, t.runs)}`);
}
const problems = [...errors, ...judge({ violations, tally, trades })];
for (const p of problems) console.log(`FAST ${p}`);
const rulesSame = Object.values(tally).filter((t) => t.identical === t.runs).length;
console.log(`fast-subset: ${runs.identical}/${runs.total} runs identical (${modes.join(', ')}); ${rulesSame}/${Object.keys(tally).length} rules identical on every run; ${violations.length} fast-only violation(s); ${trades.length} trade(s)`);
console.log(`fast-subset: ${problems.length === 0 ? 'subset invariant holds' : `${problems.length} problem(s)`}`);
process.exit(problems.length === 0 ? 0 : 1);
