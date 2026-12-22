// The results table's rows, as data: a row appears when its page is queued and is filled in place
// when the page is scanned, or marked as not scanned. Pure, so its rules are unit-tested.
import { TRY, type Impact } from '../core/config.js';
import type { PageScore } from '../core/score.js';
import type { RuleOutcome } from '../core/types.js';

export interface Scanned {
  kind: 'done';
  title: string;
  thumbnail: string;
  score: PageScore;
  violations: readonly RuleOutcome[];
  elements: number;
}

export type RowState = { kind: 'queued' } | { kind: 'scanning' } | Scanned | { kind: 'unscanned'; reason: string };

export interface Row {
  /** Queue order: the order rows appeared in, and the table's order until a column is sorted. */
  order: number;
  /** The page's address: as queued, then where the cloud browser ended up. */
  url: string;
  state: RowState;
}

export type SortKey = 'order' | 'page' | 'score' | Impact;
export type Direction = 'ascending' | 'descending';

const isImpact = (v: string): v is Impact => Object.hasOwn(TRY.weights, v);
export function sortKey(value: string | undefined): SortKey {
  if (value === 'order' || value === 'page' || value === 'score') return value;
  if (value !== undefined && isImpact(value)) return value;
  throw new Error(`unknown sort column "${value ?? ''}"`);
}

export const pending = (r: Row): boolean => r.state.kind === 'queued' || r.state.kind === 'scanning';
export const label = (r: Row): string => (r.state.kind === 'done' && r.state.title) || r.url;

function value(r: Row, key: SortKey): string | number | null {
  if (key === 'order') return r.order;
  if (key === 'page') return label(r).toLowerCase();
  if (r.state.kind !== 'done') return null;
  return key === 'score' ? r.state.score.score : r.state.score.counts[key];
}

/** Stable sort; rows without a value (no score yet, or none) go last in both directions. */
export function sortRows(rows: readonly Row[], key: SortKey, dir: Direction): Row[] {
  const sign = dir === 'ascending' ? 1 : -1;
  return [...rows].sort((a, b) => {
    const x = value(a, key);
    const y = value(b, key);
    if (x === null || y === null) return x === y ? a.order - b.order : x === null ? 1 : -1;
    return (x < y ? -sign : x > y ? sign : 0) || a.order - b.order;
  });
}

export interface Progress {
  /** Pages scanned (the bar's value) of the pages listed (its maximum). */
  value: number;
  max: number;
  text: string;
}

/** The progress bar: only scanned pages fill it; pages not scanned are counted in words, with their
 *  reason when they share one. */
export function progressOf(rows: readonly Row[]): Progress {
  const scanned = rows.filter((r) => r.state.kind === 'done').length;
  const reasons = rows.flatMap((r) => (r.state.kind === 'unscanned' ? [r.state.reason] : []));
  const page = rows.length === 1 ? 'page' : 'pages';
  let text = `${scanned} of ${rows.length} ${page} scanned`;
  if (reasons.length > 0) {
    const shared = reasons.every((x) => x === reasons[0]) ? ` (${reasons[0]})` : '';
    text += `; ${reasons.length} not scanned${shared}`;
  }
  return { value: scanned, max: Math.max(rows.length, 1), text };
}

/** The rows of one run, keyed by the address each was queued under. */
export class Rows {
  readonly #rows = new Map<string, Row>();

  get all(): Row[] {
    return [...this.#rows.values()];
  }

  /** Adds a queued row; a page already listed is left as it is. */
  queue(url: string): boolean {
    if (this.#rows.has(url)) return false;
    this.#rows.set(url, { order: this.#rows.size + 1, url, state: { kind: 'queued' } });
    return true;
  }

  set(url: string, state: RowState, finalUrl: string): Row {
    const row = this.#rows.get(url);
    if (row === undefined) throw new Error(`no row was queued for ${url}`);
    if (!pending(row)) throw new Error(`the row for ${url} is already ${row.state.kind}`);
    row.state = state;
    row.url = finalUrl;
    return row;
  }

  /** Marks every row still waiting or in progress as not scanned, for `reason`. */
  stopPending(reason: string): void {
    for (const row of this.#rows.values()) if (pending(row)) row.state = { kind: 'unscanned', reason };
  }

  get size(): number {
    return this.#rows.size;
  }

  /** Rows whose page is scanned or marked not scanned: the progress of the run. */
  get finished(): number {
    return this.all.filter((r) => !pending(r)).length;
  }

  get scanned(): Row[] {
    return this.all.filter((r) => r.state.kind === 'done');
  }

  clear(): void {
    this.#rows.clear();
  }
}
