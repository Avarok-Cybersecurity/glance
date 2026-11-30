// The live comparison's dialog, loaded by the home page's inline script on the first click of
// "Compare live". It runs demo/harness.mjs's comparison on the chosen sample page and shows each
// number as it arrives; nothing is precomputed. "Run again" reruns the warm rounds.
import { compare, loadSetup, median, warmRounds } from './harness.mjs';

const WARM_RUNS = 7;
const NAMES = { axe: 'axe-core', glance: 'glance' };
const KEYS = ['load', 'first', 'warm', 'counts', 'size'];
const ms = (v) => `${v < 10 ? v.toFixed(1) : Math.round(v).toLocaleString('en-US')} ms`;
const LOADING = 'Loading each engine into a fresh copy of the page…';
const kB = (b) => `${Math.round(b / 1000).toLocaleString('en-US')} kB`;

let ui;

function wire(opener) {
  const dialog = document.getElementById('live-dialog');
  const $ = (id) => document.getElementById(id);
  const state = {
    dialog, opener, setup: undefined, done: undefined, generation: 0, page: 'small',
    status: $('live-status'), again: $('live-again'), fieldset: dialog.querySelector('.live-pages'),
  };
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
  state.page = pageId;
  state.done = undefined;
  for (const id of Object.keys(NAMES)) for (const key of KEYS) out(state, id, key, '—');
  const frameFor = (engine) => {
    const container = state.dialog.querySelector(`[data-frame="${engine.id}"]`);
    return { container, title: container.dataset.title };
  };
  yield* compare({ setup: state.setup, page, frameFor, warmRuns: WARM_RUNS });
}

/** Shows one harness event. */
function show(state, event, warm) {
  const { engine } = event;
  if (event.type === 'load') {
    out(state, engine, 'load', ms(event.ms));
    out(state, engine, 'size', event.transferred === 0 ? `${kB(event.bytes)} (from cache)` : kB(event.bytes));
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
    state.done = { frames: event.frames, summaries: event.summaries };
    const n = event.differences.length;
    const same = n === 0
      ? 'Both engines reported the same rule ids and the same failing nodes.'
      : `The engines differ on ${n} rule${n === 1 ? '' : 's'}: ${event.differences.join('; ')}.`;
    state.status.textContent = `${state.setup.pages[state.page].title}, ${event.elements.toLocaleString('en-US')} elements. ${same}`;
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
    void run(ui, () => cold(ui, checked.value), LOADING);
  } else {
    ui.fieldset.disabled = false;
    ui.again.disabled = false;
  }
}
