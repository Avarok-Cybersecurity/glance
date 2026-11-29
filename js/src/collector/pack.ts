// Packs the tables into the binary transfer format the core decodes (schema/snapshot.json):
// magic, version, row counts, string table, then every column, little-endian.
import { LAYOUT, MAGIC, VERSION, type Tables } from '../generated/snapshot.js';

const WIDTH = { u8: 1, u32: 4, i32: 4, str: 4 } as const;

function column(tables: Tables, table: keyof Tables, name: string): number[] {
  const t = tables[table] as unknown as Record<string, number[] | undefined>;
  const c = t[name];
  if (c === undefined) throw new Error(`glance collector: missing column ${table}.${name}`);
  return c;
}

export function pack(tables: Tables, strings: readonly string[]): Uint8Array {
  const enc = new TextEncoder();
  const bytes = strings.map((s) => enc.encode(s));
  const textLen = bytes.reduce((n, b) => n + b.length, 0);
  const rows = LAYOUT.map((l) => column(tables, l.table, l.columns[0][0]).length);
  let size = 8 + 4 * rows.length + 4 + 4 * (strings.length + 1) + textLen;
  LAYOUT.forEach((l, i) => {
    for (const [, type] of l.columns) size += WIDTH[type] * rows[i];
  });
  const buf = new Uint8Array(size);
  const view = new DataView(buf.buffer);
  let at = 0;
  const u32 = (v: number): void => { view.setUint32(at, v, true); at += 4; };
  buf.set(enc.encode(MAGIC), 0);
  at = 4;
  u32(VERSION);
  rows.forEach(u32);
  u32(strings.length);
  let off = 0;
  u32(0);
  for (const b of bytes) { off += b.length; u32(off); }
  for (const b of bytes) { buf.set(b, at); at += b.length; }
  LAYOUT.forEach((l, i) => {
    for (const [name, type] of l.columns) {
      const c = column(tables, l.table, name);
      if (c.length !== rows[i]) throw new Error(`glance collector: ragged column ${l.table}.${name}`);
      if (type === 'u8') { buf.set(c, at); at += c.length; continue; }
      for (const v of c) {
        if (type === 'i32') view.setInt32(at, v, true); else view.setUint32(at, v, true);
        at += 4;
      }
    }
  });
  if (at !== size) throw new Error('glance collector: packed size mismatch');
  return buf;
}
