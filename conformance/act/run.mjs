// ACT runner (docs/design/04-proof.md 4.1). Fetches the ACT Rules test cases at the commit in
// source.json, and runs every case of every ACT rule that maps (conformance/act-map.json) to a
// rule glance implements, under the reference (black box: only its `source` is injected) and
// under glance, with runOnly the implemented mapped rules. Pass criterion: the two results
// objects agree field by field (differential/compare.mjs). Separately, the reference runs with
// every mapped rule and its ACT outcome is compared with the ACT expectation; departures are
// the act section of docs/COMPAT-ACT.md, checked fresh here and rewritten by --write-compat.
// That section is layout-dependent, so Linux (CI) is canonical; compat.mjs decides.
//
//   ACT_CACHE_DIR=<dir outside the repo> node conformance/act/run.mjs [--act <id>]...
//     [--write-compat [--force-platform]] [--stale-out <file>]
// --stale-out writes this run's COMPAT-ACT.md to <file> when the committed one is stale.
// Exit 1 on a glance/reference disagreement not listed in known.json, a known.json entry that
// now agrees or did not run, a stale COMPAT-ACT.md section or a refused --write-compat (full
// runs only).
import { createRequire } from 'node:module';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { chromium } from 'playwright';
import { diff } from '../differential/compare.mjs';
import { runMessaging } from '../differential/drivers.mjs';
import { parseRule } from './cases.mjs';
import { SOURCE, checkout, ruleFiles } from './fetch.mjs';
import { actOutcome, consistent, departs } from './outcome.mjs';
import { compatDecision } from './compat.mjs';
import { summaryLines } from './report.mjs';
import { load, loadable } from './serve.mjs';

const ROOT = resolve(import.meta.dirname, '..', '..');
const require = createRequire(resolve(ROOT, 'package.json'));
const REFERENCE = require('axe-core').source;
const GLANCE = readFileSync(resolve(ROOT, 'dist/glance.min.js'), 'utf8');
const implemented = new Set(require(resolve(ROOT, 'dist/index.cjs')).getRules().map((r) => r.ruleId));
const actMap = JSON.parse(readFileSync(resolve(ROOT, 'conformance/act-map.json'), 'utf8')).rules;
const COMPAT = resolve(ROOT, 'docs/COMPAT-ACT.md');
const KNOWN = new Set(Object.keys(JSON.parse(readFileSync(resolve(import.meta.dirname, 'known.json'), 'utf8'))).filter((k) => k !== '$comment'));
const WORKERS = 4;

const args = process.argv.slice(2);
const only = args.flatMap((a, i) => (args[i - 1] === '--act' ? [a] : []));
const writeCompat = args.includes('--write-compat');
const forcePlatform = args.includes('--force-platform');
const staleOutAt = args.indexOf('--stale-out');
const staleOut = staleOutAt >= 0 ? args[staleOutAt + 1] : undefined;
if (staleOutAt >= 0 && (staleOut === undefined || staleOut.startsWith('--'))) throw new Error('act: --stale-out needs a file path');

const repoRoot = await checkout();
const rules = ruleFiles(repoRoot).map(({ file, text }) => parseRule(text, file))
  .filter((r) => (only.length === 0 || only.includes(r.id)) && (actMap[r.id] ?? []).some((id) => implemented.has(id)));
for (const id of only) if (!rules.some((r) => r.id === id)) throw new Error(`act: ${id} is not an ACT rule mapped to an implemented rule`);
for (const id of Object.keys(actMap)) if (only.length === 0 && !ruleFiles(repoRoot).some((f) => f.file.endsWith(`-${id}.md`))) console.log(`note: act-map ACT rule ${id} is not in the pinned ACT commit`);

const browser = await chromium.launch();
const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });

async function runIn(source, c, ids) {
  const page = await context.newPage();
  try {
    await load(page, repoRoot, c);
    return await runMessaging(page, source, c, { options: { runOnly: { type: 'rule', values: ids } } });
  } catch (e) {
    return { error: `${e.name}: ${e.message.split('\n')[0]}` };
  } finally {
    await page.close();
  }
}

async function runCase(c) {
  const ours = await runIn(GLANCE, c, c.glanceRules);
  const ref = await runIn(REFERENCE, c, c.glanceRules);
  const refAll = c.mapped.length === c.glanceRules.length ? ref : await runIn(REFERENCE, c, c.mapped);
  const lines = ref.error !== undefined || ours.error !== undefined
    ? (ref.error === ours.error ? [] : [`error: reference ${ref.error}, glance ${ours.error}`])
    : diff(ref.ok, ours.ok);
  const ids = new Set(c.glanceRules);
  const outcome = (r) => (r.error !== undefined ? 'error' : actOutcome(r.ok, ids));
  const reference = refAll.error !== undefined ? 'error' : actOutcome(refAll.ok, new Set(c.mapped));
  return { c, lines, sameOutcome: outcome(ref) === outcome(ours), glanceOutcome: outcome(ours), refOutcome: outcome(ref), reference };
}

const cases = rules.flatMap((r) => r.cases.map((x) => ({
  ...x, actId: r.id, name: r.name, key: `${x.expected}-${x.n}`,
  mapped: actMap[r.id], glanceRules: actMap[r.id].filter((id) => implemented.has(id)),
})));
const skipped = cases.filter((c) => !loadable(c.lang));
const queue = cases.filter((c) => loadable(c.lang));
const done = [];
await Promise.all(Array.from({ length: WORKERS }, async () => {
  while (queue.length > 0) done.push(await runCase(queue.shift()));
}));
await browser.close();
const order = (a, b) => a.c.actId.localeCompare(b.c.actId) || a.c.expected.localeCompare(b.c.expected) || a.c.n - b.c.n;
done.sort(order);

let disagreements = 0;
let unexpected = 0;
for (const d of done) {
  const id = `${d.c.actId}/${d.c.key}`;
  if (d.lines.length === 0) {
    if (KNOWN.has(id)) {
      unexpected++;
      console.log(`AGREES ${id}: listed in known.json but now agrees; remove the entry`);
    }
    continue;
  }
  disagreements++;
  if (!KNOWN.has(id)) unexpected++;
  console.log(`DIFF${KNOWN.has(id) ? ' (known)' : ''} ${id} [${d.c.glanceRules.join(', ')}] outcome reference ${d.refOutcome}, glance ${d.glanceOutcome}`);
  for (const l of d.lines.slice(0, 8)) console.log(`  ${l}`);
  if (d.lines.length > 8) console.log(`  ... ${d.lines.length - 8} more`);
}
const perRule = rules.map((r) => {
  const mine = done.filter((d) => d.c.actId === r.id);
  return {
    actId: r.id, name: r.name, glanceRules: actMap[r.id].filter((id) => implemented.has(id)), total: mine.length,
    sameResults: mine.filter((d) => d.lines.length === 0).length, sameOutcome: mine.filter((d) => d.sameOutcome).length,
    departures: mine.filter((d) => departs(d.c.expected, d.reference)).length,
  };
});
for (const l of summaryLines(perRule)) console.log(l);
for (const s of skipped) console.log(`skipped ${s.actId}/${s.key}: a ${s.lang} code block is not a document`);

const rows = done.filter((d) => departs(d.c.expected, d.reference)).map((d) => ({
  actId: d.c.actId, name: d.c.name, key: d.c.key, expected: d.c.expected, reference: d.reference,
  consistent: consistent(d.c.expected, d.reference),
}));
const total = done.length;
const sameOutcome = done.filter((d) => d.sameOutcome).length;
console.log(`act: results agree ${total - disagreements}/${total}, outcome agree ${sameOutcome}/${total}, `
  + `reference = ACT ${total - rows.length}/${total} (consistent ${total - rows.filter((r) => !r.consistent).length}/${total}), `
  + `${skipped.length} skipped, commit ${SOURCE.commit.slice(0, 12)}`);

let stale = false;
if (only.length === 0) {
  const text = readFileSync(COMPAT, 'utf8');
  const decision = compatDecision({ text, rows, source: SOURCE, platform: process.platform, write: writeCompat, force: forcePlatform });
  if (decision.notice !== undefined) console.log(decision.notice);
  if (decision.action === 'write') writeFileSync(COMPAT, decision.next);
  if (decision.action === 'refuse') stale = true;
  if (decision.action === 'stale') {
    stale = true;
    console.log(`act: the act section of docs/COMPAT-ACT.md is stale on ${process.platform}; commit CI's compat-act artifact`);
    for (const l of decision.diff) console.log(l);
    if (staleOut !== undefined) {
      mkdirSync(dirname(staleOut), { recursive: true });
      writeFileSync(staleOut, decision.next);
    }
  }
}
for (const k of KNOWN) if (only.length === 0 && !done.some((d) => `${d.c.actId}/${d.c.key}` === k)) {
  unexpected++;
  console.log(`known.json names ${k}, which this run did not run`);
}
process.exit(unexpected === 0 && !stale ? 0 : 1);
