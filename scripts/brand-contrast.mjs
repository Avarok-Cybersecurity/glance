// WCAG 2.x contrast check for every required pair in assets/palette.json, both themes.
// Exits 1 if any pair is below its minimum. Usage: node scripts/brand-contrast.mjs [palette.json]
import { readFileSync } from 'node:fs';

const path = process.argv[2] ?? new URL('../assets/palette.json', import.meta.url);
const palette = JSON.parse(readFileSync(path, 'utf8'));

const BODY = 7;
const TEXT = 4.5;
const LARGE = 3;

// [foreground, background, minimum, what the pair is used for]
const PAIRS = [
  ['fg', 'bg', BODY, 'body text'],
  ['fg', 'panel', BODY, 'body text on panels and table heads'],
  ['fg', 'code', BODY, 'code text'],
  ['link', 'bg', TEXT, 'links'],
  ['link', 'panel', TEXT, 'links on panels'],
  ['muted', 'bg', TEXT, 'muted text'],
  ['muted', 'panel', TEXT, 'muted text on panels'],
  ['accent', 'bg', LARGE, 'accent (focus ring, note bar)'],
  ['g1', 'bg', LARGE, 'gradient stop 1'],
  ['g2', 'bg', LARGE, 'gradient stop 2'],
];
const MARK_PAIRS = [
  ['lens', LARGE, 'mark lens and pupil'],
  ['sweep', LARGE, 'mark sweep'],
];

function hexToRgb(hex) {
  const m = /^#([0-9a-f]{6})$/i.exec(hex);
  if (!m) throw new Error(`not a #rrggbb colour: ${hex}`);
  const n = parseInt(m[1], 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

function luminance(hex) {
  const [r, g, b] = hexToRgb(hex).map((v) => {
    const c = v / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a, b) {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

function need(obj, key, where) {
  if (typeof obj?.[key] !== 'string') throw new Error(`missing ${where}.${key}`);
  return obj[key];
}

let failures = 0;
const row = (theme, fgName, fg, bgName, bg, min, use) => {
  const ratio = contrast(fg, bg);
  const ok = ratio >= min;
  if (!ok) failures++;
  console.log(
    `${ok ? 'PASS' : 'FAIL'}  ${theme.padEnd(5)}  ${`${fgName} ${fg}`.padEnd(21)} on ${`${bgName} ${bg}`.padEnd(15)}` +
      `  ${ratio.toFixed(2).padStart(5)}:1  (min ${min}:1, ${use})`,
  );
};

for (const theme of ['light', 'dark']) {
  const t = palette[theme];
  for (const [f, b, min, use] of PAIRS) {
    row(theme, f, need(t, f, theme), b, need(t, b, theme), min, use);
  }
  const bg = need(t, 'bg', theme);
  for (const [k, min, use] of MARK_PAIRS) {
    row(theme, `mark.${k}`, need(palette.mark?.[theme], k, `mark.${theme}`), 'bg', bg, min, use);
  }
  const tc = need(palette.themeColor, theme, 'themeColor');
  if (tc.toLowerCase() !== bg.toLowerCase()) {
    failures++;
    console.log(`FAIL  ${theme.padEnd(5)}  themeColor ${tc} differs from bg ${bg}`);
  }
}

console.log(failures ? `\n${failures} pair(s) below minimum` : '\nall pairs meet their minimum');
process.exit(failures ? 1 : 0);
