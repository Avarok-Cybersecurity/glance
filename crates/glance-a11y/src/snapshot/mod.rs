//! The arena: struct-of-arrays over node rows, decoded from the collector's buffer
//! (schema/snapshot.json), plus links derived once at load.

pub mod decode;
mod strings;
mod tree;
mod validate;

use alloc::vec;
use alloc::vec::Vec;

pub use decode::DecodeError;
pub use strings::StringTable;
pub use tree::CheckState;

use crate::generated::snapshot_columns::{MAGIC, NONE, TABLE_COUNT, Tables, VERSION};
use decode::Reader;

/// A node row of the flattened tree. Row 0 is the root element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(pub u32);

impl NodeId {
    pub fn idx(self) -> usize {
        self.0 as usize
    }
}

/// The decoded snapshot. Immutable for the whole run.
#[derive(Debug, Clone)]
pub struct Snapshot {
    tables: Tables,
    strings: StringTable,
    first_child: Vec<u32>,
    next_sibling: Vec<u32>,
}

impl Snapshot {
    /// Decodes the binary transfer format written by the collector.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut r = Reader::new(bytes);
        if r.take(4)? != MAGIC || r.u32()? != VERSION {
            return Err(DecodeError::Header);
        }
        let mut counts = [0usize; TABLE_COUNT];
        for c in &mut counts {
            *c = r.u32()? as usize;
        }
        let strings = StringTable::decode(&mut r)?;
        let tables = Tables::decode(&mut r, counts)?;
        r.finish()?;
        Self::from_parts(tables, strings)
    }

    /// Builds a snapshot from decoded tables (recorded fixtures, test builders), validating
    /// every cross-reference so later accessors cannot go out of range.
    pub fn from_parts(tables: Tables, strings: StringTable) -> Result<Self, DecodeError> {
        validate::tables(&tables, &strings)?;
        let n = tables.nodes.kind.len();
        let mut first_child = vec![NONE; n];
        let mut next_sibling = vec![NONE; n];
        let mut last_child = vec![NONE; n];
        for (i, &p) in tables.nodes.parent.iter().enumerate().skip(1) {
            let p = p as usize;
            if last_child[p] == NONE {
                first_child[p] = i as u32;
            } else {
                next_sibling[last_child[p] as usize] = i as u32;
            }
            last_child[p] = i as u32;
        }
        Ok(Self {
            tables,
            strings,
            first_child,
            next_sibling,
        })
    }

    pub fn tables(&self) -> &Tables {
        &self.tables
    }

    pub fn strings(&self) -> &StringTable {
        &self.strings
    }

    /// Number of node rows.
    pub fn len(&self) -> usize {
        self.tables.nodes.kind.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Every node, in flattened document order.
    pub fn nodes(&self) -> impl Iterator<Item = NodeId> + '_ {
        (0..self.len() as u32).map(NodeId)
    }

    /// `document.title` as the collector read it.
    pub fn document_title(&self) -> &str {
        self.strings.get(self.tables.document.title[0])
    }
}

fn opt(v: u32) -> Option<NodeId> {
    (v != NONE).then_some(NodeId(v))
}
