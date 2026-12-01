// Whether the act section of docs/COMPAT-ACT.md is checked, written or left alone. Some reference
// outcomes depend on layout (font metrics differ between Linux and macOS), so the section is only
// comparable on the platform that generated it. CI's Linux runner is canonical: the section
// records the platform it was generated on, the staleness check runs only there, and
// --write-compat elsewhere is refused unless forced (a forced section records its own platform,
// which the canonical check then reports stale). Pure: texts and the platform name in, a decision out.
import { CANONICAL_PLATFORM, compatSection, platformLine, withCompat } from './report.mjs';

export { CANONICAL_PLATFORM, platformLine };

const CONTEXT = 3;

/** The platform a COMPAT-ACT.md text records, or undefined when it records none. */
export function recordedPlatform(text) {
  return /Generated on `([a-z0-9]+)` \(canonical:/.exec(text)?.[1];
}

/** Longest-common-subsequence edit script of two line arrays: [' '|'-'|'+', line][]. */
function edits(a, b) {
  const n = a.length;
  const m = b.length;
  const lcs = Array.from({ length: n + 1 }, () => new Array(m + 1).fill(0));
  for (let i = n - 1; i >= 0; i--) for (let j = m - 1; j >= 0; j--) {
    lcs[i][j] = a[i] === b[j] ? lcs[i + 1][j + 1] + 1 : Math.max(lcs[i + 1][j], lcs[i][j + 1]);
  }
  const out = [];
  let i = 0;
  let j = 0;
  while (i < n || j < m) {
    if (i < n && j < m && a[i] === b[j]) {
      out.push([' ', a[i]]);
      i++;
      j++;
    } else if (i < n && (j === m || lcs[i + 1][j] >= lcs[i][j + 1])) {
      out.push(['-', a[i++]]);
    } else {
      out.push(['+', b[j++]]);
    }
  }
  return out;
}

/** A unified diff (3 lines of context) of `a` against `b`, as lines; [] when they are equal. */
export function unifiedDiff(a, b, fromName, toName) {
  if (a === b) return [];
  const script = edits(a.split('\n'), b.split('\n'));
  const changed = script.map((e, k) => (e[0] !== ' ' ? k : -1)).filter((k) => k >= 0);
  const hunks = [];
  for (const k of changed) {
    const last = hunks[hunks.length - 1];
    if (last && k - last[1] <= 2 * CONTEXT) last[1] = k;
    else hunks.push([k, k]);
  }
  const out = [`--- ${fromName}`, `+++ ${toName}`];
  for (const [first, lastChange] of hunks) {
    const lo = Math.max(0, first - CONTEXT);
    const hi = Math.min(script.length - 1, lastChange + CONTEXT);
    const before = script.slice(0, lo);
    const aStart = before.filter((e) => e[0] !== '+').length + 1;
    const bStart = before.filter((e) => e[0] !== '-').length + 1;
    const body = script.slice(lo, hi + 1);
    const aLen = body.filter((e) => e[0] !== '+').length;
    const bLen = body.filter((e) => e[0] !== '-').length;
    out.push(`@@ -${aStart},${aLen} +${bStart},${bLen} @@`, ...body.map((e) => `${e[0]}${e[1]}`));
  }
  return out;
}

/**
 * text: the committed COMPAT-ACT.md; rows: this run's departures; platform: process.platform.
 * action: 'write' (next is the file to write), 'refuse', 'fresh', 'stale' (diff, next) or 'skip'.
 */
export function compatDecision({ text, rows, source, platform, write, force }) {
  const next = withCompat(text, compatSection(rows, source, platform));
  if (write) {
    if (platform === CANONICAL_PLATFORM || force) return { action: 'write', next };
    return { action: 'refuse', notice: `act: --write-compat refused on ${platform}; the canonical platform is ${CANONICAL_PLATFORM} (take CI's compat-act artifact, or pass --force-platform)` };
  }
  const recorded = recordedPlatform(text);
  if (platform !== CANONICAL_PLATFORM && platform !== recorded) {
    return { action: 'skip', notice: `act: COMPAT-ACT.md not checked: recorded on ${recorded ?? 'no platform'}, this is ${platform}; it is checked on ${CANONICAL_PLATFORM}` };
  }
  if (next === text) return { action: 'fresh' };
  return { action: 'stale', next, diff: unifiedDiff(text, next, 'docs/COMPAT-ACT.md (committed)', `docs/COMPAT-ACT.md (this run, ${platform})`) };
}
