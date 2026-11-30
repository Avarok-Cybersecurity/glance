// A page that navigates itself once its document is loaded (a meta refresh, a script that
// sets location) replaces the document an engine is being injected into, or is running in, at
// a moment the clock decides: "Execution context was destroyed" on one run, a result on the
// next. Both harnesses hold every page to the document they loaded, for both engines alike:
// - a served page (routed over HTTP): every navigation of a frame that already holds a
//   document is answered 204 No Content, which cancels it and leaves the document in place
//   (HTML, "navigate": a 204 response does not replace the document); each frame's first
//   navigation still loads. A srcdoc frame refreshing itself without a URL reloads about:srcdoc,
//   which no route sees, so it is not held.
// - a page set with setContent (about:blank, whose reload never reaches the network, so no
//   route sees it): window.stop() in every frame once loaded cancels the refreshes it has
//   scheduled (HTML, "stop document loading"). A refresh under one second (Chromium counts
//   whole seconds) can fire before that; the differential's setContent cases carry none (its
//   shortest meta-refresh delay, 1.5, counts as 1 s).
// Nested frames whose own navigation fails are waited for instead (watchFailedFrames).

/** The fulfilment that cancels a navigation. */
export const HELD = Object.freeze({ status: 204, body: '' });

/** Whether `request` would navigate a frame away from the document it already holds. */
export function navigatesAway(request) {
  if (!request.isNavigationRequest()) return false;
  const current = request.frame().url();
  return current !== '' && current !== 'about:blank';
}

/** Cancels the navigations every frame of `page` has scheduled (setContent pages). */
export async function stopScheduledNavigation(page) {
  for (const frame of page.frames()) await frame.evaluate(() => window.stop());
}

/** How long a nested frame whose navigation failed may take to detach or show its error page;
 * the probe that set it saw both within 10 ms of the failure. */
const SETTLE_MS = 5000;

/** Watches `page` from before it loads: a nested frame whose navigation failed (an aborted
 * request: an <object> or <iframe> naming a URL nobody serves) ends by detaching (the object
 * shows its fallback) or committing an error document, and either can land after the load
 * event, mid-injection. `settled()` resolves once every such frame has ended, and rejects after
 * SETTLE_MS naming the frames still pending, so a run never starts on a moving frame tree. */
export function watchFailedFrames(page) {
  const pending = new Set();
  let wake = () => {};
  const end = (frame) => { if (pending.delete(frame)) wake(); };
  page.on('requestfailed', (request) => {
    if (!request.isNavigationRequest()) return;
    const frame = request.frame();
    if (frame !== page.mainFrame() && !frame.isDetached()) pending.add(frame);
  });
  page.on('framenavigated', end);
  page.on('framedetached', end);
  return {
    async settled() {
      const deadline = Date.now() + SETTLE_MS;
      while (pending.size > 0) {
        const left = deadline - Date.now();
        if (left <= 0) throw new Error(`frames still navigating after ${SETTLE_MS} ms: ${[...pending].map((f) => f.url() || '(no url)').join(', ')}`);
        await new Promise((resolve) => { wake = resolve; setTimeout(resolve, left); });
      }
    },
  };
}
