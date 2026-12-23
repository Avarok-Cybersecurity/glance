// Reduces lhci's lhr-*.json files to one row per run: category scores and the performance metrics.
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
const dir = process.argv[2];
const rows = readdirSync(dir).filter((f) => /^lhr-.*\.json$/.test(f)).map((f) => {
  const l = JSON.parse(readFileSync(join(dir, f), 'utf8'));
  const a = l.audits, m = a.metrics.details.items[0], num = (id) => a[id].numericValue;
  return {
    url: l.requestedUrl, fetchTime: l.fetchTime, chrome: l.environment.hostUserAgent,
    benchmarkIndex: l.environment.benchmarkIndex, runtimeError: l.runtimeError?.code ?? null,
    scores: Object.fromEntries(Object.entries(l.categories).map(([k, c]) => [k, c.score])),
    fcp: num('first-contentful-paint'), lcp: num('largest-contentful-paint'), tbt: num('total-blocking-time'),
    si: num('speed-index'), cls: num('cumulative-layout-shift'), ttfb: num('server-response-time'),
    observedFcp: m.observedFirstContentfulPaint, observedLcp: m.observedLargestContentfulPaint,
  };
});
rows.sort((x, y) => x.fetchTime.localeCompare(y.fetchTime));
process.stdout.write(JSON.stringify(rows));
