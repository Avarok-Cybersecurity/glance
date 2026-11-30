// The generated fast-mode text: the disclaimer README.md and docs/spec/options-run.md carry, the
// "Fast mode" section of docs/COMPAT.md and the per-rule table of docs/COMPAT-FAST.md. Pure:
// conformance/fast/trades.json (the only list of trades) and agreement.json (what
// conformance/fast/run.mjs measured) in, Markdown out.

const pct = (n, d) => (d === 0 ? '—' : `${Math.floor((1000 * n) / d) / 10}%`);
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
  if (trades.length === 0) return 'Trades: none.';
  const rows = trades.map((t) => `| \`${t.id}\` | ${t.rules.map((r) => `\`${r}\``).join(', ')} | ${t.gives} |`);
  return ['| Trade | Rules | What it gives up |', '|---|---|---|', ...rows].join('\n');
}

const below = (rules) => Object.entries(rules).filter(([, t]) => t.identical < t.runs);

/** The COMPAT.md section body: disclaimer, trades and the rules on which fast mode differs. */
export function compatSection(trades, agreement) {
  const rules = Object.entries(agreement.rules);
  const differ = below(agreement.rules);
  const summary = differ.length === 0
    ? `Fast and exact results are identical for every rule on every run: ${plural(rules.length, 'rule')}, ${plural(agreement.runs, 'run')}.`
    : ['Rules whose fast results differ from exact on some runs:', '',
      '| Rule | Runs | Identical results | Same nodes in every group |', '|---|---|---|---|',
      ...differ.map(([id, t]) => `| \`${id}\` | ${t.runs} | ${pct(t.identical, t.runs)} | ${pct(t.sameNodes, t.runs)} |`)].join('\n');
  return [
    disclaimer(trades, 'the table below'),
    '',
    `\`npm run -s fast-subset\` (conformance/fast/run.mjs) runs every differential case in each mode`,
    `(${agreement.modes.join(', ')}) under exact and fast mode and fails on any violation only fast`,
    'mode reports, and on any difference on a rule no trade lists. Trades are listed in',
    'conformance/fast/trades.json; per-rule agreement is in [COMPAT-FAST.md](COMPAT-FAST.md).',
    '',
    tradesTable(trades),
    '',
    summary,
  ].join('\n');
}

/** docs/COMPAT-FAST.md: every rule's agreement between fast and exact mode. */
export function agreementPage(agreement, banner) {
  const rows = Object.entries(agreement.rules).map(([id, t]) =>
    `| \`${id}\` | ${t.runs} | ${pct(t.identical, t.runs)} | ${pct(t.sameNodes, t.runs)} |`);
  return [
    '# Fast mode agreement',
    '',
    `<!-- ${banner} -->`,
    `How often glance's fast mode gives the same result as exact mode, per rule, over every`,
    `differential case in each mode (${agreement.modes.join(', ')}; ${plural(agreement.runs, 'run')}). "Identical results": the rule's`,
    'entries in every group agree field by field, human-readable text aside. "Same nodes": every',
    'group holds the same node targets. What fast mode may do: [COMPAT.md](COMPAT.md#fast-mode).',
    '',
    '| Rule | Runs | Identical results | Same nodes in every group |',
    '|---|---|---|---|',
    ...rows,
    '',
  ].join('\n');
}
