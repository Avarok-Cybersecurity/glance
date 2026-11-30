import { afterEach, describe, expect, it } from 'vitest';
import { workDir } from './fetch.mjs';

// The fetched tree is MPL-2.0 and must never land in the repository (spec §4).
describe('workDir', () => {
  const saved = process.env.FIXTURES_DIR;
  afterEach(() => {
    if (saved === undefined) delete process.env.FIXTURES_DIR;
    else process.env.FIXTURES_DIR = saved;
  });
  it('refuses a missing FIXTURES_DIR', () => {
    delete process.env.FIXTURES_DIR;
    expect(() => workDir()).toThrow(/set FIXTURES_DIR/);
  });
  it('refuses a directory inside the repository', () => {
    process.env.FIXTURES_DIR = 'conformance/fixtures/tree';
    expect(() => workDir()).toThrow(/inside the repository/);
  });
});
