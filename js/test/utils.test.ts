// Pure members of axe.utils and the frame wire format (api-utils.md, api-frames.md): no DOM.
import { describe, expect, it } from 'vitest';
import { Locale } from '../src/api/locale.js';
import { finishRaw } from '../src/frames/finish.js';
import { decodeError, encodeError, originAllowed } from '../src/frames/messenger.js';
import { Config } from '../src/api/config.js';
import { RuleError, serializeError } from '../src/utils/errors.js';
import { queue } from '../src/utils/queue.js';
import { uuid } from '../src/utils/uuid.js';

describe('uuid', () => {
  it('uses the given bytes, sets version and variant, and writes into a buffer', () => {
    const random = Array.from({ length: 16 }, (_, i) => i);
    expect(uuid({ random })).toBe('00010203-0405-4607-8809-0a0b0c0d0e0f');
    const buf = new Array<number>(20).fill(0);
    expect(uuid({ random }, buf, 2)).toBe(buf);
    expect(buf.slice(2, 4)).toEqual([0, 1]);
    expect(buf[8]).toBe(0x46);
    expect(() => uuid({ random: [1, 2] })).toThrow(TypeError);
  });
});

describe('errors', () => {
  it('serialises an error with its cause, recursively', () => {
    const inner = new TypeError('inner');
    const outer = new Error('outer', { cause: inner });
    const s = serializeError(outer);
    expect([s.name, s.message, typeof s.stack]).toEqual(['Error', 'outer', 'string']);
    expect((s.cause as { name: string; message: string }).message).toBe('inner');
    expect(serializeError('x')).toEqual({ message: 'x', stack: undefined, name: 'Error' });
  });

  it('builds a RuleError whose only enumerable keys are name, message, ruleId, method', () => {
    const e = new RuleError({ error: new RangeError('inner'), ruleId: 'r', method: 'm#evaluate' });
    expect(Object.keys(e)).toEqual(['name', 'message', 'ruleId', 'method']);
    expect([e.name, e.message]).toEqual(['RangeError', 'inner Skipping r rule.']);
    expect(typeof (e as unknown as { stack: unknown }).stack).toBe('string');
  });
});

describe('queue', () => {
  it('hands every result to then, in the order deferred', async () => {
    const got = await new Promise<unknown[]>((resolve) => {
      queue()
        .defer((done) => setTimeout(() => done('a'), 10))
        .defer((done) => done('b'))
        .then(resolve);
    });
    expect(got).toEqual(['a', 'b']);
  });

  it('hands the first error to catch and never calls then', async () => {
    let thenCalled = false;
    const err = await new Promise<unknown>((resolve) => {
      queue()
        .defer((_d, reject) => reject(new Error('first')))
        .defer((_d, reject) => reject(new Error('second')))
        .then(() => { thenCalled = true; })
        .catch(resolve);
    });
    expect((err as Error).message).toBe('first');
    expect(thenCalled).toBe(false);
  });
});

describe('frame wire format', () => {
  it('carries errors as errors across the JSON boundary', () => {
    const e = new SyntaxError('bad');
    const back = decodeError(JSON.parse(JSON.stringify(encodeError(e)))) as Error;
    expect(back).toBeInstanceOf(Error);
    expect([back.name, back.message]).toEqual(['SyntaxError', 'bad']);
    expect(decodeError({ a: 1 })).toEqual({ a: 1 });
  });

  it.each([
    [['<same_origin>'], 'http://a.test', 'http://a.test', true],
    [['<same_origin>'], 'http://a.test', 'http://b.test', false],
    [['<same_origin>'], 'null', 'null', false],
    [['http://b.test'], 'http://a.test', 'http://b.test', true],
    [['<unsafe_all_origins>'], 'http://a.test', 'null', true],
    [[], 'http://a.test', 'http://a.test', false],
  ])('allowed %j own %s from %s -> %s', (origins, own, from, ok) => {
    expect(originAllowed(origins, own, from)).toBe(ok);
  });
});

describe('locale', () => {
  const rules = new Set(['blink']);
  const checks = new Set(['is-on-screen']);
  it('merges rule and check strings and rejects unknown ids', () => {
    const l = new Locale();
    l.apply({ rules: { blink: { help: 'H' } }, checks: { 'is-on-screen': { fail: 'F' } } }, rules, checks);
    l.apply({ rules: { blink: { description: 'D' } } }, rules, checks);
    expect(l.rule('blink')).toEqual({ help: 'H', description: 'D' });
    expect(l.check('is-on-screen')?.fail).toBe('F');
    expect(() => l.apply({ rules: { nope: { help: 'x' } } }, rules, checks)).toThrow('Locale provided for unknown rule: "nope"');
    l.reset();
    expect(l.rule('blink')).toBeUndefined();
  });
});

describe('finishRun input checks (api-frames.md)', () => {
  // finishRaw touches no DOM and these inputs fail before the engine is used; the stand-in
  // engine throws if any path reaches it.
  const deps = {
    config: new Config(),
    engine: new Proxy({}, { get: () => { throw new Error('engine reached'); } }) as never,
  };
  it('rejects non-arrays and a null top window, and resolves an empty list', () => {
    expect(() => finishRaw(deps, {}, null)).toThrow(TypeError);
    expect(() => finishRaw(deps, [null], null)).toThrow(TypeError);
    expect(finishRaw(deps, [], null)).toEqual({ raw: [], top: null });
  });
});
