// Check data from the core may hold keys whose value is JavaScript `undefined` (present, but
// without a value), as the reference's data objects do. JSON cannot say that, so the core
// writes `{ [UNDEFINED_KEY]: true }` for such a value (crates/glance-a11y/src/engine/rule.rs,
// which must use the same key) and this module turns each one back into `undefined`.
export const UNDEFINED_KEY = '$glance:undefined';

function isMarker(v: unknown): boolean {
  if (typeof v !== 'object' || v === null || Array.isArray(v)) return false;
  const keys = Object.keys(v);
  return keys.length === 1 && keys[0] === UNDEFINED_KEY && (v as Record<string, unknown>)[UNDEFINED_KEY] === true;
}

/** `data` with every undefined marker replaced by `undefined`, at any depth. */
export function restoreUndefined(data: unknown): unknown {
  if (isMarker(data)) return undefined;
  if (Array.isArray(data)) return data.map(restoreUndefined);
  if (typeof data !== 'object' || data === null) return data;
  const out: Record<string, unknown> = {};
  for (const [k, v] of Object.entries(data)) out[k] = restoreUndefined(v);
  return out;
}
