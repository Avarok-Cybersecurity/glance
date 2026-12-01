// The whole-run charts and table, drawn from JSONL records (bench/whole/run.mjs). Pure: records
// and palette in, strings out. One panel per workload, each on its own linear scale (the pages
// differ by two orders of magnitude); per configuration one bar per engine, its run time solid
// and its inject time a lighter segment after it. Only valid lines count (load at most the
// harness's limit), and of those the last one per (workload, configuration, engine).

export const WORKLOAD_ORDER = ['wiki-ww2', 'whatwg-parsing', 'mdn-elements', 'app-small', 'stress'];
export const CONFIG_ORDER = ['common', 'common-fast', 'citadel-tags', 'default', 'full'];
/** Fast mode is glance's alone: its speed-up is against axe-core under the same rules, `common`. */
const REFERENCE = { 'common-fast': 'common' };
const SVG_LABEL = { 'common-fast': 'common, fast mode' };
const TABLE_LABEL = { 'common-fast': 'common-fast (glance fast mode)' };
const ENGINE_ORDER = ['glance', 'axe-core'];

export function cells(records) {
  const valid = records.filter((r) => r.valid === true);
  if (valid.length === 0) throw new Error('no valid benchmark lines');
  const machines = new Set(valid.map((r) => `${r.machine}, Chromium ${r.chromium}, Node ${r.node}`));
  if (machines.size !== 1) throw new Error(`results mix machines: ${[...machines].join('; ')}`);
  const latest = new Map();
  for (const r of valid) latest.set(`${r.workload}|${r.config}|${r.engine}`, r);
  const get = (w, c, e) => latest.get(`${w}|${c}|${e}`);
  const workloads = WORKLOAD_ORDER.filter((w) => valid.some((r) => r.workload === w));
  const configs = CONFIG_ORDER.filter((cfg) => valid.some((r) => r.config === cfg));
  return { machine: [...machines][0], versions: valid[valid.length - 1].versions, workloads, configs, get };
}

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
export const ms = (v) => (v >= 100 ? v.toFixed(0) : v.toFixed(1));
const W = 960, PAD = 24, LABEL_W = 110, BAR = 13, GAP = 2, GROUP_GAP = 10, PANEL_HEAD = 30, PANEL_GAP = 22, TOP = 92;

export function svg(c, theme) {
  const colors = { glance: theme.g1, 'axe-core': theme.g2 };
  const groupH = ENGINE_ORDER.length * (BAR + GAP) - GAP;
  const panelH = PANEL_HEAD + c.configs.length * groupH + (c.configs.length - 1) * GROUP_GAP;
  const height = TOP + c.workloads.length * (panelH + PANEL_GAP) + 30;
  const title = 'Whole axe.run, milliseconds (lower is better)';
  const out = [`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${height}" width="${W}" height="${height}" role="img" aria-label="${esc(title)}" font-family="ui-sans-serif, -apple-system, 'Segoe UI', Helvetica, Arial, sans-serif">`,
    `<title>${esc(title)}</title>`, `<rect width="${W}" height="${height}" rx="12" fill="${theme.bg}"/>`,
    `<text x="${PAD}" y="34" font-size="18" font-weight="600" fill="${theme.fg}">${esc(title)}</text>`,
    `<text x="${PAD}" y="56" font-size="13" fill="${theme.muted}">${esc(`Solid: run (performance.now() around axe.run). Light: inject (page.evaluate of the source). glance ${c.versions.glance} vs axe-core ${c.versions['axe-core']}, same Chromium.`)}</text>`];
  let lx = PAD;
  for (const e of ENGINE_ORDER) {
    out.push(`<rect x="${lx}" y="68" width="12" height="12" rx="3" fill="${colors[e]}"/>`, `<text x="${lx + 18}" y="79" font-size="13" fill="${theme.fg}">${esc(e)}</text>`);
    lx += 100;
  }
  c.workloads.forEach((w, p) => {
    const y0 = TOP + p * (panelH + PANEL_GAP);
    const cellsHere = c.configs.flatMap((cfg) => ENGINE_ORDER.map((e) => c.get(w, cfg, e))).filter(Boolean);
    const max = Math.max(...cellsHere.map((r) => r.end_to_end_ms.median));
    const elements = cellsHere[0]?.elements;
    out.push(`<text x="${PAD}" y="${y0 + 18}" font-size="14" font-weight="600" fill="${theme.fg}">${esc(`${w} (${elements} elements)`)}</text>`);
    const barX = PAD + LABEL_W, barW = W - barX - PAD - 150;
    out.push(`<line x1="${barX}" y1="${y0 + PANEL_HEAD - 4}" x2="${barX}" y2="${y0 + panelH}" stroke="${theme.line}" stroke-width="1"/>`);
    c.configs.forEach((cfg, g) => {
      const gy = y0 + PANEL_HEAD + g * (groupH + GROUP_GAP);
      out.push(`<text x="${PAD}" y="${gy + groupH / 2 + 4}" font-size="12" fill="${theme.muted}">${esc(SVG_LABEL[cfg] ?? cfg)}</text>`);
      ENGINE_ORDER.forEach((e, i) => {
        const r = c.get(w, cfg, e);
        if (r === undefined) return;
        const y = gy + i * (BAR + GAP);
        const runW = Math.max(1, (r.run_ms.median / max) * barW);
        const injW = Math.max(1, (r.inject_ms.median / max) * barW);
        const label = `${e}, ${cfg}: run ${ms(r.run_ms.median)} + inject ${ms(r.inject_ms.median)} ms, ${r.rules} rules`;
        out.push(`<rect x="${barX}" y="${y}" width="${runW.toFixed(1)}" height="${BAR}" fill="${colors[e]}"><title>${esc(label)}</title></rect>`,
          `<rect x="${(barX + runW).toFixed(1)}" y="${y}" width="${injW.toFixed(1)}" height="${BAR}" fill="${colors[e]}" fill-opacity="0.4"/>`,
          `<text x="${(barX + runW + injW + 6).toFixed(1)}" y="${y + BAR - 2}" font-size="11" fill="${theme.fg}">${esc(`${ms(r.run_ms.median)} + ${ms(r.inject_ms.median)} ms · ${r.rules} rules`)}</text>`);
      });
    });
  });
  out.push(`<text x="${PAD}" y="${height - 14}" font-size="12" fill="${theme.muted}">${esc(`${c.machine}. Median of 5 after a warm-up, fresh page per sample. Only common runs the same rules under both engines. Regenerate: node scripts/bench-charts.mjs`)}</text>`, '</svg>');
  return `${out.join('\n')}\n`;
}

export function table(c) {
  const rows = ['| workload | configuration | engine | rules | run ms | inject ms | end-to-end ms | run speed-up | counts match | load (max) |', '|---|---|---|---:|---:|---:|---:|---:|---|---:|'];
  const same = (a, b) => a.rules === b.rules && ['violations', 'passes', 'incomplete'].every((k) => a.nodes[k] === b.nodes[k]);
  for (const w of c.workloads) for (const cfg of c.configs) for (const e of ENGINE_ORDER) {
    const r = c.get(w, cfg, e);
    if (r === undefined) continue;
    const ref = c.get(w, REFERENCE[cfg] ?? cfg, 'axe-core');
    const mine = e === 'glance' && ref !== undefined;
    const up = mine ? `${(ref.run_ms.median / r.run_ms.median).toFixed(2)}×` : '';
    const match = mine ? (same(r, ref) ? 'yes' : 'no') : '';
    rows.push(`| ${w} | ${TABLE_LABEL[cfg] ?? cfg} | ${e} | ${r.rules} | ${ms(r.run_ms.median)} | ${ms(r.inject_ms.median)} | ${ms(r.end_to_end_ms.median)} | ${up} | ${match} | ${r.load1.max} |`);
  }
  return rows.join('\n');
}
