// Tarball guard: the npm package holds exactly package.json, README.md and every path in
// package.json `files` (each one a file, so a missing build output is caught; npm skips it silently).
//   node scripts/check-pack.mjs              run `npm pack --dry-run --json` and compare
//   node scripts/check-pack.mjs --self-test  negative control: a missing and a stray file must fail
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

// npm adds these whatever `files` says.
const ALWAYS = ['package.json', 'README.md'];

/** The files the tarball must hold, from the manifest's `files` (exact paths only). */
export function intended(pkg) {
  if (!Array.isArray(pkg.files) || pkg.files.length === 0) throw new Error('package.json: files must list every packed path');
  const dirs = pkg.files.filter((f) => f.endsWith('/') || f.includes('*'));
  if (dirs.length > 0) throw new Error(`package.json files: name each file, not ${dirs.join(', ')}`);
  return [...new Set([...ALWAYS, ...pkg.files])].sort();
}

/** Every difference between the intended and the packed file lists. */
export function problems(want, got) {
  const missing = want.filter((f) => !got.includes(f)).map((f) => `missing from the tarball: ${f}`);
  const extra = got.filter((f) => !want.includes(f)).map((f) => `not intended but packed: ${f}`);
  return [...missing, ...extra];
}

function selfTest() {
  const want = intended({ files: ['dist/a.js', 'LICENSE-MIT'] });
  const found = problems(want, ['LICENSE-MIT', 'README.md', 'package.json', 'dist/stray.map']);
  const ok = found.length === 2 && found[0].endsWith('dist/a.js') && found[1].endsWith('dist/stray.map')
    && problems(want, [...want]).length === 0;
  let rejectsDirs = false;
  try { intended({ files: ['dist/'] }); } catch { rejectsDirs = true; }
  if (!ok || !rejectsDirs) {
    console.error(`check-pack self-test FAILED: ${JSON.stringify(found)}, rejects directories: ${rejectsDirs}`);
    process.exit(1);
  }
  console.log('check-pack self-test: a missing file, a stray file and a directory entry all fail');
}

if (process.argv.includes('--self-test')) {
  selfTest();
} else {
  const root = resolve(import.meta.dirname, '..');
  const want = intended(JSON.parse(readFileSync(resolve(root, 'package.json'), 'utf8')));
  const [pack] = JSON.parse(execFileSync('npm', ['pack', '--dry-run', '--json', '--ignore-scripts'], { cwd: root, encoding: 'utf8' }));
  const got = pack.files.map((f) => f.path).sort();
  const bad = problems(want, got);
  for (const p of bad) console.error(`check-pack: ${p}`);
  if (bad.length > 0) process.exit(1);
  console.log(`check-pack: ${pack.name}@${pack.version} packs exactly ${got.length} files:\n  ${got.join('\n  ')}`);
}
