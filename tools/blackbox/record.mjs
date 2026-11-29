// Black-box recorder: runs the pinned reference package on one HTML input and prints the
// observable result with every human-readable string removed (help, description, message,
// failureSummary), so recorded fixtures hold interface data only: ids, tags, impacts,
// outcomes, targets and check data.
// Usage: node record.mjs <input.html> [ruleId,ruleId,...] [--options '<json>']
import { chromium } from 'playwright';
import axe from 'axe-core';
import { readFileSync } from 'node:fs';

const [file, ruleArg, flag, optJson] = process.argv.slice(2);
if (!file) throw new Error('usage: record.mjs <input.html> [rules] [--options json]');
const html = readFileSync(file, 'utf8');
const rules = ruleArg && ruleArg !== '-' ? ruleArg.split(',') : null;
const extra = flag === '--options' ? JSON.parse(optJson) : {};
const options = { ...(rules ? { runOnly: { type: 'rule', values: rules } } : {}), ...extra };

const strip = (check) => ({ id: check.id, impact: check.impact, data: check.data ?? null,
  relatedNodes: (check.relatedNodes ?? []).map((n) => n.target) });
const node = (n) => ({ target: n.target, impact: n.impact ?? null, html: n.html,
  any: n.any.map(strip), all: n.all.map(strip), none: n.none.map(strip) });
const group = (list) => list.map((r) => ({ id: r.id, impact: r.impact ?? null, tags: r.tags,
  nodes: r.nodes.map(node) }));

const browser = await chromium.launch();
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  await page.route('**/*', (route) => route.abort());
  await page.setContent(html, { waitUntil: 'load' });
  await page.evaluate(axe.source);
  const r = await page.evaluate((o) => window.axe.run(document, o), options);
  const out = { engine: `${r.testEngine.name}@${r.testEngine.version}`, options,
    violations: group(r.violations), passes: group(r.passes),
    incomplete: group(r.incomplete), inapplicable: r.inapplicable.map((x) => x.id) };
  process.stdout.write(JSON.stringify(out, null, 2) + '\n');
} finally {
  await browser.close();
}
