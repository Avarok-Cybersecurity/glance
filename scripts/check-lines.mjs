// File-length guard: every tracked source and doc file has at most 250 lines.
//   node scripts/check-lines.mjs            check tracked files
//   node scripts/check-lines.mjs <file>...  check the named files
//   node scripts/check-lines.mjs --self-test  negative control: a 251-line file must fail
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { extname, join } from 'node:path';

export const LIMIT = 250;
const CHECKED = new Set(['.rs', '.ts', '.mjs', '.js', '.cjs', '.md', '.json', '.toml', '.yml', '.yaml', '.sh', '.html', '.css']);
const SKIPPED = [/^assets\//, /^bench\/phase0\/results\//, /(^|\/)package-lock\.json$/, /(^|\/)Cargo\.lock$/];

const lines = (text) => (text.length === 0 ? 0 : text.split('\n').length - (text.endsWith('\n') ? 1 : 0));

export function tooLong(files) {
  return files
    .filter((f) => CHECKED.has(extname(f)) && !SKIPPED.some((re) => re.test(f)))
    .map((f) => [f, lines(readFileSync(f, 'utf8'))])
    .filter(([, n]) => n > LIMIT);
}

function selfTest() {
  const dir = mkdtempSync(join(tmpdir(), 'check-lines-'));
  try {
    const over = join(dir, 'over.rs');
    const at = join(dir, 'at.md');
    writeFileSync(over, 'x\n'.repeat(LIMIT + 1));
    writeFileSync(at, 'x\n'.repeat(LIMIT));
    const flagged = tooLong([over, at]).map(([f]) => f);
    if (flagged.length !== 1 || flagged[0] !== over) {
      console.error(`check-lines self-test FAILED: flagged ${JSON.stringify(flagged)}`);
      process.exit(1);
    }
    console.log('check-lines self-test: a 251-line file fails, a 250-line file passes');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

const args = process.argv.slice(2);
if (args.includes('--self-test')) {
  selfTest();
} else {
  const files = args.length > 0 ? args : execFileSync('git', ['ls-files'], { encoding: 'utf8' }).split('\n').filter(Boolean);
  const bad = tooLong(files);
  for (const [f, n] of bad) console.error(`${f}: ${n} lines (limit ${LIMIT})`);
  if (bad.length > 0) process.exit(1);
  console.log(`check-lines: ${files.length} files within ${LIMIT} lines`);
}
