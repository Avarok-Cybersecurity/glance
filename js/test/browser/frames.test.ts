// Frames in Chromium (api-frames.md): messaging mode, timeouts, a custom messenger,
// runPartial/finishRun in one page, and getFrameContexts.
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import type { ReplyHandler, TopicData, TopicHandler } from '../../src/frames/messenger.js';
import { doc, harness, inject, type Harness, type R } from './page.js';

let h: Harness;
beforeAll(async () => { h = await harness(); });
afterAll(async () => { await h.close(); });

const INNER = doc('<blink id="fb">in</blink>');
const TOP = doc('<blink id="tb">top</blink><iframe id="fr" title="f" src="http://main.test/a.html"></iframe>');

describe('frames', () => {
  it('merges frame results with the frame selector prepended, in document order', async () => {
    const page = await h.open(TOP, { 'http://main.test/a.html': INNER });
    await inject(h, page);
    const out = await page.evaluate(async () => {
      const r = (await window.axe.run({ runOnly: ['blink', 'frame-tested'] })) as R;
      return { blink: r.violations[0]?.nodes.map((n) => n.target), tested: r.passes.map((x) => x.id) };
    });
    expect(out).toEqual({ blink: [['#tb'], ['#fr', '#fb']], tested: ['frame-tested'] });
  });

  it('reports a frame without the engine as frame-tested incomplete', async () => {
    const page = await h.open(TOP, { 'http://main.test/a.html': INNER });
    await inject(h, page, ['http://main.test/a.html']);
    const out = await page.evaluate(async () => {
      const r = (await window.axe.run({ runOnly: ['blink', 'frame-tested'], pingWaitTime: 50 })) as R;
      return { blink: r.violations[0]?.nodes.map((n) => n.target), incomplete: r.incomplete.map((x) => [x.id, x.impact]) };
    });
    expect(out).toEqual({ blink: [['#tb']], incomplete: [['frame-tested', 'critical']] });
  });

  it('rejects when the ping is skipped and the frame never answers', async () => {
    const page = await h.open(TOP, { 'http://main.test/a.html': INNER });
    await inject(h, page, ['http://main.test/a.html']);
    const msg = await page.evaluate(async () => {
      try {
        await window.axe.run({ runOnly: ['blink'], pingWaitTime: 0, frameWaitTime: 100 });
        return 'resolved';
      } catch (e) {
        return (e as Error).message;
      }
    });
    expect(msg).toBe('Axe in frame timed out: #fr');
  });

  it('iframes: false tests no frame content', async () => {
    const page = await h.open(TOP, { 'http://main.test/a.html': INNER });
    await inject(h, page);
    const out = await page.evaluate(async () => {
      const r = (await window.axe.run({ runOnly: ['blink', 'frame-tested'], iframes: false })) as R;
      return [r.violations[0]?.nodes.length, r.incomplete.map((x) => x.id)];
    });
    expect(out).toEqual([1, ['frame-tested']]);
  });

  it('validates a messenger and uses one installed in every frame', async () => {
    const page = await h.open(TOP, { 'http://main.test/a.html': INNER });
    await inject(h, page);
    for (const f of page.frames()) {
      await f.evaluate(() => {
        (window as unknown as { __posts: number }).__posts = 0;
        window.axe.frameMessenger({
          open(topicHandler: TopicHandler) {
            const l = (ev: MessageEvent): void => {
              const m = ev.data as { relay?: TopicData };
              const relay = m.relay;
              if (relay === undefined) return;
              topicHandler(relay, (message: unknown) => (ev.source as Window).postMessage({ reply: message, id: relay.channelId }, '*'));
            };
            window.addEventListener('message', l);
            return () => window.removeEventListener('message', l);
          },
          post(win: Window, data: TopicData, reply: ReplyHandler) {
            (window as unknown as { __posts: number }).__posts++;
            const l = (ev: MessageEvent): void => {
              const m = ev.data as { reply?: unknown; id?: string };
              if (m.id !== data.channelId || !('reply' in m)) return;
              window.removeEventListener('message', l);
              reply(m.reply, false, () => undefined);
            };
            window.addEventListener('message', l);
            win.postMessage({ relay: data }, '*');
            return true;
          },
        });
      });
    }
    const out = await page.evaluate(async () => {
      let bad = '';
      try { window.axe.frameMessenger({} as never); } catch (e) { bad = (e as Error).message; }
      const r = (await window.axe.run({ runOnly: ['blink'] })) as R;
      return { bad, targets: r.violations[0]?.nodes.map((n) => n.target), posts: (window as unknown as { __posts: number }).__posts };
    });
    expect(out.bad).toBe('open callback must be a function');
    expect(out.targets).toEqual([['#tb'], ['#fr', '#fb']]);
    expect(out.posts).toBe(2);
  });

  it('runPartial in each frame and finishRun match run, and partials have the documented shape', async () => {
    const page = await h.open(TOP, { 'http://main.test/a.html': INNER });
    await inject(h, page);
    const opts = { runOnly: ['blink', 'frame-tested'] };
    const contexts = await page.evaluate(() => window.axe.utils.getFrameContexts());
    expect(contexts).toHaveLength(1);
    expect(contexts[0]?.frameSelector).toBe('html > body > iframe:nth-child(2)');
    const top = await page.evaluate((o) => window.axe.runPartial(document, o), opts);
    const frame = page.frames().find((f) => f.url().endsWith('/a.html'));
    const inner = await frame?.evaluate(({ c, o }) => window.axe.runPartial(c, o), { c: contexts[0]?.frameContext, o: opts });
    const out = await page.evaluate(async ({ parts, o }) => {
      const finished = (await window.axe.finishRun(parts, o)) as R;
      const ran = (await window.axe.run(o)) as R;
      return { finished: finished.violations[0]?.nodes.map((n) => n.target), ran: ran.violations[0]?.nodes.map((n) => n.target) };
    }, { parts: [top, inner], o: opts });
    expect(out.finished).toEqual(out.ran);
    const first = (top as { results: Record<string, unknown>[] }).results[0] as Record<string, unknown>;
    expect(Object.keys(first)).toEqual(['id', 'result', 'pageLevel', 'impact', 'nodes']);
    expect([first.result, first.impact]).toEqual(['inapplicable', null]);
    expect(Object.keys(top as object)).toEqual(['results', 'frames', 'environmentData']);
  });

  it('finishRun with a null frame marks it untested', async () => {
    const page = await h.open(TOP, { 'http://main.test/a.html': INNER });
    await inject(h, page);
    const out = await page.evaluate(async () => {
      const o = { runOnly: ['frame-tested'] };
      const top = await window.axe.runPartial(document, o);
      const r = (await window.axe.finishRun([top, null], o)) as R;
      return r.incomplete.map((x) => x.nodes.map((n) => n.target));
    });
    expect(out).toEqual([[['#fr']]]);
  });
});
