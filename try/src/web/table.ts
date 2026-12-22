// The results: one row per scanned page in a real table (row headers, column headers whose
// buttons sort, aria-sort on the sorted column), a details section per page that each row links
// to, and the site score above the table.
import { TRY, type Impact } from '../core/config.js';
import { siteScore, type PageScore } from '../core/score.js';
import type { RuleOutcome } from '../core/types.js';
import { h } from './dom.js';

export interface Row {
  order: number;
  url: string;
  title: string;
  thumbnail: string;
  score: PageScore;
  violations: readonly RuleOutcome[];
  elements: number;
}

export type SortKey = 'order' | 'page' | 'score' | Impact;

const isImpact = (v: string): v is Impact => Object.hasOwn(TRY.weights, v);
function sortKey(value: string | undefined): SortKey {
  if (value === 'order' || value === 'page' || value === 'score') return value;
  if (value !== undefined && isImpact(value)) return value;
  throw new Error(`unknown sort column "${value ?? ''}"`);
}
type Direction = 'ascending' | 'descending';

const IMPACTS: readonly Impact[] = ['critical', 'serious', 'moderate', 'minor'];

const value = (r: Row, key: SortKey): string | number | null =>
  key === 'order' ? r.order : key === 'page' ? (r.title || r.url).toLowerCase() : key === 'score' ? r.score.score : r.score.counts[key];

/** Stable sort; pages without a score go last in both directions. */
export function sortRows(rows: readonly Row[], key: SortKey, dir: Direction): Row[] {
  const sign = dir === 'ascending' ? 1 : -1;
  return [...rows].sort((a, b) => {
    const x = value(a, key);
    const y = value(b, key);
    if (x === null || y === null) return x === y ? a.order - b.order : x === null ? 1 : -1;
    return (x < y ? -sign : x > y ? sign : 0) || a.order - b.order;
  });
}

const label = (r: Row): string => r.title || r.url;
const detailsId = (r: Row): string => `try-page-${r.order}`;
const scoreText = (s: number | null): string => (s === null ? 'No score' : String(s));

function rowElement(r: Row): HTMLTableRowElement {
  const thumb = h('img', {
    src: r.thumbnail, alt: `Thumbnail of ${label(r)} (${r.url})`, width: '160', height: '100', loading: 'lazy', decoding: 'async', class: 'try-thumb',
  });
  const page = h('th', { scope: 'row' }, h('div', { class: 'try-page' }, thumb,
    h('div', { class: 'try-page-text' }, h('span', { class: 'try-title' }, label(r)), h('a', { href: r.url, rel: 'nofollow noopener noreferrer', class: 'try-url' }, r.url))));
  const top = r.score.topRules.length === 0
    ? h('span', { class: 'try-none' }, 'None')
    : h('ul', { class: 'try-top' }, ...r.score.topRules.map((t) => h('li', {}, h('code', {}, t.id), ` ${t.nodes}×`)));
  const details = (): HTMLElement => h('a', { href: `#${detailsId(r)}` }, 'Details', h('span', { class: 'sr' }, ` for ${label(r)}`));
  // Narrow screens show one Issues cell in place of the four impact columns, top rules and details
  // (try-wide); the CSS shows one set or the other, so the table always has one consistent set of columns.
  const found = IMPACTS.filter((i) => r.score.counts[i] > 0);
  const issues = h('td', { class: 'try-narrow' },
    found.length === 0 ? h('p', { class: 'try-none' }, 'No violations')
      : h('ul', { class: 'try-issues' }, ...found.map((i) => h('li', {}, `${r.score.counts[i]} ${i}`))),
    details());
  return h('tr', {}, page,
    h('td', { class: 'num' }, h('span', { class: 'try-score' }, scoreText(r.score.score))),
    ...IMPACTS.map((i) => h('td', { class: 'num try-wide' }, String(r.score.counts[i]))),
    h('td', { class: 'try-wide' }, top),
    h('td', { class: 'try-wide' }, details()),
    issues);
}

function detailsElement(r: Row): HTMLElement {
  const hid = `${detailsId(r)}-h`;
  const rules = r.violations.length === 0
    ? h('p', {}, 'glance found no violations on this page.')
    : h('ul', { class: 'try-rules' }, ...r.violations.map((v) => h('li', {},
      h('strong', {}, v.help), ' ', h('code', {}, v.id), ` · ${v.impact ?? 'impact not reported'} · ${v.nodes.length} element${v.nodes.length === 1 ? '' : 's'} · `,
      h('a', { href: v.helpUrl, rel: 'noopener' }, 'About this rule', h('span', { class: 'sr' }, ` (${v.id})`)))));
  return h('section', { class: 'try-detail', id: detailsId(r), 'aria-labelledby': hid },
    h('h4', { id: hid }, label(r)),
    h('p', { class: 'try-meta' }, `${r.url} · score ${scoreText(r.score.score)} · ${r.elements.toLocaleString('en-US')} elements checked · ${r.score.incompleteNodes} to review by hand`),
    rules);
}

export class ResultsTable {
  #rows: Row[] = [];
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
    this.#rows = [];
    this.#key = 'order';
    this.#dir = 'ascending';
    this.details.replaceChildren();
    this.render();
  }

  add(row: Row): void {
    this.#rows.push(row);
    this.details.append(detailsElement(row));
    this.render();
  }

  get count(): number {
    return this.#rows.length;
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
    body.replaceChildren(...sortRows(this.#rows, this.#key, this.#dir).map(rowElement));
    for (const th of this.table.querySelectorAll<HTMLTableCellElement>('thead th[data-key]')) {
      if (th.dataset.key === this.#key) th.setAttribute('aria-sort', this.#dir);
      else th.removeAttribute('aria-sort');
    }
    const site = siteScore(this.#rows.map((r) => r.score));
    const scored = this.#rows.filter((r) => r.score.score !== null).length;
    this.summary.textContent = this.#rows.length === 0 ? ''
      : site === null ? 'No page had any checked elements, so there is no site score.'
        : `Site score ${site}: the mean of ${scored} page score${scored === 1 ? '' : 's'}.`;
  }
}
