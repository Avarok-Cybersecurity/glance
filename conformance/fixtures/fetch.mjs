// I/O for the fixture runner: downloads the reference at the tag in source.json into the
// directory named by FIXTURES_DIR (required, outside the repository), checks the tarball's
// commit id against source.json, extracts only the test/ subtree, and lists fixture pairs. The
// tree is MPL-2.0: it is never committed, never uploaded, and removed by `discard`. Nothing
// here prints file contents.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync } from 'node:fs';
import { join, relative, resolve } from 'node:path';
import { gunzipSync } from 'node:zlib';

const HERE = import.meta.dirname;
const REPO = resolve(HERE, '..', '..');
export const SOURCE = JSON.parse(readFileSync(join(HERE, 'source.json'), 'utf8'));

/** FIXTURES_DIR, refused when unset or inside the repository. */
export function workDir() {
  const dir = process.env.FIXTURES_DIR;
  if (dir === undefined || dir === '') throw new Error('fixtures: set FIXTURES_DIR to a directory outside the repository');
  const abs = resolve(dir);
  if (abs === REPO || abs.startsWith(`${REPO}/`)) throw new Error(`fixtures: FIXTURES_DIR ${abs} is inside the repository`);
  return abs;
}

/** Downloads and extracts the pinned tree; returns the extracted repository root. */
export async function checkout(dir) {
  const { repo, tag, commit, subtree } = SOURCE;
  const url = `https://codeload.github.com/${repo}/tar.gz/refs/tags/${tag}`;
  const res = await fetch(url);
  if (!res.ok) throw new Error(`fixtures: GET ${url}: ${res.status} ${res.statusText}`);
  const tar = gunzipSync(Buffer.from(await res.arrayBuffer()));
  // git archive's global pax header (the first two 512-byte blocks) carries the commit id;
  // git reads only that, so it is given only that (the whole tarball breaks its pipe).
  const id = execFileSync('git', ['get-tar-commit-id'], { input: tar.subarray(0, 1024), encoding: 'utf8' }).trim();
  if (id !== commit) throw new Error(`fixtures: ${tag} is commit ${id}, source.json pins ${commit}`);
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  const top = `axe-core-${tag.replace(/^v/, '')}`;
  execFileSync('tar', ['xf', '-', '-C', dir, `${top}/${subtree}`], { input: tar });
  const root = join(dir, top);
  if (!existsSync(join(root, subtree))) throw new Error(`fixtures: ${top}/${subtree} missing from the tarball`);
  return root;
}

/** Removes the fetched tree. */
export function discard(dir) {
  rmSync(dir, { recursive: true, force: true });
}

/** Every X.json beside an X.html under test/integration/rules/, as { relDir, name, json, html }
 * paths (§1: discovered by globbing, not one pair per folder). Sorted by path. */
export function fixturePairs(root) {
  const base = join(root, 'test', 'integration', 'rules');
  const out = [];
  const walk = (dir) => {
    for (const e of readdirSync(dir).sort()) {
      const p = join(dir, e);
      if (statSync(p).isDirectory()) walk(p);
      else if (e.endsWith('.json') && existsSync(p.replace(/\.json$/, '.html'))) {
        out.push({ relDir: relative(root, dir), name: e.slice(0, -5), json: p, html: p.replace(/\.json$/, '.html') });
      }
    }
  };
  walk(base);
  return out;
}

/** The bytes of a file under the fetched root, or null (absent, a directory, or escaping). */
export function servedFile(root, pathname) {
  const abs = resolve(root, `.${decodeURIComponent(pathname)}`);
  if (!abs.startsWith(`${root}/`) || !existsSync(abs) || !statSync(abs).isFile()) return null;
  return readFileSync(abs);
}
