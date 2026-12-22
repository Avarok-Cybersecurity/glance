// The other kind of engine host (demo/harness.mjs localHost is the first): a compare-mode snapshot
// frame of a page the cloud browser rendered, driven by messages, because its origin is opaque.
// demo/remote/frame.mjs answers inside it. Each load gets a fresh frame, as with the sample pages.

const isObject = (v) => typeof v === 'object' && v !== null;

/** `src` is the compare-mode frame path; every call fails after `timeoutMs` without an answer. */
export function remoteHost(container, src, title, timeoutMs) {
  let frame;
  let ready;
  let next = 0;
  const waiting = new Map();

  const settle = (id, fn) => {
    const w = waiting.get(id);
    if (w === undefined) return;
    waiting.delete(id);
    clearTimeout(w.timer);
    fn(w);
  };
  const listen = (event) => {
    if (frame === undefined || event.source !== frame.contentWindow) return;
    const { data } = event;
    if (!isObject(data)) return;
    if (data.type === 'glance-compare-ready') ready.resolve();
    else if (typeof data.id === 'number') {
      settle(data.id, (w) => (typeof data.error === 'string' ? w.reject(new Error(data.error)) : w.resolve(data.value)));
    }
  };
  window.addEventListener('message', listen);

  const call = async (body) => {
    await ready.promise;
    if (!frame.isConnected) throw new Error('the page frame was closed');
    return new Promise((resolve, reject) => {
      const id = ++next;
      const timer = setTimeout(() => settle(id, (w) => w.reject(new Error(`the page frame did not answer within ${timeoutMs / 1000} s`))), timeoutMs);
      waiting.set(id, { resolve, reject, timer });
      // The frame's origin is opaque, so it cannot be named; what is sent is the engine's path and the rule ids.
      frame.contentWindow.postMessage({ id, call: body }, '*');
    });
  };

  return {
    async load(engine) {
      frame = document.createElement('iframe');
      frame.title = title;
      frame.setAttribute('sandbox', 'allow-scripts');
      ready = Promise.withResolvers();
      const timer = setTimeout(() => ready.reject(new Error(`the page did not load within ${timeoutMs / 1000} s`)), timeoutMs);
      ready.promise.finally(() => clearTimeout(timer)).catch(() => undefined);
      frame.src = src;
      container.replaceChildren(frame);
      // Engines load from this site without an integrity check here: the frame's origin is opaque, so
      // every load is cross-origin and an integrity check would need CORS headers the site does not send.
      return call({ type: 'load', src: engine.src, integrity: '' });
    },
    run: (rules) => call({ type: 'run', rules }),
    elements: () => call({ type: 'elements' }),
  };
}
