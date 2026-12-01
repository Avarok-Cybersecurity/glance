// floor.mjs traces the reads of one load and replays them on another, so both loads must build
// the same page: a page that draws ids from Math.random (wiki-ww2) otherwise never matches its
// plan. floor.mjs is a top-level script with no seam to call, so this reads its source: every
// page it opens is opened through openSeededWorkload (open.mjs).
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const source = readFileSync(new URL('./floor.mjs', import.meta.url), 'utf8');

describe('floor.mjs page loads', () => {
  it('opens every page seeded, and never unseeded', () => {
    expect(source.match(/\bopenSeededWorkload\(/g)?.length ?? 0).toBeGreaterThanOrEqual(3);
    expect(source).not.toMatch(/\bopenWorkload\b/);
  });
});
