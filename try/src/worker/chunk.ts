// Splitting a stored value into rows a Durable Object's SQLite storage accepts. Pure.

/** Bytes per stored row: below SQLite's 2 MB row limit in Durable Objects, with room for the key. */
export const CHUNK_BYTES = 1_000_000;

/** `bytes` as consecutive pieces of at most `size` bytes (one empty piece for no bytes). */
export function chunk(bytes: Uint8Array, size: number): Uint8Array[] {
  if (!Number.isInteger(size) || size < 1) throw new Error(`chunk size must be a positive integer, got ${size}`);
  if (bytes.length === 0) return [bytes];
  const out: Uint8Array[] = [];
  for (let at = 0; at < bytes.length; at += size) out.push(bytes.subarray(at, at + size));
  return out;
}
