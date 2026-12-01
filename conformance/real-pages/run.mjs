// Real-page agreement: both engines run the rules they both list (the bench's `common`
// configuration) on each recorded page, each engine on its own fresh load replayed from the HAR
// (bench/whole/open.mjs, with Math.random seeded so generated ids repeat), and their results are
// compared rule by rule and node by node (nodes.mjs). The reference is a black box: only its
// published `source` is injected.
//   GLANCE_HAR_DIR=<phase-0 HARs> node conformance/real-pages/run.mjs [--page <id>]... [--rule <id>]...
//     [--lines <n>] [--dump <dir>]
// --dump writes each engine's raw results to <dir>/<page>.<engine>.json for closer reading.
// Each node difference is tallied by kind (nodes.mjs kindOf) and judged against known.json
// (known.mjs): exit 1 on a kind not listed, a count that changed, or a listed kind now gone.
import { readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { chromium } from 'playwright';
import { PAGES } from '../../bench/phase0/pages.mjs';
import { commonRules } from '../../bench/whole/measure.mjs';
import { openSeededWorkload } from '../../bench/whole/open.mjs';
import { judge } from './known.mjs';
import { compareResults, kinds } from './nodes.mjs';

const ROOT = resolve(import.meta.dirname, '..', '..');
const require = createRequire(resolve(ROOT, 'package.json'));
const SOURCES = { reference: require('axe-core').source, glance: readFileSync(resolve(ROOT, 'dist/glance.min.js'), 'utf8') };
const HAR_DIR = process.env.GLANCE_HAR_DIR;
if (!HAR_DIR) throw new Error('set GLANCE_HAR_DIR to the directory holding the phase-0 HAR recordings');

const args = process.argv.slice(2);
const flag = (name) => args.flatMap((a, i) => (args[i - 1] === name ? [a] : []));
const pages = flag('--page').length ? flag('--page') : PAGES.map((p) => p.id);
const onlyRules = flag('--rule').length ? new Set(flag('--rule')) : undefined;
const maxLines = Number(flag('--lines')[0] ?? 8);
const dump = flag('--dump')[0];

// Each engine runs on its own fresh load, as the whole-run bench measures them: on one shared
// load the reference ran first and left the page scrolled, which glance then saw as covers. The
// loads are seeded (openSeededWorkload) so ids a page generates at random match across them.
async function resultsOf(browser, id, common) {
  const out = {};
  for (const engine of ['reference', 'glance']) {
    const { context, page } = await openSeededWorkload(browser, id, HAR_DIR);
    try {
      await page.evaluate(SOURCES[engine]);
      out[engine] = await page.evaluate((values) => window.axe.run(document, { runOnly: { type: 'rule', values } }), common);
    } finally {
      await context.close();
    }
  }
  return out;
}

const KNOWN = JSON.parse(readFileSync(resolve(import.meta.dirname, 'known.json'), 'utf8')).known;
const browser = await chromium.launch();
const found = [];
try {
  const common = await commonRules(browser, [SOURCES.reference, SOURCES.glance]);
  for (const id of pages) {
    const { reference: ref, glance: ours } = await resultsOf(browser, id, common);
    if (dump) for (const [e, r] of [['reference', ref], ['glance', ours]]) writeFileSync(resolve(dump, `${id}.${e}.json`), JSON.stringify(r));
    const rules = compareResults(ref, ours, onlyRules);
    const agree = (onlyRules ? onlyRules.size : common.length) - rules.length;
    console.log(`${id}: ${agree}/${agree + rules.length} rules agree per node`);
    for (const r of rules) {
      console.log(`  DIFF ${r.id}: ${r.counts ?? ''} (only reference ${r.onlyRef ?? '-'}, only glance ${r.onlyOurs ?? '-'})`);
      for (const l of r.lines.slice(0, maxLines)) console.log(`    ${l}`);
      if (r.lines.length > maxLines) console.log(`    ... ${r.lines.length - maxLines} more`);
    }
    for (const k of kinds(ref, ours, onlyRules)) {
      console.log(`  KIND ${k.rule} "${k.kind}": ${k.count}`);
      found.push({ page: id, ...k });
    }
  }
} finally {
  await browser.close();
}
const failures = judge(found, KNOWN, pages, onlyRules);
for (const f of failures) console.log(`KNOWN ${f}`);
console.log(`known differences: ${failures.length === 0 ? 'all listed, none stale' : `${failures.length} problem(s)`}`);
process.exit(failures.length === 0 ? 0 : 1);
