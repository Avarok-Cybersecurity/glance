// The Try now section's home-page markup, CSS and inline script. Pure. Nothing here loads
// anything: the form's first use imports /try/app.js, and the scan and bot-check frames are only
// created by it. Without script the section is not shown (like the live comparison).
import { TRY } from './src/core/config.ts';

const W = TRY.weights;
const IMPACT_COLUMNS = [['critical', 'Critical'], ['serious', 'Serious'], ['moderate', 'Moderate'], ['minor', 'Minor']];
const sortable = (key, label, cls = '') => `<th scope="col" data-key="${key}"${cls ? ` class="${cls}"` : ''}><button type="button" class="try-sort">${label}</button></th>`;

export function tryMarkup() {
  return `<section class="try" id="try" aria-labelledby="try-h">
<div class="glass panel try-intro">
<h2 id="try-h">Try now: score a website</h2>
<p>Enter an address. A cloud browser renders the page, scripts included, so pages that build
themselves with JavaScript are checked as visitors see them. The rendered page is then checked
here, in your browser, by glance running in WebAssembly, and scored. You can also crawl the
site's own links.</p>
<form id="try-form" class="try-form" novalidate>
<div class="try-field"><label for="try-url">Website address</label>
<input id="try-url" name="url" type="url" inputmode="url" autocomplete="url" spellcheck="false" placeholder="https://example.com" required aria-describedby="try-url-hint try-url-error">
<p id="try-url-hint" class="try-hint">http or https on the default port. Private and local network addresses are refused.</p>
<p id="try-url-error" class="try-error"></p></div>
<fieldset class="try-crawl"><legend>Crawl</legend>
<label class="try-check"><input type="checkbox" id="try-crawl"> Crawl the site</label>
<div class="try-pages"><label for="try-pages">Pages</label>
<input id="try-pages" type="number" min="1" max="${TRY.crawl.maxPages}" step="1" value="${TRY.crawl.defaultPages}" disabled aria-describedby="try-pages-hint"></div>
<p id="try-pages-hint" class="try-hint">At most ${TRY.crawl.maxPages}. Links on the same site only, nearest first, ${TRY.crawl.concurrency} at a time; the site's robots.txt is honoured.</p>
<div id="try-botcheck" class="try-botcheck"></div>
<p id="try-crawl-note" class="try-note" role="status"></p>
</fieldset>
<div class="actions"><button class="btn primary" id="try-start" type="submit">Scan</button>
<button class="btn ghost" id="try-cancel" type="button" hidden>Cancel</button></div>
</form>
<p id="try-status" class="try-status" role="status" aria-live="polite"></p>
<div id="try-progress-wrap" class="try-progress" hidden><label for="try-progress">Progress</label>
<progress id="try-progress" max="1" value="0"></progress><span id="try-progress-text"></span></div>
<p class="try-formula">Score: <code>round(100 × (1 − W<sub>fail</sub> ÷ W<sub>total</sub>))</code>, each element
weighted by impact: critical ${W.critical}, serious ${W.serious}, moderate ${W.moderate}, minor ${W.minor}.</p>
<details class="try-how"><summary>How the score is calculated</summary>
<p>W<sub>fail</sub> is the weight of the elements that fail a rule; W<sub>total</sub> adds the weight of
those that pass. Elements glance cannot decide, listed as "to review by hand", count in neither. A page
with any failure scores at most 99; a page with nothing checked has no score. The site score is the mean
of the page scores, each page counting the same.</p>
</details>
<p class="try-privacy">The address is sent to this site's server, which loads the page in a Cloudflare
cloud browser. The rendered copy is kept for ${TRY.snapshot.ttlSeconds / 60} minutes so this page can check it, then discarded.</p>
</div>
<div class="glass panel try-results" id="try-results" hidden>
<h3 class="try-results-h" id="try-results-h" tabindex="-1" aria-describedby="try-outcome try-summary">Results</h3>
<p id="try-outcome" class="try-outcome"></p>
<p id="try-summary" class="try-summary"></p>
<p id="try-disclaimer" class="try-disclaimer">An automated score, not a statement of legal compliance or of WCAG
conformance: automated rules find only some accessibility problems, and testing with people, keyboards and
assistive technology finds the rest.</p>
<div class="table try-wrap" role="region" aria-labelledby="try-caption" tabindex="0">
<table id="try-table"><caption id="try-caption">Scanned pages. The column buttons sort the table.</caption>
<thead><tr>${sortable('page', 'Page')}${sortable('score', 'Score')}${IMPACT_COLUMNS.map(([k, l]) => sortable(k, l, 'try-wide')).join('')}<th scope="col" class="try-wide">Top rules</th><th scope="col" class="try-wide">Details</th><th scope="col" class="try-narrow">Issues</th></tr></thead>
<tbody></tbody></table></div>
<div id="try-details" class="try-details"></div>
</div>
<div id="try-frames" class="try-frames"></div>
</section>`;
}

export const TRY_CSS = `
.try { display: none; padding: 72px 0 0; position: relative; }
.try [hidden] { display: none !important; }
.js .try { display: block; }
.try-intro h2 { font-size: 40px; font-weight: 600; margin: 0 0 12px; line-height: 1.2; }
.try-intro > p, .try-how p { max-width: 760px; }
.try-form { display: grid; gap: 16px; margin: 20px 0 8px; max-width: 760px; }
.try-field label, .try-pages label { display: block; font-weight: 600; margin-bottom: 6px; }
.try-form input[type=url], .try-form input[type=number] { font: inherit; color: var(--fg); background: var(--code);
  border: 1px solid var(--faint); border-radius: 12px; min-height: 48px; padding: 0 14px; width: 100%; }
.try-form input[type=number] { width: 120px; }
.try-form input:focus-visible { outline: 3px solid var(--accent); outline-offset: 2px; }
.try-hint, .try-privacy { color: var(--muted); font-size: 15px; margin: 6px 0 0; }
.try-error { color: var(--del); font-weight: 600; margin: 6px 0 0; }
.try-error:empty, .try-note:empty, .try-status:empty, .try-outcome:empty { display: none; }
.try-crawl { border: 1px solid var(--line); border-radius: 14px; padding: 8px 16px 14px; margin: 0; display: grid; gap: 8px; }
.try-crawl legend { padding: 0 6px; font-weight: 600; }
.try-check { display: inline-flex; align-items: center; gap: 10px; min-height: 44px; }
.try-check input { width: 22px; height: 22px; accent-color: var(--accent); }
.try-botframe { width: 300px; max-width: 100%; height: 72px; border: 0; color-scheme: normal; }
.try-botcheck:empty { display: none; }
.try-form button[disabled] { opacity: .6; cursor: progress; }
.try-status { font-weight: 600; }
.try-formula { margin: 16px 0 0; max-width: 760px; } .try-formula code { font-size: 1em; }
.try-how { margin: 8px 0 16px; } .try-how summary { cursor: pointer; font-weight: 600; min-height: 44px; display: flex; align-items: center; gap: 8px; list-style: none; }
.try-how summary::-webkit-details-marker { display: none; }
.try-how summary::before { content: "▸"; color: var(--accent); } .try-how[open] summary::before { content: "▾"; }
.try-disclaimer { color: var(--muted); font-size: 15px; max-width: 760px; margin: 0 0 16px; }
.try-results { margin-top: 24px; scroll-margin-top: 16px; }
.try-results-h { margin: 0 0 8px; font-size: 28px; width: fit-content; }
.try-results-h:focus { outline: 3px solid var(--accent); outline-offset: 4px; border-radius: 6px; }
.try-outcome { font-weight: 600; }
.try-summary { font-size: 20px; font-weight: 600; }
.try-wrap table { min-width: 900px; }
.try-narrow { display: none; }
.try-issues { margin: 0; padding: 0; list-style: none; font-size: 14px; } .try-issues li { white-space: nowrap; }
.try-narrow .try-issues, .try-narrow .try-none { margin: 0 0 6px; }
.try-wrap caption { text-align: left; padding: .6rem .8rem; color: var(--muted); font-size: 14px; }
.try-wrap .num { text-align: right; font-variant-numeric: tabular-nums; }
.try-sort { font: inherit; font-weight: 600; color: var(--fg); background: none; border: 0; padding: 4px 2px; min-height: 44px; cursor: pointer; text-align: left; white-space: nowrap; }
.try-sort::after { content: " ↕"; color: var(--muted); }
th[aria-sort=ascending] .try-sort::after { content: " ↑"; color: var(--fg); }
th[aria-sort=descending] .try-sort::after { content: " ↓"; color: var(--fg); }
.try-page { display: flex; gap: 12px; align-items: flex-start; font-weight: 400; }
.try-thumb { width: 160px; height: 100px; object-fit: cover; object-position: top; border: 1px solid var(--line); border-radius: 8px; background: var(--code); flex: none; }
.try-page-text { display: flex; flex-direction: column; min-width: 0; }
.try-title { font-weight: 600; overflow-wrap: anywhere; }
.try-url { overflow-wrap: anywhere; font-size: 14px; }
.try-score { font-size: 24px; font-weight: 700; }
.try-top { margin: 0; padding: 0; list-style: none; }
.try-top li { white-space: nowrap; }
.try-progress { display: flex; align-items: center; gap: 12px; flex-wrap: wrap; margin: 4px 0 8px; font-size: 15px; }
.try-progress label { font-weight: 600; }
.try-progress progress { appearance: none; width: min(360px, 100%); height: 12px; border: 0; border-radius: 6px; background: var(--code); overflow: hidden; }
.try-progress progress::-webkit-progress-bar { background: var(--code); border-radius: 6px; }
.try-progress progress::-webkit-progress-value { background: var(--accent); border-radius: 6px; transition: width .3s ease; }
.try-progress progress::-moz-progress-bar { background: var(--accent); border-radius: 6px; }
.try-running progress::-webkit-progress-value { background-image: linear-gradient(-45deg, rgba(255,255,255,.35) 25%, transparent 25% 50%, rgba(255,255,255,.35) 50% 75%, transparent 75%); background-size: 24px 24px; animation: try-stripes 1s linear infinite; }
.try-running progress::-moz-progress-bar { background-image: linear-gradient(-45deg, rgba(255,255,255,.35) 25%, transparent 25% 50%, rgba(255,255,255,.35) 50% 75%, transparent 75%); background-size: 24px 24px; animation: try-stripes 1s linear infinite; }
@keyframes try-stripes { to { background-position: 24px 0; } }
.try-spinner { display: inline-block; width: 18px; height: 18px; border-radius: 50%; border: 3px solid var(--line); border-top-color: var(--accent); animation: try-spin .9s linear infinite; vertical-align: middle; flex: none; }
.btn .try-spinner { border-color: color-mix(in srgb, currentColor 35%, transparent); border-top-color: currentColor; margin-right: 4px; }
@keyframes try-spin { to { transform: rotate(360deg); } }
.try-working { display: inline-flex; align-items: center; gap: 8px; color: var(--muted); }
.try-thumb-empty { display: block; }
.try-unscanned { color: var(--muted); }
.try-status.try-limit { border: 1px solid var(--line); border-left: 4px solid var(--accent); border-radius: 12px; padding: 10px 14px; background: var(--code); }
/* Reduced motion: site/theme.css stops every animation and transition; the spinner stands still as a
   ring with a filled quarter, and the words beside it stay. */
.try-detail { border-top: 1px solid var(--line); padding-top: 12px; margin-top: 16px; }
.try-detail h4 { margin: 0 0 4px; font-size: 20px; }
.try-meta { color: var(--muted); font-size: 15px; overflow-wrap: anywhere; }
.try-rules li { margin: 6px 0; overflow-wrap: anywhere; }
.try-frames { position: absolute; left: -10000px; top: 0; width: ${TRY.render.viewport.width}px; height: ${TRY.render.viewport.height}px; overflow: hidden; }
.try-frames iframe { border: 0; background: #fff; }
@media (max-width: 720px) {
  .try-intro h2 { font-size: 30px; }
  .try-wrap table { min-width: 0; width: 100%; }
  .try-wide { display: none; } .try-narrow { display: table-cell; }
  .try-wrap th, .try-wrap td { padding: 10px 8px; vertical-align: top; }
  .try-page { flex-direction: column; gap: 6px; }
  .try-thumb { width: 96px; height: 60px; }
  .try-score { font-size: 20px; }
}
`;

/** The inline module script: the form's first use loads /try/app.js. The script stays the form's
 *  only listener: it stops every native submit (also while the module loads) and hands each submit
 *  and change to the module, so an event that arrives during the load is not lost. A submit is
 *  acknowledged at once, before the module has loaded. */
export const TRY_SCRIPT = "const tf=document.getElementById('try-form');let tm;" +
  "const th=(e)=>{if(e.type==='submit'){e.preventDefault();if(tf.getAttribute('aria-busy')!=='true')document.getElementById('try-status').textContent='Starting…';}(tm??=import('/try/app.js')).then((m)=>m.attach(e)).catch((x)=>{" +
  "document.getElementById('try-status').textContent='Try now could not load: '+x.message;});};" +
  "tf.addEventListener('submit',th);tf.addEventListener('change',th);";
