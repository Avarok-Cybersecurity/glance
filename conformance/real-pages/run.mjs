// Real-page agreement: both engines run the rules they both list (the bench's `common`
// configuration) on each recorded page, replayed from its HAR exactly as the whole-run bench
// opens it (bench/whole/open.mjs), and their results are compared rule by rule and node by node
// (nodes.mjs). The reference is a black box: only its published `source` is injected.
//   GLANCE_HAR_DIR=<phase-0 HARs> node conformance/real-pages/run.mjs [--page <id>]... [--rule <id>]...
//     [--lines <n>] [--dump <dir>]
// --dump writes each engine's raw results to <dir>/<page>.<engine>.json for closer reading.
// Exit 1 when any rule disagrees.
import { readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { chromium } from 'playwright';
import { PAGES } from '../../bench/phase0/pages.mjs';
import { commonRules } from '../../bench/whole/measure.mjs';
import { openWorkload } from '../../bench/whole/open.mjs';
import { compareResults } from './nodes.mjs';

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

// Both engines run on one load of the page, the reference first: a recorded page can differ
// between loads (ids generated at random, script-inserted markers), which would read as node
// differences. Each injection replaces window.axe, so each run is its own engine's.
async function resultsOf(browser, id, common) {
  const { context, page } = await openWorkload(browser, id, HAR_DIR);
  try {
    const out = {};
    for (const engine of ['reference', 'glance']) {
      await page.evaluate(SOURCES[engine]);
      out[engine] = await page.evaluate((values) => window.axe.run(document, { runOnly: { type: 'rule', values } }), common);
    }
    return out;
  } finally {
    await context.close();
  }
}

const browser = await chromium.launch();
let disagreeing = 0;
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
    disagreeing += rules.length;
  }
} finally {
  await browser.close();
}
process.exit(disagreeing === 0 ? 0 : 1);
