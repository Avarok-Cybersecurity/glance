// Generates assets/og-image.svg (1200x630) from the mark geometry and the dark palette.
// Usage: node scripts/brand-og.mjs && rsvg-convert -w 1200 -h 630 assets/og-image.svg -o assets/og-image.png
import { writeFileSync } from 'node:fs';
import { loadPalette, markBody } from './brand-mark.mjs';

const CLAIM = 'A drop-in replacement for axe-core 4.14.1';
const WHAT = [
  'Accessibility-rule engine in Rust, compiled to WebAssembly',
  'Reads DOM, styles and layout in one pass; rules run on a flat snapshot',
];
const FOOTER = 'MIT OR Apache-2.0 · github.com/Avarok-Cybersecurity/glance';

const p = loadPalette();
const d = p.dark;
const title = `${p.name}: ${CLAIM.charAt(0).toLowerCase()}${CLAIM.slice(1)}`;

const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 630" width="1200" height="630" role="img" aria-label="${title}">
  <title>${title}</title>
  <rect width="1200" height="630" fill="${d.bg}"/>
  <svg x="80" y="96" width="176" height="176" viewBox="0 0 64 64">
  ${markBody(p.mark.dark)}
  </svg>
  <g font-family="ui-sans-serif, -apple-system, 'Segoe UI', Helvetica, Arial, sans-serif">
    <text x="296" y="215" font-size="108" font-weight="700" fill="${d.fg}">${p.name}</text>
    <text x="80" y="362" font-size="44" font-weight="600" fill="${d.fg}">${CLAIM}</text>
    <text x="80" y="420" font-size="30" fill="${d.muted}">${WHAT[0]}</text>
    <text x="80" y="470" font-size="30" fill="${d.muted}">${WHAT[1]}</text>
    <text x="80" y="560" font-size="24" fill="${d.muted}">${FOOTER}</text>
  </g>
</svg>
`;

writeFileSync(new URL('../assets/og-image.svg', import.meta.url), svg);
console.log('wrote assets/og-image.svg');
