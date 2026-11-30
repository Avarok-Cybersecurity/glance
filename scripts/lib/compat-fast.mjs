// The generated fast-mode text: the disclaimer README.md and docs/spec/options-run.md carry and the
// "Fast mode" section of docs/COMPAT.md. Pure: conformance/fast/trades.json (the only list of
// trades) in, Markdown out. No measured rate is committed: conformance/fast/run.mjs fails any
// rule that differs from exact mode unless a trade lists it, so the trades say where fast mode
// differs, and the run prints the measured rates in its log.

const plural = (n, word) => `${n} ${word}${n === 1 ? '' : 's'}`;

/** What fast mode may do, and the trades it makes now; `compat` links the COMPAT section. */
export function disclaimer(trades, compat) {
  const now = trades.length === 0
    ? 'It currently makes no trades, so its results are those of exact mode.'
    : `It currently makes ${plural(trades.length, 'trade')}, listed in ${compat}.`;
  return [
    'Fast mode (`axe.run(context, { fast: true })`, a glance option axe-core does not have) may',
    'trade exactness for speed: it may miss findings or report them as incomplete, and it never',
    'reports a violation that exact mode would not. Without `fast`, or with `fast: false`, a run',
    'is in exact mode, the one compared with axe-core 4.14.1.',
    now,
  ].join('\n');
}

/** The trades, as a table, or a sentence when there are none. */
export function tradesTable(trades) {
  if (trades.length === 0) return 'Trades: none. Every rule gives identical results in fast and exact mode.';
  const rows = trades.map((t) => `| \`${t.id}\` | ${t.rules.map((r) => `\`${r}\``).join(', ')} | ${t.gives} |`);
  return ['| Trade | Rules | What it gives up |', '|---|---|---|', ...rows].join('\n');
}

/** The COMPAT.md section body: disclaimer, how it is checked, and the trades. */
export function compatSection(trades) {
  return [
    disclaimer(trades, 'the table below'),
    '',
    '`npm run -s fast-subset` (conformance/fast/run.mjs, a CI job) runs every differential case in',
    'each mode under exact and fast mode. It fails on any violation only fast mode reports, and on',
    'any difference on a rule no trade lists, so a rule outside the table below gives identical',
    'results in both modes; its log prints how often each traded rule agrees. The trades are',
    'listed in conformance/fast/trades.json, from which this section is generated.',
    '',
    tradesTable(trades),
  ].join('\n');
}
