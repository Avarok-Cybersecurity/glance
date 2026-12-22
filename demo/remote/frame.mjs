// Runs inside a compare-mode snapshot frame (the Worker's /try/api/frame/:id?mode=compare), the
// one script that frame starts with. The frame holds a page rendered by the cloud browser, has an
// opaque origin (sandbox allow-scripts), and so cannot be reached by the parent's harness directly:
// this script is the harness's hands inside it. On the parent's word it loads an engine with the
// harness's own loadEngine (the frame's policy allows scripts this one inserts: 'strict-dynamic'),
// runs it with runEngine and answers with summarize's summary, so the numbers mean what they mean
// for the sample pages. Bundled to a classic script by try/addon.mjs.
import { loadEngine, runEngine, summarize } from '../harness.mjs';

// The frame is only ever embedded by this site (frame-ancestors 'self'), and its URL is this site's.
const parentOrigin = new URL(window.location.href).origin;
// loadEngine and runEngine take an iframe; from inside, this document is that frame.
const here = { contentWindow: window, contentDocument: document };
const isObject = (v) => typeof v === 'object' && v !== null;

async function answer(call) {
  if (call.type === 'load' && typeof call.src === 'string' && typeof call.integrity === 'string') return loadEngine(here, call.src, call.integrity);
  if (call.type === 'run' && Array.isArray(call.rules)) {
    const { ms, results } = await runEngine(here, call.rules);
    return { ms, summary: summarize(results) };
  }
  if (call.type === 'elements') return document.getElementsByTagName('*').length;
  throw new Error(`unknown call ${JSON.stringify(call.type)}`);
}

window.addEventListener('message', (event) => {
  if (event.source !== window.parent || event.origin !== parentOrigin) return;
  const { data } = event;
  if (!isObject(data) || typeof data.id !== 'number' || !isObject(data.call)) return;
  answer(data.call).then(
    (value) => window.parent.postMessage({ id: data.id, value }, parentOrigin),
    (e) => window.parent.postMessage({ id: data.id, error: e instanceof Error ? e.message : String(e) }, parentOrigin),
  );
});

async function ready() {
  if (document.readyState !== 'complete') await new Promise((r) => window.addEventListener('load', r, { once: true }));
  await document.fonts.ready;
  window.parent.postMessage({ type: 'glance-compare-ready' }, parentOrigin);
}
void ready();
