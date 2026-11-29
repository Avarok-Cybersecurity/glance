// Summarises axe performanceTimer logs: total audit, per-rule time split into gather /
// matches / checks, the remainder outside rules, and the top rules by time.
import { readFileSync } from 'node:fs';
import { PAGES } from './pages.mjs';

for (const { id } of PAGES) {
  const lines = readFileSync(`results/${id}.perftimer.log`, 'utf8').split('\n');
  const m = (re) => lines.map((l) => l.match(re)).filter(Boolean);
  const total = Number(m(/^Measure audit_start_to_end took ([\d.]+)ms/)[0][1]);
  const rules = new Map();
  for (const [, r, ms] of m(/^Measure rule_([a-z0-9-]+) took ([\d.]+)ms/)) rules.set(r, Number(ms));
  const sumKey = (re) => m(re).reduce((s, x) => s + Number(x[2]), 0);
  const gather = sumKey(/^Measure rule_([a-z0-9-]+)#gather took ([\d.]+)ms/);
  const matches = sumKey(/^Measure rule_([a-z0-9-]+)#matches took ([\d.]+)ms/);
  const checks = sumKey(/^Measure runchecks_([a-z0-9-]+) took ([\d.]+)ms/);
  const ruleSum = [...rules.values()].reduce((a, b) => a + b, 0);
  const top = [...rules].sort((a, b) => b[1] - a[1]).slice(0, 8)
    .map(([r, ms]) => `${r} ${ms.toFixed(0)}ms (${(100 * ms / total).toFixed(0)}%)`);
  const other = m(/^Measure (?!rule_|runchecks_|audit_start)(.+?) took ([\d.]+)ms/).map((x) => `${x[1]}=${Number(x[2]).toFixed(0)}`);
  console.log(JSON.stringify({ page: id, auditMs: +total.toFixed(0), rulesSumMs: +ruleSum.toFixed(0),
    outsideRulesMs: +(total - ruleSum).toFixed(0), gatherMs: +gather.toFixed(0), matchesMs: +matches.toFixed(0),
    checksMs: +checks.toFixed(0), top, other }));
}
