// Parses one ACT rule file (_rules/<name>-<id>.md of act-rules.github.io) into its test cases:
// each "#### <Passed|Failed|Inapplicable> Example <n>" heading and the first fenced code block
// under it. Pure: the caller reads the file (fetch.mjs).

const HEADING = /^#### (Passed|Failed|Inapplicable) Example (\d+)\s*$/;
const FENCE = /^```(\w*)\s*$/;

function frontMatter(text, file) {
  const m = /^---\n([\s\S]*?)\n---\n/.exec(text);
  const field = (k) => (m === null ? undefined : new RegExp(`^${k}:\\s*(.+)$`, 'm').exec(m[1])?.[1].trim());
  const id = field('id');
  if (id === undefined) throw new Error(`${file}: no front-matter id`);
  const name = field('name');
  if (name === undefined) throw new Error(`${file}: no front-matter name`);
  return { id, name };
}

/** { id, name, cases: [{ expected, n, lang, code }] } in file order. */
export function parseRule(text, file) {
  const { id, name } = frontMatter(text, file);
  const lines = text.split('\n');
  const cases = [];
  for (let i = 0; i < lines.length; i++) {
    const h = HEADING.exec(lines[i]);
    if (h === null) continue;
    const label = `${h[1]} Example ${h[2]}`;
    let j = i + 1;
    while (j < lines.length && FENCE.exec(lines[j]) === null && !HEADING.test(lines[j])) j++;
    const open = j < lines.length ? FENCE.exec(lines[j]) : null;
    if (open === null) throw new Error(`${file}: ${label} has no code block`);
    let k = j + 1;
    while (k < lines.length && lines[k].trimEnd() !== '```') k++;
    if (k === lines.length) throw new Error(`${file}: ${label} has an unclosed code block`);
    cases.push({ expected: h[1].toLowerCase(), n: Number(h[2]), lang: open[1], code: lines.slice(j + 1, k).join('\n') });
    i = k;
  }
  return { id, name, cases };
}
