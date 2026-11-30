// How a case is run in one page: loaded, the engine injected into every frame, then either
// axe.run in the top window (messaging mode), or the runPartial/finishRun protocol driven from
// outside the page, as @axe-core/playwright describes it in its README: runPartial in each
// frame with the context getFrameContexts gives for it, depth-first, `null` for a frame that
// cannot be reached, and finishRun in a blank page holding only the engine.

import { HELD, navigatesAway, stopScheduledNavigation, watchFailedFrames } from '../hold-navigation.mjs';
import { wavFor } from './wav.mjs';

const ORIGIN = 'http://main.test';

/** Cases with `frames` (url -> html) or `served: true` are served over HTTP, so frame origins
 * are real and generated media (`/media/tone-<seconds>s.wav`, wav.mjs) can be fetched. Either
 * way a page that navigates itself keeps the document it loaded (hold-navigation.mjs). */
export async function load(page, c) {
  const frames = watchFailedFrames(page);
  if (c.frames === undefined && c.served !== true) {
    await page.setContent(c.html);
    await frames.settled();
    await stopScheduledNavigation(page);
    return;
  }
  const pages = { [`${ORIGIN}/`]: c.html, ...(c.frames ?? {}) };
  await page.route('**/*', (route) => {
    if (navigatesAway(route.request())) return route.fulfill(HELD);
    const url = route.request().url();
    const body = pages[url];
    if (body !== undefined) return route.fulfill({ status: 200, contentType: 'text/html', body });
    const audio = wavFor(new URL(url).pathname);
    if (audio === undefined) return route.abort();
    return new Promise((r) => setTimeout(r, audio.delay))
      .then(() => route.fulfill({ status: 200, contentType: 'audio/wav', body: audio.body }));
  });
  await page.goto(`${ORIGIN}/`);
  await frames.settled();
}

/** Children first, so every frame answers before the top window asks; `noEngine` lists the
 * frame URLs left without the engine, and `configure` applies in every window that has it. */
export async function injectAll(page, source, c, configure) {
  const skip = new Set(c.noEngine ?? []);
  const frames = page.frames().slice().reverse().filter((f) => f === page.mainFrame() || !skip.has(f.url()));
  for (const f of frames) {
    await f.evaluate(source);
    if (configure !== undefined) await f.evaluate((conf) => window.axe.configure(conf), configure);
  }
}

const settle = async (fn) => {
  try {
    return { ok: await fn() };
  } catch (e) {
    return { error: `${e.name}: ${e.message}` }; // the message only, never the stack
  }
};

export async function runMessaging(page, source, c, spec) {
  await injectAll(page, source, c, spec.configure);
  return page.evaluate(async ({ ctx, options }) => {
    try {
      return { ok: await window.axe.run(ctx ?? document, options) };
    } catch (e) {
      return { error: `${e.name}: ${e.message}` };
    }
  }, spec);
}

async function partialsOf(frame, source, context, spec) {
  await frame.evaluate(source);
  const own = await frame.evaluate(async ({ configure, context, options }) => {
    if (configure !== undefined) window.axe.configure(configure);
    return window.axe.runPartial(context ?? document, options);
  }, { configure: spec.configure, context, options: spec.options });
  const contexts = await frame.evaluate(({ context, options }) =>
    window.axe.utils.getFrameContexts(context ?? document, options), { context, options: spec.options });
  const out = [own];
  for (const fc of contexts) {
    const handle = await frame.evaluateHandle((sel) => window.axe.utils.shadowSelect(sel), fc.frameSelector);
    const el = handle.asElement();
    const child = el === null ? null : await el.contentFrame();
    if (child === null) {
      out.push(null);
      continue;
    }
    try {
      out.push(...(await partialsOf(child, source, fc.frameContext, spec)));
    } catch {
      out.push(null);
    }
  }
  return out;
}

export async function runPartials(context, page, source, spec) {
  return settle(async () => {
    const partials = await partialsOf(page.mainFrame(), source, spec.ctx, spec);
    const blank = await context.newPage();
    try {
      await blank.evaluate(source);
      return await blank.evaluate(async ({ configure, partials, options }) => {
        if (configure !== undefined) window.axe.configure(configure);
        return window.axe.finishRun(partials, options);
      }, { configure: spec.configure, partials, options: spec.options });
    } finally {
      await blank.close();
    }
  });
}
