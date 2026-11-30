// I/O for the ACT runner: downloads act-rules.github.io at the commit in source.json into the
// directory named by ACT_CACHE_DIR (required; outside the repository, so the download is never
// committed, linted or picked up by a test runner), once per commit, and reads its rule files.
// The test cases are fetched at job time and never committed (docs/design/04-proof.md 4.1).
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const HERE = import.meta.dirname;
const REPO = resolve(HERE, '..', '..');
export const SOURCE = JSON.parse(readFileSync(join(HERE, 'source.json'), 'utf8'));

function cacheDir() {
  const dir = process.env.ACT_CACHE_DIR;
  if (dir === undefined || dir === '') throw new Error('act: set ACT_CACHE_DIR to a directory outside the repository');
  const abs = resolve(dir);
  if (abs === REPO || abs.startsWith(`${REPO}/`)) throw new Error(`act: ACT_CACHE_DIR ${abs} is inside the repository`);
  return abs;
}

/** The extracted repository root for the pinned commit, downloading it if not cached. */
export async function checkout() {
  const { repo, commit } = SOURCE;
  if (!/^[0-9a-f]{40}$/.test(commit)) throw new Error(`act: source.json commit is not a full sha: ${commit}`);
  const dir = join(cacheDir(), commit);
  const done = join(dir, '.complete');
  if (existsSync(done)) return root(dir);
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  const url = `https://codeload.github.com/${repo}/tar.gz/${commit}`;
  const res = await fetch(url);
  if (!res.ok) throw new Error(`act: GET ${url}: ${res.status} ${res.statusText}`);
  const tgz = join(dir, 'src.tgz');
  writeFileSync(tgz, Buffer.from(await res.arrayBuffer()));
  execFileSync('tar', ['xzf', tgz, '-C', dir]);
  rmSync(tgz);
  writeFileSync(done, `${url}\n`);
  return root(dir);
}

function root(dir) {
  const tops = readdirSync(dir).filter((d) => d.endsWith(SOURCE.commit));
  if (tops.length !== 1) throw new Error(`act: expected one extracted tree in ${dir}, found ${tops.length}`);
  return join(dir, tops[0]);
}

/** [{ file, text }] for every rule file of the checkout, sorted by file name. */
export function ruleFiles(repoRoot) {
  const dir = join(repoRoot, '_rules');
  return readdirSync(dir)
    .filter((f) => f.endsWith('.md'))
    .sort()
    .map((file) => ({ file, text: readFileSync(join(dir, file), 'utf8') }));
}

/** The bytes of a file under the checkout's test-assets/, or null when it is absent, is a
 * directory, or the path escapes test-assets/. */
export function testAsset(repoRoot, pathname) {
  const base = resolve(repoRoot, 'test-assets');
  const abs = resolve(base, `.${decodeURIComponent(pathname.slice('/test-assets'.length))}`);
  if (!abs.startsWith(`${base}/`) || !existsSync(abs) || !statSync(abs).isFile()) return null;
  return readFileSync(abs);
}
