// Writes the fuzz seed corpora (gitignored; regenerated, never committed): for snapshot_decode,
// every recorded snapshot (conformance/snapshots/*.json) packed with the collector's own packer;
// for css_color, colour strings in each syntax the parser reads.
//   node fuzz/seeds.mjs
import { build } from 'esbuild';
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const ROOT = resolve(import.meta.dirname, '..');
const OUT = join(ROOT, 'fuzz', 'corpus');
const bundle = await build({
  entryPoints: [join(ROOT, 'js/src/collector/pack.ts')],
  bundle: true, write: false, format: 'esm', platform: 'node', logLevel: 'warning',
});
const { pack } = await import(`data:text/javascript;base64,${Buffer.from(bundle.outputFiles[0].text).toString('base64')}`);

const snapDir = join(OUT, 'snapshot_decode');
mkdirSync(snapDir, { recursive: true });
const recorded = readdirSync(join(ROOT, 'conformance/snapshots')).filter((f) => f.endsWith('.json'));
for (const f of recorded) {
  const r = JSON.parse(readFileSync(join(ROOT, 'conformance/snapshots', f), 'utf8'));
  writeFileSync(join(snapDir, f.replace(/\.json$/, '.bin')), pack(r.tables, r.strings));
}

const COLOURS = [
  'rgb(119, 119, 119)', 'rgba(0, 0, 0, 0.4)', 'rgb(100 125 102 / 50%)', 'rgb(100% 0% 50%)', '#abc', '#AbCdEf',
  '#00000080', '#0008', 'transparent', 'currentcolor', 'rebeccapurple', 'hsl(120deg 50% 50%)',
  'hsla(120, 50%, 50%, 0.3)', 'hwb(90 10% 20%)', 'lab(50% 40 -20)', 'lch(50% 30 270deg)', 'oklab(0.5 0.1 -0.1)',
  'oklch(0.6 0.2 30 / 0.5)', 'color(srgb 0.5 0.25 1)', 'color(display-p3 1 0 0)', 'color(xyz-d65 0.2 0.3 0.4 / 50%)',
  'color(rec2020 0.1 0.2 0.3)', 'rgb(none 0 0)', 'RGB(300, -5, 0)', 'rgba(1e2, 2.5e1, .5, 1e-1)',
];
const cssDir = join(OUT, 'css_color');
mkdirSync(cssDir, { recursive: true });
COLOURS.forEach((c, i) => writeFileSync(join(cssDir, `seed-${i}`), c));
console.log(`fuzz seeds: ${recorded.length} snapshots, ${COLOURS.length} colours in ${OUT}`);
