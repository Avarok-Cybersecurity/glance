// The live comparison's dialog, loaded by the home page's inline script on the first click of
// "Compare live". It runs demo/harness.mjs's comparison on the chosen sample page, or on a page by
// its address (rendered by Try now's cloud browser, demo/remote/), and shows each number as it
// arrives; nothing is precomputed. "Run again" reruns the warm rounds.
import { compare, loadSetup, localHost, median, warmRounds } from './harness.mjs';
import { remoteHost } from './remote/host.mjs';

const WARM_RUNS = 7;
const NAMES = { axe: 'axe-core', glance: 'glance' };
const KEYS = ['load', 'first', 'warm', 'counts', 'size'];
const ms = (v) => `${v < 10 ? v.toFixed(1) : Math.round(v).toLocaleString('en-US')} ms`;
const LOADING = 'Loading each engine into a fresh copy of the page…';
const kB = (b) => `${Math.round(b / 1000).toLocaleString('en-US')} kB`;
// A page by its address: how long its render and each answer of its frame may take.
const RENDER_MS = 60_000;
const FRAME_MS = 60_000;
/** This page's address without its fragment: the address field's starting value. */
const here = () => {
  const u = new URL(window.location.href);
  u.hash = '';
  return u.href;
};

let ui;

function wire(opener) {
  const dialog = document.getElementById('live-dialog');
  const $ = (id) => document.getElementById(id);
  const state = {
    dialog, opener, setup: undefined, done: undefined, generation: 0,
    status: $('live-status'), again: $('live-again'), fieldset: dialog.querySelector('.live-pages'),
    address: $('live-address'), url: $('live-url'), title: '',
  };
  state.url.value = here();
  state.address.addEventListener('submit', (event) => {
    event.preventDefault();
    const url = state.url.value.trim();
    if (url === '') return void state.url.focus();
    for (const input of dialog.querySelectorAll('input[name="live-page"]')) input.checked = false;
    void run(state, () => coldAddress(state, url), `Rendering ${url} in the cloud browser…`);
  });
  $('live-close').addEventListener('click', () => dialog.close());
  dialog.addEventListener('close', () => {
    state.generation++;
    state.opener.focus();
  });
  dialog.querySelectorAll('input[name="live-page"]').forEach((input) => input.addEventListener('change', () => {
    if (input.checked) void run(state, () => cold(state, input.value), LOADING);
  }));
  state.again.addEventListener('click', () => void run(state, () => warmRounds({ setup: state.setup, ...state.done, warmRuns: WARM_RUNS }), 'Running the warm rounds again…'));
  return state;
}

const out = (state, engine, key, text) => {
  state.dialog.querySelector(`[data-engine="${engine}"] [data-out="${key}"]`).textContent = text;
};

async function* cold(state, pageId) {
  state.setup ??= await loadSetup(state.dialog);
  const page = state.setup.pages[pageId];
  if (page === undefined) throw new Error(`no sample page "${pageId}"`);
  state.title = page.title;
  reset(state);
  const hostFor = (engine) => {
    const container = state.dialog.querySelector(`[data-frame="${engine.id}"]`);
    return localHost(container, page, container.dataset.title);
  };
  yield* compare({ setup: state.setup, hostFor, warmRuns: WARM_RUNS });
}

function reset(state) {
  state.done = undefined;
  for (const id of Object.keys(NAMES)) for (const key of KEYS) out(state, id, key, '—');
}

/** A page of any public site: rendered by the cloud browser, compared in its snapshot's frames. */
async function* coldAddress(state, url) {
  state.setup ??= await loadSetup(state.dialog);
  reset(state);
  const remote = await import('/try/compare.js');
  const page = await remote.renderForCompare(url, AbortSignal.timeout(RENDER_MS));
  state.title = page.title === '' ? page.url : page.title;
  state.status.textContent = `Loading each engine into a copy of ${page.url}…`;
  const hostFor = (engine) => {
    const container = state.dialog.querySelector(`[data-frame="${engine.id}"]`);
    return remoteHost(container, page.frame, `${page.url} audited by ${NAMES[engine.id]}`, FRAME_MS);
  };
  yield* compare({ setup: state.setup, hostFor, warmRuns: WARM_RUNS });
}

/** Shows one harness event. */
function show(state, event, warm) {
  const { engine } = event;
  if (event.type === 'load') {
    out(state, engine, 'load', ms(event.ms));
    // A frame of another origin is not told sizes (resource timing), so bytes is 0 there.
    out(state, engine, 'size', event.bytes === 0 ? 'not measured' : event.transferred === 0 ? `${kB(event.bytes)} (from cache)` : kB(event.bytes));
    state.status.textContent = `Running ${NAMES[engine]} for the first time…`;
  } else if (event.type === 'first') {
    out(state, engine, 'first', ms(event.ms));
    const s = event.summary;
    out(state, engine, 'counts', `${s.violations} · ${s.passes} · ${s.incomplete}`);
  } else if (event.type === 'warm') {
    (warm[engine] ??= []).push(event.ms);
    out(state, engine, 'warm', `${ms(median(warm[engine]))} (${event.round} of ${WARM_RUNS})`);
    state.status.textContent = `Warm run ${event.round} of ${WARM_RUNS}…`;
  } else if (event.type === 'done') {
    state.done = { hosts: event.hosts, summaries: event.summaries };
    const n = event.differences.length;
    const same = n === 0
      ? 'Both engines reported the same rule ids and the same failing nodes.'
      : `The engines differ on ${n} rule${n === 1 ? '' : 's'}: ${event.differences.join('; ')}.`;
    state.status.textContent = `${state.title}, ${event.elements.toLocaleString('en-US')} elements. ${same}`;
  }
}

/** Runs one stream of harness events; closing the dialog or starting another run stops it. */
async function run(state, events, message) {
  const generation = ++state.generation;
  const stale = () => generation !== state.generation;
  state.again.disabled = true;
  state.fieldset.disabled = true;
  state.status.textContent = message;
  const warm = {};
  try {
    for await (const event of events()) {
      if (stale()) return;
      show(state, event, warm);
    }
  } catch (e) {
    if (!stale()) state.status.textContent = `Stopped: ${e.message}`;
  } finally {
    if (!stale()) {
      state.fieldset.disabled = false;
      state.again.disabled = state.done === undefined;
    }
  }
}

/** Called by the home page's inline script on every click of "Compare live". */
export function open(opener) {
  ui ??= wire(opener);
  ui.dialog.showModal();
  if (ui.done === undefined) {
    const checked = ui.dialog.querySelector('input[name="live-page"]:checked');
    if (checked === null) ui.address.requestSubmit();
    else void run(ui, () => cold(ui, checked.value), LOADING);
  } else {
    ui.fieldset.disabled = false;
    ui.again.disabled = false;
  }
}
