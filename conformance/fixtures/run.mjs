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
import { runRule } from './inpage.mjs';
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
  async function contextFor(source, viewport = { width: 1280, height: 900 }) {
    const context = await browser.newContext({ viewport });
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
  // PROBE (temporary): the reference under variant runner choices, pass/fail only.
  for (const x of queue) wrappers.set(`${wrapperUrl(x.relDir, x.name)}?late`, wrapperHtml(readFileSync(x.html, 'utf8')).replace('<script src="/axe.js"></script>', ''));
  const small = await contextFor(ENGINES.reference, { width: 800, height: 600 });
  async function probe(x) {
    const out = {};
    for (const [name, ctx, suffix, wait, runCtx] of [['late', contexts.reference, '?late', 0, RUN_CONTEXT], ['small', small, '', 0, RUN_CONTEXT], ['wait', contexts.reference, '', 1500, RUN_CONTEXT], ['doc', contexts.reference, '', 0, 'document']]) {
      const page = await ctx.newPage();
      try {
        await page.goto(wrapperUrl(x.relDir, x.name) + suffix, { waitUntil: 'load', timeout: 15000 });
        if (wait > 0) await page.waitForTimeout(wait);
        const r = await page.evaluate(async ({ c, rule }) => ({ ok: await window.axe.run(c === 'document' ? document : c, { runOnly: { type: 'rule', values: [rule] } }) }), { c: runCtx, rule: x.f.rule }).catch(async () => runRule(page, ENGINES.reference, runCtx, x.f.rule));
        out[name] = verdict(r, x).ok ? 'P' : 'F';
      } catch (e) {
        out[name] = `E(${e.name})`;
      } finally {
        await page.close();
      }
    }
    return out;
  }

  async function runIn(x, engine) {
    const page = await contexts[engine].newPage();
    try {
      await page.goto(wrapperUrl(x.relDir, x.name), { waitUntil: 'load', timeout: 15000 });
      return await runRule(page, ENGINES[engine], RUN_CONTEXT, x.f.rule);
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
      const glance = implemented.has(x.f.rule) ? verdict(await runIn(x, 'glance'), x) : null;
      const reference = verdict(await runIn(x, 'reference'), x);
      done.push({ x, glance, reference, probe: await probe(x) });
    }
  }));
  await browser.close();
  done.sort((a, b) => a.x.id.localeCompare(b.x.id));
  for (const { x, probe: pr, reference } of done) {
    const base = reference.ok ? 'P' : 'F';
    if (Object.values(pr).some((v) => v !== base)) console.log(`probe ${x.id}: base=${base} ${Object.entries(pr).map(([k, v]) => `${k}=${v}`).join(' ')}`);
  }
  for (const { x, glance, reference } of done) {
    const known = KNOWN.has(x.id);
    const s = perRule.get(x.f.rule) ?? { total: 0, glance: 0, ran: 0, reference: 0 };
    s.total++;
    s.reference += reference.ok ? 1 : 0;
    perRule.set(x.f.rule, s);
    const refLines = reference.problems.map((p) => `  reference ${p}`);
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
