// Fast-mode subset harness: every differential case (conformance/cases, run the way
// conformance/differential/run.mjs runs it, in each mode) under glance in exact mode and in
// fast mode (`fast: true` added to the case's options). Exit 1 on any (rule, node) fast mode
// reports in `violations` that exact mode does not, on any rule that differs without a trade
// in trades.json listing it, and when the measured agreement differs from agreement.json,
// which docs/COMPAT.md (Fast mode) is generated from (scripts/gen-fast.mjs).
//
//   node conformance/fast/run.mjs [--write] [--rule <id>]... [--mode rule|default|partial|all] [--only <text>]
//
// --write records the measured agreement in agreement.json (only for a full run: every case,
// every mode); then `npm run gen` regenerates the COMPAT section.
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { chromium } from 'playwright';
import { FACTS, loadCases } from '../differential/cases.mjs';
import { load, runMessaging, runPartials } from '../differential/drivers.mjs';
import { count, fastOnlyViolations, formatAgreement, judge, ruleAgreement, sorted, validateTrades } from './subset.mjs';

const ROOT = resolve(import.meta.dirname, '..', '..');
const AGREEMENT = resolve(import.meta.dirname, 'agreement.json');
const GLANCE = readFileSync(resolve(ROOT, 'dist/glance.min.js'), 'utf8');
const trades = validateTrades(JSON.parse(readFileSync(resolve(import.meta.dirname, 'trades.json'), 'utf8')).trades);

const args = process.argv.slice(2);
const values = (flag) => args.flatMap((a, i) => (args[i - 1] === flag ? [a] : []));
const rules = values('--rule');
const modeArg = values('--mode')[0] ?? 'all';
const modes = modeArg === 'all' ? ['rule', 'default', 'partial'] : [modeArg];
const only = values('--only')[0];
const full = rules.length === 0 && modeArg === 'all' && only === undefined;
const write = args.includes('--write');
if (write && !full) throw new Error('fast-subset: --write records a full run only (no --rule, --mode or --only)');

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

const measured = { modes, runs: runs.total, rules: sorted(tally) };
if (write) writeFileSync(AGREEMENT, formatAgreement(measured));
const committed = full && !write ? JSON.parse(readFileSync(AGREEMENT, 'utf8')) : null;
const problems = [
  ...errors,
  ...judge({ violations, tally, trades, committed: committed === null ? null : committed.rules }),
  ...(committed !== null && committed.runs !== runs.total ? [`agreement.json counts ${committed.runs} runs, measured ${runs.total}: rerun with --write`] : []),
];
for (const p of problems) console.log(`FAST ${p}`);
const rulesSame = Object.values(tally).filter((t) => t.identical === t.runs).length;
console.log(`fast-subset: ${runs.identical}/${runs.total} runs identical (${modes.join(', ')}); ${rulesSame}/${Object.keys(tally).length} rules identical on every run; ${violations.length} fast-only violation(s); ${trades.length} trade(s)`);
console.log(`fast-subset: ${problems.length === 0 ? 'subset invariant holds' : `${problems.length} problem(s)`}${write ? '; agreement.json written' : ''}`);
process.exit(problems.length === 0 ? 0 : 1);
