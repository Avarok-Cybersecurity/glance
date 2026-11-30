// The snapshot transfer format (schema/snapshot.json; decoded by crates/glance-a11y/src/snapshot):
// magic, version, each table's row count, the string count, count + 1 byte offsets, the UTF-8
// text, then every column in LAYOUT order, all little-endian. The expected bytes here are
// written field by field from that description, independently of pack()'s bulk copies.
import { describe, expect, it } from 'vitest';
import { pack } from '../src/collector/pack.js';
import { LAYOUT, MAGIC, NONE, VERSION, createTables, type Tables } from '../src/generated/snapshot.js';

const WIDTH: Record<string, number> = { u8: 1, u32: 4, i32: 4, str: 4 };

function expected(tables: Tables, strings: readonly string[]): number[] {
  const out: number[] = [];
  const u32 = (v: number): void => { const x = v >>> 0; out.push(x & 255, (x >>> 8) & 255, (x >>> 16) & 255, (x >>> 24) & 255); };
  for (const ch of MAGIC) out.push(ch.charCodeAt(0));
  u32(VERSION);
  const cols = (t: string): Record<string, number[]> => (tables as unknown as Record<string, Record<string, number[]>>)[t] ?? {};
  for (const l of LAYOUT) u32((cols(l.table)[l.columns[0][0]] ?? []).length);
  u32(strings.length);
  const bytes = strings.map((s) => [...new TextEncoder().encode(s)]);
  let off = 0;
  u32(0);
  for (const b of bytes) { off += b.length; u32(off); }
  for (const b of bytes) out.push(...b);
  for (const l of LAYOUT) {
    for (const [name, type] of l.columns) {
      for (const v of cols(l.table)[name] ?? []) {
        if (WIDTH[type] === 1) out.push(v & 255); else u32(v);
      }
    }
  }
  return out;
}

function sample(): { tables: Tables; strings: string[] } {
  const t = createTables();
  const strings = ['html', 'é中😀', '', 'a\u0000b', 'x'.repeat(70000)];
  for (let i = 0; i < 3; i++) {
    for (const [name, type] of LAYOUT[0]?.columns ?? []) {
      const col = (t.nodes as unknown as Record<string, number[]>)[name] as number[];
      col.push(type === 'u8' ? (i * 97) % 256 : type === 'i32' ? -1 - i : type === 'str' ? i : [NONE, 0, 0xfffffffe][i] as number);
    }
  }
  t.attrs.name.push(1, 4);
  t.attrs.value.push(2, 3);
  t.roots.host.push(NONE);
  t.document.title.push(0);
  return { tables: t, strings };
}

describe('pack', () => {
  it('writes the transfer format byte for byte', () => {
    const { tables, strings } = sample();
    expect([...pack(tables, strings)]).toEqual(expected(tables, strings));
  });
  it('packs empty tables and no strings', () => {
    const t = createTables();
    expect([...pack(t, [])]).toEqual(expected(t, []));
  });
  it('rejects a ragged table', () => {
    const { tables, strings } = sample();
    tables.nodes.parent.pop();
    expect(() => pack(tables, strings)).toThrow(/ragged column nodes.parent/);
  });
});
