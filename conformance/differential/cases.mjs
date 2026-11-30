// Loads conformance/cases/<rule>/<name>.html, each with an optional <name>.json sidecar
// { configure?, context?, options?, rules?, frames?, noEngine?, type? } used in the per-rule
// modes (`type`: the case document's media type, for XML and XHTML documents).
// `rules` names the rules a directory that is not a rule id (frames/) runs; `frames` maps URLs
// to the HTML served for them, so a case can hold same-origin and cross-origin frames, and
// `noEngine` lists frame URLs left without the engine. conformance/cases/facts/ is
// not a rule: it holds pages recorded for the core's facts tests (crates/glance-a11y/tests/
// facts_recorded.rs, browser-free), so its pages run in the default mode only (run.mjs), where
// every rule glance implements reports on them, selectors included. `--rule facts` selects them.
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

export const FACTS = 'facts';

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
