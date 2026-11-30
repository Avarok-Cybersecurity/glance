// Integration-fixture runner (docs/design/04-proof.md 4.3, docs/spec/integration-fixtures.md).
// Fetches the reference's test/ tree at the pinned tag into FIXTURES_DIR (outside the repo),
// runs every rules/ fixture whose rule glance implements, under glance and, as a calibration of
// this runner's choices, under the reference (black box), and removes the tree at the end.
// Clean room: prints only fixture names, groups, the selectors expected or unexpected, and
// pass/fail; never a fixture's contents, a page's console, or the reference's error text.
//
//   FIXTURES_DIR=<dir outside the repo> node conformance/fixtures/run.mjs [--rule <id>]...
// Choices for what §3 leaves unsettled: runOnly with the fixture's one rule; the fragment in a
// container of a complete top-level page, the run on the whole document; default options; the
// whole test/ tree served from one origin. Exit 1 when glance fails a fixture not listed in
// known.json, or a listed one passes or did not run (full runs only).
import { createRequire } from 'node:module';
import { readFileSync } from 'node:fs';
import { extname, resolve } from 'node:path';
import { chromium } from 'playwright';
import { CONTENT_TYPES } from '../content-types.mjs';
import { runMessaging } from '../differential/drivers.mjs';
import { compareGroups } from './compare.mjs';
import { SOURCE, checkout, discard, fixturePairs, servedFile, workDir } from './fetch.mjs';
import { readFixture } from './fixture.mjs';
import { ORIGIN, wrapperHtml, wrapperUrl } from './page.mjs';

const ROOT = resolve(import.meta.dirname, '..', '..');
const require = createRequire(resolve(ROOT, 'package.json'));
const ENGINES = { glance: readFileSync(resolve(ROOT, 'dist/glance.min.js'), 'utf8'), reference: require('axe-core').source };
const implemented = new Set(require(resolve(ROOT, 'dist/index.cjs')).getRules().map((r) => r.ruleId));
const KNOWN = new Set(Object.keys(JSON.parse(readFileSync(resolve(import.meta.dirname, 'known.json'), 'utf8'))).filter((k) => k !== '$comment'));
const WORKERS = 4;
const args = process.argv.slice(2);
const only = args.flatMap((a, i) => (args[i - 1] === '--rule' ? [a] : []));

const dir = workDir();
const root = await checkout(dir);
const missing = new Set();
const lines = [];
const perRule = new Map();
let unexpected = 0;
try {
  const fixtures = fixturePairs(root).map((p) => ({ ...p, id: `${p.relDir.replace(/^test\/integration\/rules\//, '')}/${p.name}`, f: readFixture(readFileSync(p.json, 'utf8'), p.name) }));
  console.log(`fixtures: ${SOURCE.tag} (${SOURCE.commit.slice(0, 12)}), ${fixtures.length} rules/ fixtures found`);
  const chosen = fixtures.filter((x) => only.length === 0 || only.includes(x.f.rule));
  for (const x of chosen) if (x.f.unknownKeys.length > 0) console.log(`note ${x.id}: unrecognised keys ${x.f.unknownKeys.join(', ')}`);
  for (const x of chosen.filter((y) => !implemented.has(y.f.rule))) console.log(`SKIP ${x.id}: rule ${x.f.rule} not implemented`);
  const queue = chosen.filter((x) => implemented.has(x.f.rule));

  const browser = await chromium.launch();
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
  const wrappers = new Map(queue.map((x) => [wrapperUrl(x.relDir, x.name), wrapperHtml(readFileSync(x.html, 'utf8'))]));
  await context.route('**/*', (route) => {
    const url = new URL(route.request().url());
    const page = wrappers.get(url.href);
    if (page !== undefined) return route.fulfill({ status: 200, contentType: 'text/html', body: page });
    if (url.origin !== ORIGIN) return route.abort();
    const body = servedFile(root, url.pathname);
    const type = CONTENT_TYPES[extname(url.pathname).toLowerCase()];
    if (body === null || type === undefined) {
      missing.add(url.pathname);
      return route.fulfill({ status: 404, body: '' });
    }
    return route.fulfill({ status: 200, contentType: type, body });
  });

  async function runIn(x, source) {
    const page = await context.newPage();
    try {
      await page.goto(wrapperUrl(x.relDir, x.name), { waitUntil: 'load', timeout: 15000 });
      return await runMessaging(page, source, {}, { options: { runOnly: { type: 'rule', values: [x.f.rule] } } });
    } catch (e) {
      return { error: e.name };
    } finally {
      await page.close();
    }
  }

  const verdict = (r, x) => (r.error !== undefined ? { ok: false, problems: [`error ${r.error}`], notes: [] } : compareGroups(x.f.groups, r.ok, x.f.rule));
  const done = [];
  await Promise.all(Array.from({ length: WORKERS }, async () => {
    while (queue.length > 0) {
      const x = queue.shift();
      const glance = verdict(await runIn(x, ENGINES.glance), x);
      const reference = verdict(await runIn(x, ENGINES.reference), x);
      done.push({ x, glance, reference });
    }
  }));
  await browser.close();
  done.sort((a, b) => a.x.id.localeCompare(b.x.id));
  for (const { x, glance, reference } of done) {
    const known = KNOWN.has(x.id);
    if (!glance.ok && !known) unexpected++;
    if (glance.ok && known) {
      unexpected++;
      lines.push(`NOW PASSES ${x.id}: listed in known.json; remove the entry`);
    }
    lines.push(`${glance.ok ? 'PASS' : known ? 'FAIL (known)' : 'FAIL'} ${x.id} [${x.f.rule}]${reference.ok ? '' : ' (reference also fails here)'}`);
    for (const p of glance.problems) lines.push(`  glance ${p}`);
    for (const n of glance.notes) lines.push(`  note ${n}`);
    const s = perRule.get(x.f.rule) ?? { total: 0, glance: 0, reference: 0 };
    s.total++;
    s.glance += glance.ok ? 1 : 0;
    s.reference += reference.ok ? 1 : 0;
    perRule.set(x.f.rule, s);
  }
  if (only.length === 0) for (const k of KNOWN) if (!done.some((d) => d.x.id === k)) {
    unexpected++;
    lines.push(`known.json names ${k}, which this run did not run`);
  }
} finally {
  discard(dir);
}
for (const l of lines) console.log(l);
for (const p of [...missing].sort()) console.log(`404 ${p}`);
for (const [rule, s] of [...perRule].sort()) console.log(`rule ${rule}: glance ${s.glance}/${s.total}, reference ${s.reference}/${s.total}`);
const t = [...perRule.values()].reduce((a, s) => ({ total: a.total + s.total, glance: a.glance + s.glance, reference: a.reference + s.reference }), { total: 0, glance: 0, reference: 0 });
console.log(`fixtures: glance ${t.glance}/${t.total} pass, reference ${t.reference}/${t.total} (calibration), tree removed`);
process.exit(unexpected === 0 ? 0 : 1);
