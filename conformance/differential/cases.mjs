// Loads conformance/cases/<rule>/<name>.html, each with an optional <name>.json sidecar
// { configure?, context?, options? } used in the per-rule mode.
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

export function loadCases(dir, onlyRules) {
  const out = [];
  for (const rule of readdirSync(dir).sort()) {
    if (onlyRules.length > 0 && !onlyRules.includes(rule)) continue;
    for (const f of readdirSync(join(dir, rule)).filter((x) => x.endsWith('.html')).sort()) {
      const name = f.slice(0, -5);
      const side = join(dir, rule, `${name}.json`);
      const extra = existsSync(side) ? JSON.parse(readFileSync(side, 'utf8')) : {};
      out.push({ rule, name, html: readFileSync(join(dir, rule, f), 'utf8'), ...extra });
    }
  }
  if (out.length === 0) throw new Error(`differential: no cases for ${onlyRules.join(', ') || 'any rule'}`);
  return out;
}
