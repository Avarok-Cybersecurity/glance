// The README's benchmark text, drawn from the same cells as the charts (chart.mjs) so no number
// there is typed by hand. Pure: cells in, Markdown strings out; scripts/bench-charts.mjs writes
// them between the README's `bench-<name>` markers. The headline is exact mode under `common`
// (the one configuration that runs the same rules under both engines); fast mode, glance's
// alone, is a separate column and never the headline.
import { cells, ms } from './chart.mjs';

const ratio = (axe, glance) => axe.run_ms.median / glance.run_ms.median;

/** Per workload with both engines under common: the axe-core and glance lines, and fast mode's. */
function rows(c) {
  return c.workloads.flatMap((w) => {
    const axe = c.get(w, 'common', 'axe-core');
    const glance = c.get(w, 'common', 'glance');
    if (axe === undefined || glance === undefined) return [];
    return [{ w, axe, glance, fast: c.get(w, 'common-fast', 'glance') }];
  });
}

/** axe-core under common over glance under `config`, for each workload that has both. */
const ratios = (c, config) => c.workloads.flatMap((w) => {
  const axe = c.get(w, 'common', 'axe-core');
  const glance = c.get(w, config, 'glance');
  return axe === undefined || glance === undefined ? [] : [ratio(axe, glance)];
});

function rangeOf(c, config) {
  const xs = ratios(c, config);
  if (xs.length === 0) throw new Error(`no workload has axe-core under common and glance under ${config}`);
  const lo = Math.min(...xs).toFixed(1);
  const hi = Math.max(...xs).toFixed(1);
  return { range: lo === hi ? `${lo}×` : `${lo}–${hi}×`, pages: xs.length };
}

/** The speed-up range over the pages measured, records in: exact mode (`common`) is the README's
 * headline; the site's stat cards read both modes through here, so they state the same range. */
export const speedRange = (records, config) => rangeOf(cells(records), config);

const shield = (s) => encodeURIComponent(s.replace(/-/g, '--').replace(/_/g, '__'));

function summary(c, rs) {
  const x = (axe, r) => `${ratio(axe, r).toFixed(2)}×`;
  const table = rs.map(({ w, axe, glance, fast }) =>
    `| ${w} | ${glance.elements} | ${ms(axe.run_ms.median)} | ${ms(glance.run_ms.median)} | ${x(axe, glance)} | ${fast ? ms(fast.run_ms.median) : '—'} | ${fast ? x(axe, fast) : '—'} |`);
  return [
    '<picture>',
    '  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-whole-dark.svg">',
    '  <img src="assets/bench-whole.svg" alt="Whole axe.run time per page and configuration, glance against axe-core 4.14.1">',
    '</picture>',
    '',
    '`axe.run` time in milliseconds under `common`, the rules both engines implement: median of 5',
    'after a warm-up, a fresh page per sample. Exact mode is the one compared with axe-core and the',
    'headline. Fast mode (`{ fast: true }`, [docs/COMPAT-FAST.md](docs/COMPAT-FAST.md)) may report',
    'findings as incomplete instead, so it is its own column. Every configuration is in',
    '[bench/results/whole.md](bench/results/whole.md).',
    '',
    `${c.machine}; glance ${c.versions.glance}, axe-core ${c.versions['axe-core']}.`,
    '',
    '| page | elements | axe-core | glance | speed-up | glance fast mode | fast speed-up |',
    '|---|---:|---:|---:|---:|---:|---:|',
    ...table,
  ].join('\n');
}

/** The README blocks by marker name. */
export function readmeBlocks(c) {
  const rs = rows(c);
  const r = rangeOf(c, 'common').range;
  const pages = `${rs.length} recorded page${rs.length === 1 ? '' : 's'}`;
  return {
    badge: `[![axe.run speed](https://img.shields.io/badge/axe.run-${shield(`${r} faster than axe-core`)}-5b21b6.svg?style=flat-square)](#benchmarks)`,
    summary: summary(c, rs),
    'speed-glance': `\`axe.run\` ${r} faster under the same rules, exact mode ([Benchmarks](#benchmarks))`,
    'speed-axe': 'the baseline',
    claim: `- **The speed numbers are from ${pages} on one machine,** replayed from recordings with the\n  network blocked (${c.machine}). Other pages, machines and browsers will differ.`,
    faq: `On the ${pages} measured, glance's \`axe.run\` ran ${r} faster than axe-core's under the rules both implement, in exact mode. See [Benchmarks](#benchmarks).`,
  };
}

/** `text` with each `bench-<name>` block replaced by `blocks[name]`: between the marker lines,
 * or between the markers inside one line (a table cell). */
export function fill(text, blocks, generator, file) {
  let out = text;
  for (const [name, body] of Object.entries(blocks)) {
    const begin = `<!-- bench-${name}:begin (${generator}) -->`;
    const end = `<!-- bench-${name}:end -->`;
    const i = out.indexOf(begin);
    const j = out.indexOf(end);
    if (i < 0 || j < i) throw new Error(`${file}: markers missing: bench-${name}`);
    const inline = !out.slice(i, j).includes('\n');
    out = `${out.slice(0, i + begin.length)}${inline ? body : `\n${body}\n`}${out.slice(j)}`;
  }
  return out;
}
