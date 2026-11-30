// `after` steps of built-in checks: they compare nodes across every frame of a run, so they run
// where partial results are finished (finish.ts), never in the core, which sees one document.
import type { AfterFn, AfterResult } from '../api/custom-types.js';

/** unique-frame-title: frames whose normalised titles (the data) match cannot be told apart. */
function uniqueFrameTitle(results: AfterResult[]): AfterResult[] {
  const count = new Map<unknown, number>();
  for (const r of results) count.set(r.data, (count.get(r.data) ?? 0) + 1);
  for (const r of results) {
    if ((count.get(r.data) ?? 0) > 1) r.result = undefined;
  }
  return results;
}

/** header-present (bypass): a heading in any document of the page is a heading of the page, so
 * when one document has one every result passes (differential bypass/35-40, facts/names). */
function headerPresent(results: AfterResult[]): AfterResult[] {
  if (results.some((r) => r.result === true)) for (const r of results) r.result = true;
  return results;
}

export const BUILTIN_AFTER: ReadonlyMap<string, AfterFn> = new Map([
  ['unique-frame-title', uniqueFrameTitle],
  ['header-present', headerPresent],
]);
