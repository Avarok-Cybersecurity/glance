// Runs one fixture's rule in a loaded fixture page. A frame page that loads /axe.js itself
// already holds the engine (serve.mjs); it is evaluated only into frames still without it,
// children first, so no window gets a second copy.

/** Evaluates `source` in every frame of `page` that has no `window.axe`, children first. */
export async function injectMissing(page, source) {
  for (const f of page.frames().slice().reverse()) {
    try {
      if (await f.evaluate(() => typeof window.axe === 'undefined')) await f.evaluate(source);
    } catch (e) {
      // A frame can be dropped while the page settles; it is no longer part of the page.
      if (f !== page.mainFrame() && f.isDetached()) continue;
      throw e;
    }
  }
}

/** `{ ok: results }` from axe.run on `context` with only `rule`, or `{ error: 'Name: message' }`. */
export async function runRule(page, source, context, rule) {
  await injectMissing(page, source);
  return page.evaluate(async ({ context, rule }) => {
    try {
      return { ok: await window.axe.run(context, { runOnly: { type: 'rule', values: [rule] } }) };
    } catch (e) {
      return { error: `${e.name}: ${e.message}` };
    }
  }, { context, rule });
}

/** An uncaught page error as one line: its name and the first line of its message, clipped. */
export function pageErrorLine(e) {
  const first = String(e.message ?? '').split('\n')[0];
  return `${e.name ?? 'Error'}: ${first.length > 160 ? `${first.slice(0, 160)}...` : first}`;
}
