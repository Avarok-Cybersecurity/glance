// The live comparison's home-page markup, CSS and inline script. Pure. Nothing here loads
// anything: the section's button imports /demo/boot.mjs on click, and the dialog stays closed
// (display: none) with no iframe in it until then. Without script the section is not shown.

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
export const kB = (bytes) => `${Math.round(bytes / 1000).toLocaleString('en-US')} kB`;

export const ENGINES = Object.freeze([
  { id: 'axe', heading: (v) => `axe-core ${v.axe}` },
  { id: 'glance', heading: (v) => `glance ${v.glance}` },
]);

/** The credit and licence line for the reference, shown in the section and the dialog footer. */
export function credit({ versions, axeSource }) {
  return `axe-core ${esc(versions.axe)} is © Deque Systems, Inc., licensed under the
<a href="https://www.mozilla.org/en-US/MPL/2.0/">Mozilla Public License 2.0</a>, and served here
unmodified from its npm package (<a href="${esc(axeSource)}">source</a>).`;
}

const ROWS = [
  ['load', 'Download + start-up'],
  ['first', 'First run'],
  ['warm', 'Warm run, median'],
  ['counts', 'Violations · passes · incomplete'],
  ['size', 'Script size'],
];

function pane(engine, versions, title) {
  const rows = ROWS.map(([k, label]) => `<div><dt>${label}</dt><dd data-out="${k}">—</dd></div>`).join('');
  return `<section class="live-pane" aria-labelledby="live-${engine.id}-h">
<h3 id="live-${engine.id}-h">${esc(engine.heading(versions))}</h3>
<dl class="live-dl" data-engine="${engine.id}">${rows}</dl>
<div class="live-frame" data-frame="${engine.id}" data-title="${esc(title(engine))}"></div>
</section>`;
}

/** The section after the stat cards and the closed dialog at the end of <main>. */
export function homeMarkup({ versions, sizes, ruleCount, files, integrity, axeSource }) {
  const total = kB(sizes.axe + sizes.glance + sizes.config);
  const afterStats = `<section class="live" id="live" aria-labelledby="live-h">
<div class="glass panel live-intro">
<h2 id="live-h">Run both engines in your browser</h2>
<p>Audit two sample pages with axe-core ${esc(versions.axe)} and with glance, on this device, one
engine at a time, with the same ${ruleCount} rules, and compare the results and the timings.
Nothing is downloaded until you press the button (${total} in all).</p>
<p><button type="button" class="btn primary" id="live-open">Compare live</button></p>
<p class="live-err" id="live-err" role="status"></p>
<p class="live-credit">${credit({ versions, axeSource })}</p>
</div>
</section>`;
  const panes = ENGINES.map((e) => pane(e, versions, (en) => `Sample page audited by ${en.heading(versions)}`)).join('\n');
  const endOfMain = `<dialog class="live-dialog glass" id="live-dialog" aria-labelledby="live-title" aria-describedby="live-cond"
 data-axe-src="/${esc(files.axe)}" data-axe-integrity="${esc(integrity.axe)}"
 data-glance-src="/${esc(files.glance)}" data-glance-integrity="${esc(integrity.glance)}" data-config="/${esc(files.config)}">
<div class="live-head"><h2 id="live-title">axe-core and glance, live</h2>
<button type="button" class="btn ghost" id="live-close">Close</button></div>
<p id="live-cond">Measured on your device, one engine at a time, same page, same ${ruleCount} rules.
Each engine runs in its own iframe holding a fresh copy of the page.</p>
<fieldset class="live-pages"><legend>Sample page</legend>
<label><input type="radio" name="live-page" value="small" checked> Small app page</label>
<label><input type="radio" name="live-page" value="large"> Large documentation page</label>
<form class="live-address" id="live-address" novalidate>
<label for="live-url">Or a page by its address</label>
<div class="live-address-row"><input id="live-url" name="url" type="url" inputmode="url" autocomplete="url" spellcheck="false" required aria-describedby="live-url-hint">
<button type="submit" class="btn" id="live-url-go">Compare this page</button></div>
<p class="live-url-hint" id="live-url-hint">Filled in with this page's address; change it to compare any public page. A page
by its address is rendered in a cloud browser by this site's server (as Try now does), then both engines run here on that
copy, without the page's own scripts. Its download sizes are not measured.</p>
</form>
</fieldset>
<div class="live-panes">
${panes}
</div>
<p class="live-status" id="live-status" role="status" aria-live="polite"></p>
<p><button type="button" class="btn primary" id="live-again" disabled>Run again</button></p>
<footer class="live-foot"><p>${credit({ versions, axeSource })}</p></footer>
</dialog>`;
  return { afterStats, endOfMain };
}

export const CSS = `
.live { display: none; padding: 72px 0 0; }
.js .live { display: block; }
.live-intro h2 { font-size: 40px; font-weight: 600; margin: 0 0 12px; line-height: 1.2; }
.live-intro p { max-width: 760px; }
.live-err:empty { display: none; }
.live-credit, .live-foot { color: var(--muted); font-size: 14px; }
.live-dialog { width: min(1100px, calc(100vw - 32px)); max-height: calc(100vh - 32px); overflow: auto;
  border-radius: 24px; padding: 24px; color: var(--fg); background: var(--bg); }
.live-dialog::backdrop { background: rgba(12, 10, 24, .6); }
.live-head { display: flex; justify-content: space-between; align-items: center; gap: 16px; }
.live-head h2 { margin: 0; font-size: 28px; }
.live-pages { border: 1px solid var(--line); border-radius: 14px; margin: 16px 0; padding: 8px 16px 12px;
  display: flex; flex-wrap: wrap; gap: 8px 24px; }
.live-pages label { display: inline-flex; align-items: center; gap: 8px; min-height: 44px; }
.live-address { flex: 1 1 100%; display: grid; gap: 4px; }
.live-address-row { display: flex; flex-wrap: wrap; gap: 8px; }
.live-address input { flex: 1 1 240px; min-width: 0; min-height: 44px; padding: 8px 12px; border: 1px solid var(--line); border-radius: 12px; font: inherit; background: var(--bg); color: var(--fg); }
.live-url-hint { margin: 0; color: var(--muted); font-size: 14px; }
.live-panes { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 20px; }
.live-pane { border: 1px solid var(--line); border-radius: 18px; padding: 16px; min-width: 0; }
.live-pane h3 { margin: 0 0 8px; }
.live-dl { margin: 0; display: grid; gap: 6px; }
.live-dl div { display: flex; justify-content: space-between; gap: 12px; }
.live-dl dt { color: var(--muted); } .live-dl dd { margin: 0; font-weight: 600; text-align: right; }
.live-frame iframe { width: 100%; height: 220px; margin-top: 12px; border: 1px solid var(--line); border-radius: 12px; background: #fff; }
.live-status { min-height: 1.5em; }
@media (max-width: 720px) { .live-panes { grid-template-columns: minmax(0, 1fr); } .live-intro h2 { font-size: 30px; } }
`;

/** The one inline module script: shows nothing new, loads nothing until the click. */
export const SCRIPT = "const b=document.getElementById('live-open');" +
  "b.addEventListener('click',()=>{import('/demo/boot.mjs').then((m)=>m.open(b)).catch((e)=>{" +
  "document.getElementById('live-err').textContent='The comparison could not load: '+e.message;});});";
