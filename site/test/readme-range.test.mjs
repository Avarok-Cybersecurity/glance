// The repository's own data: the site's speed-up cards and the README state the same ranges. The
// exact card against the README's `bench-speed-glance` line, the fast card against the fast
// speed-up column of the README's benchmark table, both derived the way build.mjs derives them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { parse as parseToml } from 'smol-toml';
import { validateRefresh } from '../lib/config.mjs';
import { benchFiles, deriveStat, statModules, wholeInputs } from '../lib/bench.mjs';

const root = join(import.meta.dirname, '..', '..');
const read = (f) => readFileSync(join(root, f), 'utf8');
const refresh = validateRefresh(parseToml(read('refresh.toml')));
const data = Object.fromEntries(benchFiles(refresh).map((f) => [f, read(f)]));
for (const f of wholeInputs(refresh, data)) data[f] = read(f);
const modules = Object.fromEntries(await Promise.all(statModules(refresh).map(async (m) => [m, await import(pathToFileURL(join(root, m)).href)])));
const card = (ours) => {
  const i = refresh.stats.findIndex((s) => s.range?.ours === ours);
  assert.ok(i >= 0, `refresh.toml has a range card under ${ours}`);
  return deriveStat(refresh.stats[i], data, `refresh.toml stats[${i}]`, modules).value;
};
const readme = read('README.md');
const span = (xs) => {
  const lo = Math.min(...xs).toFixed(1);
  const hi = Math.max(...xs).toFixed(1);
  return lo === hi ? `${lo}×` : `${lo}–${hi}×`;
};

test("the exact-mode card states the README's range", () => {
  const stated = /<!-- bench-speed-glance:begin [^>]*-->`axe\.run` (\S+×) faster/.exec(readme);
  assert.ok(stated, 'README.md has the bench-speed-glance line');
  assert.equal(card('common'), stated[1]);
});

test("the fast-mode card states the range of the README table's fast speed-up column", () => {
  const rows = [...readme.matchAll(/^\| [a-z0-9-]+ \| \d+ \| [\d.]+ \| [\d.]+ \| [\d.]+× \| [\d.]+ \| ([\d.]+)× \|$/gm)];
  assert.ok(rows.length > 0, 'README.md has a benchmark table with a fast-mode column');
  assert.equal(card('common-fast'), span(rows.map((m) => Number(m[1]))));
});
