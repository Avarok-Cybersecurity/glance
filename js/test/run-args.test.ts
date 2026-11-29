import { describe, expect, it } from 'vitest';
import { createAxe } from '../src/api/index.js';
import { Config } from '../src/api/config.js';
import { Reporters } from '../src/api/reporters.js';
import { parseArgs, run, type RunDeps } from '../src/api/run.js';
import { fakeDocument, fakeWindow } from './fake-dom.js';

const doc = fakeDocument();
const INVALID = 'axe.run arguments are invalid';

function deps(): RunDeps {
  return {
    win: fakeWindow(),
    config: new Config(),
    reporters: new Reporters(),
    loadEngine: () => Promise.reject(new Error('engine not used in these tests')),
    log: () => undefined,
  };
}

describe('run argument disambiguation (api-run.md)', () => {
  const cb = (): void => undefined;
  it.each([
    ['run()', [], doc, {}, undefined],
    ['run(cb)', [cb], doc, {}, cb],
    ['run({})', [{}], doc, {}, undefined],
    ['run({ foo: 1 })', [{ foo: 1 }], doc, { foo: 1 }, undefined],
    ['run(undefined, opts)', [undefined, { xpath: true }], doc, { xpath: true }, undefined],
    ['run(ctx, cb)', ['main', cb], 'main', {}, cb],
    ['run(opts, cb)', [{ xpath: true }, cb], doc, { xpath: true }, cb],
    ['run(ctx, opts, cb)', [['a'], { xpath: true }, cb], ['a'], { xpath: true }, cb],
  ])('%s', (_, args, context, options, callback) => {
    expect(parseArgs(args, doc)).toEqual({ context, options, callback });
  });

  it('treats an object with include as a context, ignoring its runOnly', () => {
    const ctx = { include: '#a', runOnly: ['image-alt'] };
    expect(parseArgs([ctx], doc)).toEqual({ context: ctx, options: {}, callback: undefined });
  });

  it.each([
    ['run({}, opts)', [{}, { runOnly: ['image-alt'] }]],
    ['run(null, opts)', [null, {}]],
    ['run(5)', [5]],
    ['run(ctx, 5)', ['main', 5]],
  ])('%s is invalid', (_, args) => {
    expect(() => parseArgs(args, doc)).toThrow(new TypeError(INVALID));
  });
});

describe('run errors', () => {
  it('rejects invalid arguments with a TypeError', async () => {
    await expect(run(deps(), { running: false }, [5])).rejects.toThrow(TypeError);
  });

  it('hands invalid arguments to the callback synchronously', () => {
    let seen: unknown = 'not called';
    const ret = run(deps(), { running: false }, [null, {}, (e: unknown) => { seen = e; }]);
    expect(ret).toBeUndefined();
    expect(seen).toBeInstanceOf(TypeError);
  });

  it('rejects a second concurrent run with the exact message', async () => {
    // The literal spec text (api-run.md), not the exported constant, so a changed message fails.
    await expect(run(deps(), { running: true }, [])).rejects.toThrow(
      'Axe is already running. Use `await axe.run()` to wait for the previous run to finish before starting a new run.');
  });

  it('delivers context validation errors to the callback before returning', () => {
    let seen: unknown;
    run(deps(), { running: false }, ['#nothing', (e: unknown) => { seen = e; }]);
    expect((seen as Error).message).toBe('No elements found for include in page Context');
  });

  it('rejects fromFrames beside include', async () => {
    await expect(run(deps(), { running: false }, [{ include: 'a', fromFrames: ['iframe', 'a'] }]))
      .rejects.toThrow(/^Invalid context; fromFrames must be used inside include or exclude/);
  });

  it('rejects run option errors before any work', async () => {
    await expect(run(deps(), { running: false }, [{ runOnly: [] }])).rejects.toThrow('runOnly.values must be a non-empty array');
  });

  it('rejects in Node, where there is no page', async () => {
    const axe = createAxe({ win: null, loadEngine: () => Promise.reject(new Error('x')), log: () => undefined });
    await expect(axe.run()).rejects.toThrow(/needs a page/);
  });
});
