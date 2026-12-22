// The results: one row per page in a real table (row headers, column headers whose buttons sort,
// aria-sort on the sorted column). A row appears when its page is queued, with a spinner, and is
// filled in place when the page is scanned; a details section per scanned page, which its row
// links to; and the site score above the table.
import type { Impact } from '../core/config.js';
import { siteScore } from '../core/score.js';
import { h } from './dom.js';
import { label, pending, sortKey, sortRows, Rows, type Direction, type Row, type RowState, type Scanned, type SortKey } from './rows.js';

const IMPACTS: readonly Impact[] = ['critical', 'serious', 'moderate', 'minor'];
const detailsId = (r: Row): string => `try-page-${r.order}`;
const scoreText = (s: number | null): string => (s === null ? 'No score' : String(s));
const WAITING = { queued: 'Waiting', scanning: 'Scanning' } as const;

/** A spinner, hidden from assistive technology, with its words beside it for everyone. */
const working = (kind: 'queued' | 'scanning'): HTMLElement =>
  h('span', { class: 'try-working' }, h('span', { class: 'try-spinner', 'aria-hidden': 'true' }), WAITING[kind]);

function pageCell(r: Row): HTMLTableCellElement {
  const thumb = r.state.kind === 'done'
    ? h('img', { src: r.state.thumbnail, alt: `Thumbnail of ${label(r)} (${r.url})`, width: '160', height: '100', loading: 'lazy', decoding: 'async', class: 'try-thumb' })
    : h('span', { class: 'try-thumb try-thumb-empty' }, pending(r) ? h('span', { class: 'try-spinner', 'aria-hidden': 'true' }) : null);
  return h('th', { scope: 'row' }, h('div', { class: 'try-page' }, thumb,
    // A page without a title yet is named by its address alone, not twice.
    h('div', { class: 'try-page-text' }, label(r) === r.url ? null : h('span', { class: 'try-title' }, label(r)), h('a', { href: r.url, rel: 'nofollow noopener noreferrer', class: 'try-url' }, r.url))));
}

function doneCells(r: Row, s: Scanned): HTMLTableCellElement[] {
  const details = (): HTMLElement => h('a', { href: `#${detailsId(r)}` }, 'Details', h('span', { class: 'sr' }, ` for ${label(r)}`));
  const top = s.score.topRules.length === 0
    ? h('span', { class: 'try-none' }, 'None')
    : h('ul', { class: 'try-top' }, ...s.score.topRules.map((t) => h('li', {}, h('code', {}, t.id), ` ${t.nodes}×`)));
  // Narrow screens show one Issues cell in place of the four impact columns, top rules and details
  // (try-wide); the CSS shows one set or the other, so the table always has one consistent set of columns.
  const found = IMPACTS.filter((i) => s.score.counts[i] > 0);
  return [
    h('td', { class: 'num' }, h('span', { class: 'try-score' }, scoreText(s.score.score))),
    ...IMPACTS.map((i) => h('td', { class: 'num try-wide' }, String(s.score.counts[i]))),
    h('td', { class: 'try-wide' }, top),
    h('td', { class: 'try-wide' }, details()),
    h('td', { class: 'try-narrow' },
      found.length === 0 ? h('p', { class: 'try-none' }, 'No violations')
        : h('ul', { class: 'try-issues' }, ...found.map((i) => h('li', {}, `${s.score.counts[i]} ${i}`))),
      details()),
  ];
}

/** Cells of a row that has no results: a spinner while it waits, or why it was not scanned. */
function emptyCells(state: Exclude<RowState, Scanned>): HTMLTableCellElement[] {
  const note = state.kind === 'unscanned' ? h('span', { class: 'try-unscanned' }, `Not scanned: ${state.reason}`) : working(state.kind);
  return [
    h('td', { class: 'num' }, state.kind === 'unscanned' ? '—' : h('span', { class: 'try-spinner try-spinner-lg', 'aria-hidden': 'true' })),
    ...IMPACTS.map(() => h('td', { class: 'num try-wide' }, '')),
    h('td', { class: 'try-wide', colspan: '2' }, note),
    h('td', { class: 'try-narrow' }, note.cloneNode(true)),
  ];
}

function rowElement(r: Row): HTMLTableRowElement {
  const cells = r.state.kind === 'done' ? doneCells(r, r.state) : emptyCells(r.state);
  return h('tr', pending(r) ? { 'aria-busy': 'true', class: 'try-pending' } : {}, pageCell(r), ...cells);
}

function detailsElement(r: Row, s: Scanned): HTMLElement {
  const hid = `${detailsId(r)}-h`;
  const rules = s.violations.length === 0
    ? h('p', {}, 'glance found no violations on this page.')
    : h('ul', { class: 'try-rules' }, ...s.violations.map((v) => h('li', {},
      h('strong', {}, v.help), ' ', h('code', {}, v.id), ` · ${v.impact ?? 'impact not reported'} · ${v.nodes.length} element${v.nodes.length === 1 ? '' : 's'} · `,
      h('a', { href: v.helpUrl, rel: 'noopener' }, 'About this rule', h('span', { class: 'sr' }, ` (${v.id})`)))));
  return h('section', { class: 'try-detail', id: detailsId(r), 'aria-labelledby': hid },
    h('h4', { id: hid }, label(r)),
    h('p', { class: 'try-meta' }, `${r.url} · score ${scoreText(s.score.score)} · ${s.elements.toLocaleString('en-US')} elements checked · ${s.score.incompleteNodes} to review by hand`),
    rules);
}

export class ResultsTable {
  readonly rows = new Rows();
  #key: SortKey = 'order';
  #dir: Direction = 'ascending';

  constructor(
    private readonly table: HTMLTableElement,
    private readonly details: HTMLElement,
    private readonly summary: HTMLElement,
  ) {
    for (const th of table.querySelectorAll<HTMLTableCellElement>('thead th[data-key]')) {
      const button = th.querySelector('button');
      if (button === null) throw new Error('a sortable column header has no button');
      const key = sortKey(th.dataset.key);
      button.addEventListener('click', () => this.sortBy(key));
    }
  }

  clear(): void {
    this.rows.clear();
    this.#key = 'order';
    this.#dir = 'ascending';
    this.details.replaceChildren();
    this.render();
  }

  /** Shows the table as working (aria-busy) or settled. */
  busy(on: boolean): void {
    this.table.setAttribute('aria-busy', String(on));
  }

  queue(url: string): void {
    if (this.rows.queue(url)) this.render();
  }

  set(url: string, state: RowState, finalUrl: string): void {
    const row = this.rows.set(url, state, finalUrl);
    if (state.kind === 'done') this.details.append(detailsElement(row, state));
    this.render();
  }

  stopPending(reason: string): void {
    this.rows.stopPending(reason);
    this.render();
  }

  /** The same column again reverses the order; a new column starts ascending, scores descending. */
  sortBy(key: SortKey): void {
    if (this.#key === key) this.#dir = this.#dir === 'ascending' ? 'descending' : 'ascending';
    else this.#dir = key === 'page' ? 'ascending' : 'descending';
    this.#key = key;
    this.render();
  }

  private render(): void {
    const body = this.table.tBodies[0];
    if (body === undefined) throw new Error('the results table has no body');
    body.replaceChildren(...sortRows(this.rows.all, this.#key, this.#dir).map(rowElement));
    for (const th of this.table.querySelectorAll<HTMLTableCellElement>('thead th[data-key]')) {
      if (th.dataset.key === this.#key) th.setAttribute('aria-sort', this.#dir);
      else th.removeAttribute('aria-sort');
    }
    const scanned = this.rows.scanned.flatMap((r) => (r.state.kind === 'done' ? [r.state.score] : []));
    const site = siteScore(scanned);
    const scored = scanned.filter((s) => s.score !== null).length;
    this.summary.textContent = scanned.length === 0 ? ''
      : site === null ? 'No page had any checked elements, so there is no site score.'
        : `Site score ${site}: the mean of ${scored} page score${scored === 1 ? '' : 's'}.`;
  }
}
