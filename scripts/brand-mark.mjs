// Generates the glance mark: a lens of two circular arcs, a pupil, and a sweep arc around the
// pupil for the single pass over the page. Colours come from assets/palette.json (SSOT).
// Usage: node scripts/brand-mark.mjs   (writes assets/mark.svg and assets/mark-ondark.svg)
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const ASSETS = new URL('../assets/', import.meta.url);
const C = 32;
const LENS = { halfChord: 28, sagitta: 20, stroke: 5.5 };
const PUPIL = { r: 6 };
const SWEEP = { r: 12.5, from: 0, to: 270, stroke: 5 };

const f = (n) => Number(n.toFixed(2)).toString();
const polar = (r, deg) => {
  const a = (deg * Math.PI) / 180;
  return [C + r * Math.cos(a), C + r * Math.sin(a)];
};

function lensPath({ halfChord, sagitta }) {
  const r = (halfChord ** 2 + sagitta ** 2) / (2 * sagitta);
  const [x0, x1] = [C - halfChord, C + halfChord];
  return `M${f(x0)} ${C}A${f(r)} ${f(r)} 0 0 1 ${f(x1)} ${C}A${f(r)} ${f(r)} 0 0 1 ${f(x0)} ${C}Z`;
}

function sweepPath({ r, from, to }) {
  const [x0, y0] = polar(r, from);
  const [x1, y1] = polar(r, to);
  const large = to - from > 180 ? 1 : 0;
  return `M${f(x0)} ${f(y0)}A${r} ${r} 0 ${large} 1 ${f(x1)} ${f(y1)}`;
}

export function markBody({ lens, sweep }) {
  return [
    `<path d="${lensPath(LENS)}" fill="none" stroke="${lens}" stroke-width="${LENS.stroke}" stroke-linejoin="round"/>`,
    `<path d="${sweepPath(SWEEP)}" fill="none" stroke="${sweep}" stroke-width="${SWEEP.stroke}" stroke-linecap="round"/>`,
    `<circle cx="${C}" cy="${C}" r="${PUPIL.r}" fill="${lens}"/>`,
  ].join('\n  ');
}

export function loadPalette() {
  return JSON.parse(readFileSync(new URL('palette.json', ASSETS), 'utf8'));
}

function markSvg(colors, name) {
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64" role="img" aria-label="${name}">
  <title>${name}</title>
  ${markBody(colors)}
</svg>
`;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const p = loadPalette();
  writeFileSync(new URL('mark.svg', ASSETS), markSvg(p.mark.light, p.name));
  writeFileSync(new URL('mark-ondark.svg', ASSETS), markSvg(p.mark.dark, p.name));
  console.log('wrote assets/mark.svg, assets/mark-ondark.svg');
}
