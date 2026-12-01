// Generates the Rust and TypeScript views of schema/snapshot.json and schema/styles.json.
// Usage: node scripts/gen-schema.mjs [--check]
import { Outputs, banner, pascal, readJson, rustStr, snake } from './lib/gen-util.mjs';
import { rustStyleGroups } from './lib/gen-style-groups.mjs';
import { rustStyles } from './lib/gen-styles.mjs';

const snap = readJson('schema/snapshot.json');
const styles = readJson('schema/styles.json');
const out = new Outputs('gen-schema.mjs');
const RS = 'crates/glance-a11y/src/generated';
const TS = 'js/src/generated';
const rsBanner = banner('scripts/gen-schema.mjs', 'schema/snapshot.json and schema/styles.json', '//!');
const tsBanner = banner('scripts/gen-schema.mjs', 'schema/snapshot.json and schema/styles.json', '//');

const RUST_TYPE = { u8: 'u8', u32: 'u32', i32: 'i32', str: 'u32' };
const READER = { u8: 'u8s', u32: 'u32s', i32: 'i32s', str: 'u32s' };

/** One struct per table, with its decoder and row count. */
function rustTableStructs() {
  const tables = snap.tables.map((t) => {
    const name = `${pascal(t.name)}Table`;
    const fields = t.columns.map(
      (c) => `    /// ${c.doc}${c.type === 'str' ? ' (string id)' : ''}\n    pub ${snake(c.name)}: Vec<${RUST_TYPE[c.type]}>,`,
    );
    const decode = t.columns.map((c) => `${snake(c.name)}: r.${READER[c.type]}(rows)?,`);
    const lens = t.columns.map((c) => `self.${snake(c.name)}.len()`);
    return `/// ${t.doc}
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ${name} {
${fields.join('\n')}
}

impl ${name} {
    /// Reads every column of \`rows\` rows, in schema order.
    pub fn decode(r: &mut Reader<'_>, rows: usize) -> Result<Self, DecodeError> {
        Ok(Self { ${decode.join(' ')} })
    }
    /// Number of rows; fails when the columns disagree.
    pub fn rows(&self) -> Result<usize, DecodeError> {
        let lens = [${lens.join(', ')}];
        let n = lens[0];
        if lens.iter().all(|&l| l == n) { Ok(n) } else { Err(DecodeError::Ragged(${rustStr(t.name)})) }
    }
}`;
  });
  return tables;
}

/** The per-table structs live in snapshot_tables.rs; this file re-exports them. */
function rustSnapshot() {
  const consts = [
    `pub const MAGIC: [u8; 4] = *b${rustStr(snap.magic)};`,
    `pub const VERSION: u32 = ${snap.version};`,
    `/// The "no row" value of u32 and string-id columns.`,
    `pub const NONE: u32 = u32::MAX;`,
    ...Object.entries(snap.nodeKinds).map(([k, v]) => `pub const KIND_${k.toUpperCase()}: u8 = ${v};`),
    ...Object.entries(snap.namespaces).map(([k, v]) => `pub const NS_${k.toUpperCase()}: u8 = ${v};`),
  ];
  const names = snap.tables.map((t) => `${pascal(t.name)}Table`);
  const fields = snap.tables.map((t) => `    pub ${snake(t.name)}: ${pascal(t.name)}Table,`);
  const counts = snap.tables.map((t, i) => `let ${snake(t.name)}_rows = counts[${i}];`);
  const decodes = snap.tables.map((t) => `${snake(t.name)}: ${pascal(t.name)}Table::decode(r, ${snake(t.name)}_rows)?,`);
  return `${rsBanner}
use serde::Deserialize;

pub use super::snapshot_tables::{${names.join(', ')}};
use crate::snapshot::decode::{DecodeError, Reader};

${consts.join('\n')}

/// Number of tables, and so of row counts in the header.
pub const TABLE_COUNT: usize = ${snap.tables.length};

/// Every table of the snapshot.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tables {
${fields.join('\n')}
}

impl Tables {
    /// Reads the tables given the row counts from the header (schema order).
    pub fn decode(r: &mut Reader<'_>, counts: [usize; TABLE_COUNT]) -> Result<Self, DecodeError> {
        ${counts.join(' ')}
        Ok(Self { ${decodes.join(' ')} })
    }
}
`;
}

function tsSnapshot() {
  const consts = [
    `export const MAGIC = ${JSON.stringify(snap.magic)};`,
    `export const VERSION = ${snap.version};`,
    `export const NONE = ${snap.none};`,
    ...Object.entries(snap.nodeKinds).map(([k, v]) => `export const KIND_${k.toUpperCase()} = ${v};`),
    ...Object.entries(snap.namespaces).map(([k, v]) => `export const NS_${k.toUpperCase()} = ${v};`),
  ];
  const ifaces = snap.tables.map((t) => {
    const cols = t.columns.map((c) => `  /** ${c.doc} */\n  ${c.name}: number[];`);
    return `export interface ${pascal(t.name)}Columns {\n${cols.join('\n')}\n}`;
  });
  const tablesIface = snap.tables.map((t) => `  ${t.name}: ${pascal(t.name)}Columns;`);
  const create = snap.tables.map(
    (t) => `    ${t.name}: { ${t.columns.map((c) => `${c.name}: []`).join(', ')} },`,
  );
  const layout = snap.tables.map(
    (t) => `  { table: '${t.name}', columns: [${t.columns.map((c) => `['${c.name}', '${c.type}']`).join(', ')}] },`,
  );
  const nodeReads = snap.tables[0].columns.filter((c) => c.read);
  const nodeValue = (c, v) => (c.type === 'str' ? `internOrNone(${v}, intern)` : v);
  const elementRead = nodeReads.map((c) => `  t.${c.name}.push(${nodeValue(c, c.read)});`);
  const textRead = nodeReads.map((c) => `  t.${c.name}.push(${c.type === 'str' ? 'NONE' : c.textValue});`);
  const docCols = snap.tables.find((t) => t.name === 'document').columns;
  const docRead = docCols.map((c) => `  t.${c.name}.push(${c.type === 'str' ? `intern(${c.read})` : c.read});`);
  return `${tsBanner}
${consts.join('\n')}

${ifaces.join('\n\n')}

export interface Tables {
${tablesIface.join('\n')}
}

export type ColumnType = 'u8' | 'u32' | 'i32' | 'str';
export interface TableLayout { table: keyof Tables; columns: ReadonlyArray<readonly [string, ColumnType]> }

/** Tables and columns in transfer order. */
export const LAYOUT: readonly TableLayout[] = [
${layout.join('\n')}
];

export function createTables(): Tables {
  return {
${create.join('\n')}
  };
}

const internOrNone = (v: string | null, intern: (s: string) => number): number =>
  v === null ? NONE : intern(v);

/** Appends the schema's DOM-read node columns for an element (string reads may be null). */
export function readElementProps(el: Element, t: NodesColumns, intern: (s: string) => number): void {
${elementRead.join('\n')}
}

/** Appends the schema's documented text-node values of the DOM-read node columns. */
export function readTextProps(t: NodesColumns): void {
${textRead.join('\n')}
}

/** Appends the document row. */
export function readDocument(document: Document, t: DocumentColumns, intern: (s: string) => number): void {
${docRead.join('\n')}
}
`;
}

function tsStyles() {
  const names = styles.properties.map((p) => `  ${JSON.stringify(p.name)},`);
  const groups = styles.groups.map((g) => `  /** ${g.doc} */\n  ${JSON.stringify(styles.properties.filter((p) => p.group === g.name).map((p) => p.name))},`);
  return `${tsBanner}
/** Computed-style properties the core reads, in transfer order. */
export const STYLE_PROPERTIES: readonly string[] = [
${names.join('\n')}
];

/** The groups the host reads them in, by group code (StyleGroup in the core). */
export const STYLE_GROUPS: readonly (readonly string[])[] = [
${groups.join('\n')}
];
`;
}

out.add(`${RS}/snapshot_columns.rs`, rustSnapshot());
out.add(`${RS}/snapshot_tables.rs`, `${rsBanner}
use alloc::vec::Vec;
use serde::Deserialize;

use crate::snapshot::decode::{DecodeError, Reader};

${rustTableStructs().join('\n\n')}
`);
const rs = rustStyles(styles, rsBanner);
out.add(`${RS}/style_keywords.rs`, rs.keywords);
out.add(`${RS}/style_row.rs`, rs.row);
const groups = rustStyleGroups(styles, rsBanner);
out.add(`${RS}/style_groups/mod.rs`, groups.main);
out.add(`${RS}/style_groups/access.rs`, groups.access);
out.add(`${RS}/style_groups/read.rs`, groups.read);
for (const g of groups.structs) out.add(`${RS}/style_groups/${g.name}.rs`, g.src);
out.add(`${TS}/snapshot.ts`, tsSnapshot());
out.add(`${TS}/styles.ts`, tsStyles());
out.finish();
