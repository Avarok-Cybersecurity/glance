// Packs the tables into the binary transfer format the core decodes (schema/snapshot.json):
// magic, version, row counts, string table, then every column, little-endian. The strings are
// encoded into one buffer with encodeInto, and each column is converted to a typed array and
// copied in one call, instead of a TextEncoder array per string and a DataView write per value.
import { LAYOUT, MAGIC, VERSION, type Tables } from '../generated/snapshot.js';

const WIDTH = { u8: 1, u32: 4, i32: 4, str: 4 } as const;

/** Typed arrays copy as bytes in the platform's order; the format is little-endian. */
const LITTLE_ENDIAN = new Uint8Array(new Uint32Array([1]).buffer)[0] === 1;

function column(tables: Tables, table: keyof Tables, name: string): number[] {
  const t = tables[table] as unknown as Record<string, number[] | undefined>;
  const c = t[name];
  if (c === undefined) throw new Error(`glance collector: missing column ${table}.${name}`);
  return c;
}

/** The strings' UTF-8 bytes back to back, and count + 1 offsets into them. */
function encodeStrings(strings: readonly string[]): { text: Uint8Array; offsets: Uint32Array } {
  let units = 0;
  for (const s of strings) units += s.length;
  // A UTF-16 code unit encodes to at most 3 UTF-8 bytes (a surrogate pair, 2 units, to 4).
  const text = new Uint8Array(units * 3);
  const enc = new TextEncoder();
  const offsets = new Uint32Array(strings.length + 1);
  let at = 0;
  strings.forEach((s, i) => {
    at += enc.encodeInto(s, text.subarray(at)).written;
    offsets[i + 1] = at;
  });
  return { text: text.subarray(0, at), offsets };
}

const bytesOf = (a: Uint32Array | Int32Array): Uint8Array => new Uint8Array(a.buffer, a.byteOffset, a.byteLength);

export function pack(tables: Tables, strings: readonly string[]): Uint8Array {
  if (!LITTLE_ENDIAN) throw new Error('glance collector: the snapshot format needs a little-endian platform');
  const { text, offsets } = encodeStrings(strings);
  const rows = LAYOUT.map((l) => column(tables, l.table, l.columns[0][0]).length);
  let size = 8 + 4 * rows.length + 4 + offsets.byteLength + text.length;
  LAYOUT.forEach((l, i) => {
    for (const [, type] of l.columns) size += WIDTH[type] * (rows[i] as number);
  });
  const buf = new Uint8Array(size);
  const view = new DataView(buf.buffer);
  let at = 0;
  const u32 = (v: number): void => { view.setUint32(at, v, true); at += 4; };
  const bytes = (b: Uint8Array): void => { buf.set(b, at); at += b.length; };
  bytes(new TextEncoder().encode(MAGIC));
  u32(VERSION);
  rows.forEach(u32);
  u32(strings.length);
  bytes(bytesOf(offsets));
  bytes(text);
  LAYOUT.forEach((l, i) => {
    for (const [name, type] of l.columns) {
      const c = column(tables, l.table, name);
      if (c.length !== rows[i]) throw new Error(`glance collector: ragged column ${l.table}.${name}`);
      if (type === 'u8') bytes(Uint8Array.from(c));
      else bytes(bytesOf(type === 'i32' ? Int32Array.from(c) : Uint32Array.from(c)));
    }
  });
  if (at !== size) throw new Error('glance collector: packed size mismatch');
  return buf;
}
