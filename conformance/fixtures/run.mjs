// Integration-fixture runner (docs/design/04-proof.md 4.3, docs/spec/integration-fixtures.md).
// Fetches the reference's test/ tree at the pinned tag into FIXTURES_DIR (outside the repo),
// runs every rules/ fixture whose rule glance implements under glance, and every fixture under the
// reference (black box) as a calibration of this runner's choices, and removes the tree at the end.
// Clean room: prints only fixture names, rule ids, groups, the selectors expected or unexpected,
// pass/fail and error names/messages; never a fixture's contents or a page's console.
//
//   FIXTURES_DIR=<dir outside the repo> node conformance/fixtures/run.mjs [--rule <id>]...
// Choices for what §3 leaves unsettled: runOnly with the fixture's one rule; the fragment in the
// #fixture container of a complete top-level page that loads the engine in its head, the run on
// that container (page.mjs); default options otherwise; the
// whole test/ tree served from one origin (serve.mjs: repository root, then test/; the engine
// under test at /axe.js). Exit 1 when glance fails a fixture not listed in
// known.json, or a listed one passes or did not run (full runs only).
import { createRequire } from 'node:module';
import { readFileSync } from 'node:fs';
import { extname, resolve } from 'node:path';
import { chromium } from 'playwright';
import { CONTENT_TYPES } from '../content-types.mjs';
import { compareGroups } from './compare.mjs';
import { SOURCE, checkout, discard, fixturePairs, servedFile, workDir } from './fetch.mjs';
import { readFixture } from './fixture.mjs';
import { pageErrorLine, runRule } from './inpage.mjs';
import { ORIGIN, RUN_CONTEXT, wrapperHtml, wrapperUrl } from './page.mjs';
import { ENGINE_PATH, treePaths } from './serve.mjs';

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
  // The reference runs every fixture, so the calibration covers the rules glance skips too.
  for (const x of chosen.filter((y) => !implemented.has(y.f.rule))) console.log(`SKIP ${x.id}: rule ${x.f.rule} not implemented by glance; reference only`);
  const queue = chosen.slice();

  const browser = await chromium.launch();
  const wrappers = new Map(queue.map((x) => [wrapperUrl(x.relDir, x.name), wrapperHtml(readFileSync(x.html, 'utf8'))]));
  // One context per engine: a page that loads the bundle itself gets the engine under test.
  async function contextFor(source) {
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
    await context.route('**/*', (route) => {
      const url = new URL(route.request().url());
      const page = wrappers.get(url.href);
      if (page !== undefined) return route.fulfill({ status: 200, contentType: 'text/html', body: page });
      if (url.origin !== ORIGIN) return route.abort();
      if (url.pathname === ENGINE_PATH) return route.fulfill({ status: 200, contentType: 'text/javascript', body: source });
      const type = CONTENT_TYPES[extname(url.pathname).toLowerCase()];
      const body = treePaths(url.pathname).map((p) => servedFile(root, p)).find((b) => b !== null) ?? null;
      if (body === null || type === undefined) {
        missing.add(url.pathname);
        return route.fulfill({ status: 404, body: '' });
      }
      return route.fulfill({ status: 200, contentType: type, body });
    });
    return context;
  }
  const contexts = { glance: await contextFor(ENGINES.glance), reference: await contextFor(ENGINES.reference) };

  async function runIn(x, engine) {
    const page = await contexts[engine].newPage();
    const pageErrors = [];
    page.on('pageerror', (e) => pageErrors.push(pageErrorLine(e)));
    try {
      await page.goto(wrapperUrl(x.relDir, x.name), { waitUntil: 'load', timeout: 15000 });
      return { ...(await runRule(page, ENGINES[engine], RUN_CONTEXT, x.f.rule)), pageErrors };
    } catch (e) {
      return { error: e.name, pageErrors };
    } finally {
      await page.close();
    }
  }

  const verdict = (r, x) => {
    const v = r.error !== undefined ? { ok: false, problems: [`error ${r.error}`], notes: [] } : compareGroups(x.f.groups, r.ok, x.f.rule);
    return { ...v, notes: [...v.notes, ...r.pageErrors.map((e) => `page error ${e}`)] };
  };
  const done = [];
  await Promise.all(Array.from({ length: WORKERS }, async () => {
    while (queue.length > 0) {
      const x = queue.shift();
      const glance = implemented.has(x.f.rule) ? verdict(await runIn(x, 'glance'), x) : null;
      const reference = verdict(await runIn(x, 'reference'), x);
      done.push({ x, glance, reference });
    }
  }));
  // PROBE (temporary): the reference with the fragment assigned to #fixture's innerHTML after load
  // (its scripts then never run), versus the fragment parsed with the page; pass/fail only.
  for (const x of chosen) wrappers.set(`${wrapperUrl(x.relDir, x.name)}?empty`, wrapperHtml(''));
  const diffs = [];
  for (const { x, reference } of done) {
    const page = await contexts.reference.newPage();
    let v;
    try {
      await page.goto(`${wrapperUrl(x.relDir, x.name)}?empty`, { waitUntil: 'load', timeout: 15000 });
      await page.evaluate(async (html) => {
        const c = document.getElementById('fixture');
        c.innerHTML = html;
        await Promise.all([...c.querySelectorAll('iframe, object, frame')].map((f) => new Promise((r) => {
          f.addEventListener('load', r, { once: true });
          setTimeout(r, 5000);
        })));
      }, readFileSync(x.html, 'utf8'));
      v = verdict({ ...(await runRule(page, ENGINES.reference, RUN_CONTEXT, x.f.rule)), pageErrors: [] }, x);
    } catch (e) {
      v = { ok: false, problems: [`error ${e.name}`] };
    } finally {
      await page.close();
    }
    if (v.ok !== reference.ok) diffs.push(`probe innerHTML ${x.id}: ${v.ok ? 'PASS' : 'FAIL'} (parsed: ${reference.ok ? 'PASS' : 'FAIL'}) ${v.problems.join('; ')}`);
    else if (!v.ok) diffs.push(`probe innerHTML ${x.id}: FAIL both ${v.problems.join('; ')}`);
  }
  for (const d of diffs) console.log(d);
  await browser.close();
  done.sort((a, b) => a.x.id.localeCompare(b.x.id));
  for (const { x, glance, reference } of done) {
    const known = KNOWN.has(x.id);
    const s = perRule.get(x.f.rule) ?? { total: 0, glance: 0, ran: 0, reference: 0 };
    s.total++;
    s.reference += reference.ok ? 1 : 0;
    perRule.set(x.f.rule, s);
    const refLines = [...reference.problems, ...reference.notes.filter((n) => n.startsWith('page error'))].map((p) => `  reference ${p}`);
    if (glance === null) {
      if (known) unexpected++;
      lines.push(`${reference.ok ? 'REF PASS' : 'REF FAIL'} ${x.id} [${x.f.rule}] (glance: not implemented)${known ? ': listed in known.json; remove the entry' : ''}`, ...refLines);
      continue;
    }
    s.ran++;
    s.glance += glance.ok ? 1 : 0;
    if (!glance.ok && !known) unexpected++;
    if (glance.ok && known) {
      unexpected++;
      lines.push(`NOW PASSES ${x.id}: listed in known.json; remove the entry`);
    }
    lines.push(`${glance.ok ? 'PASS' : known ? 'FAIL (known)' : 'FAIL'} ${x.id} [${x.f.rule}]${reference.ok ? '' : ' (reference also fails here)'}`);
    for (const p of glance.problems) lines.push(`  glance ${p}`);
    lines.push(...refLines);
    for (const n of glance.notes) lines.push(`  note ${n}`);
  }
  if (only.length === 0) for (const k of KNOWN) if (!done.some((d) => d.x.id === k && d.glance !== null)) {
    unexpected++;
    lines.push(`known.json names ${k}, which this run did not run`);
  }
} finally {
  discard(dir);
}
for (const l of lines) console.log(l);
for (const p of [...missing].sort()) console.log(`404 ${p}`);
for (const [rule, s] of [...perRule].sort()) console.log(`rule ${rule}: glance ${s.ran === 0 ? 'not implemented' : `${s.glance}/${s.ran}`}, reference ${s.reference}/${s.total}`);
const t = [...perRule.values()].reduce((a, s) => ({ total: a.total + s.total, ran: a.ran + s.ran, glance: a.glance + s.glance, reference: a.reference + s.reference }), { total: 0, ran: 0, glance: 0, reference: 0 });
console.log(`fixtures: glance ${t.glance}/${t.ran} pass, reference ${t.reference}/${t.total} (calibration, every fixture), tree removed`);
process.exit(unexpected === 0 ? 0 : 1);
