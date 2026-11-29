// Dumps a snapshot with eager host answers as JSON (conformance/snapshots/*.json), so the core
// can be tested in Rust without a browser (crates/glance-a11y/tests/recorded.rs replays it).
import { STYLE_PROPERTIES } from '../generated/styles.js';
import type { PageHost } from '../host/host.js';
import { STYLE_SEPARATOR } from '../host/host.js';
import type { Collected } from './walk.js';
import { KIND_ELEMENT } from '../generated/snapshot.js';

export interface Recording {
  strings: string[];
  tables: Collected['tables'];
  host: {
    styles: Record<number, string[]>;
    borderBox: Record<number, number[]>;
    viewport: number[];
  };
}

export function record(c: Collected, host: PageHost): Recording {
  const styles: Record<number, string[]> = {};
  const borderBox: Record<number, number[]> = {};
  c.tables.nodes.kind.forEach((kind, row) => {
    if (kind !== KIND_ELEMENT) return;
    const values = host.styles(row, 0).split(STYLE_SEPARATOR);
    if (values.length !== STYLE_PROPERTIES.length) throw new Error('glance record: style count');
    styles[row] = values;
    borderBox[row] = host.borderBox(row);
  });
  return { strings: c.strings, tables: c.tables, host: { styles, borderBox, viewport: host.viewport() } };
}
