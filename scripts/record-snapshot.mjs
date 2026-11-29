// Records the collector's snapshot of an HTML file, with eager host answers, as JSON for the
// Rust replay tests: node scripts/record-snapshot.mjs <input.html> <output.json>
import { build } from 'esbuild';
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { chromium } from 'playwright';

const ROOT = resolve(import.meta.dirname, '..');
const [input, output] = process.argv.slice(2);
if (input === undefined || output === undefined) {
  console.error('usage: node scripts/record-snapshot.mjs <input.html> <output.json>');
  process.exit(2);
}
const bundle = await build({
  entryPoints: [resolve(ROOT, 'js/dev/record-entry.ts')],
  bundle: true, write: false, format: 'iife', target: 'es2022', logLevel: 'warning',
});
const browser = await chromium.launch();
const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
await context.route('**/*', (route) => route.abort());
const page = await context.newPage();
await page.setContent(readFileSync(resolve(input), 'utf8'));
await page.evaluate(bundle.outputFiles[0].text);
const json = await page.evaluate(() => window.__glanceRecord());
await browser.close();
const pretty = JSON.stringify(JSON.parse(json), (k, v) => v, 0);
writeFileSync(resolve(output), `${pretty}\n`);
console.log(`record-snapshot: ${output} (${pretty.length} bytes)`);
