//! Cross-reference checks run once when a snapshot is built.

use super::DecodeError;
use super::strings::StringTable;
use crate::generated::snapshot_columns::{KIND_ELEMENT, KIND_TEXT, NONE, Tables};

pub(super) fn tables(t: &Tables, strings: &StringTable) -> Result<(), DecodeError> {
    let n = t.nodes.rows()?;
    let attrs = t.attrs.rows()?;
    let roots = t.roots.rows()?;
    if t.document.rows()? != 1 {
        return Err(DecodeError::Dangling(
            "document table must have exactly one row",
        ));
    }
    if roots == 0 || t.roots.host[0] != NONE {
        return Err(DecodeError::Dangling("roots row 0 must be the document"));
    }
    let s = strings.len() as u32;
    let str_ok = |id: u32, nullable: bool| id < s || (nullable && id == NONE);
    let nd = &t.nodes;
    for i in 0..n {
        let elem = match nd.kind[i] {
            KIND_ELEMENT => true,
            KIND_TEXT => false,
            _ => return Err(DecodeError::Dangling("node kind")),
        };
        let p = nd.parent[i];
        if (i == 0) != (p == NONE) || (p != NONE && p as usize >= i) {
            return Err(DecodeError::Dangling(
                "parent must precede the node; only row 0 has none",
            ));
        }
        if p != NONE && nd.kind[p as usize] != KIND_ELEMENT {
            return Err(DecodeError::Dangling("parent must be an element"));
        }
        if nd.root[i] as usize >= roots {
            return Err(DecodeError::Dangling("root"));
        }
        if !str_ok(nd.tag[i], !elem) || !str_ok(nd.data[i], elem) || (elem == (nd.tag[i] == NONE)) {
            return Err(DecodeError::Dangling("tag/data string"));
        }
        if !str_ok(nd.value[i], true) {
            return Err(DecodeError::Dangling("value string"));
        }
        let end = nd.attr_start[i] as usize + nd.attr_count[i] as usize;
        if end > attrs {
            return Err(DecodeError::Dangling("attribute range"));
        }
        let dp = nd.dom_parent[i];
        if dp != NONE && (dp as usize >= n || nd.kind[dp as usize] != KIND_ELEMENT) {
            return Err(DecodeError::Dangling("domParent"));
        }
    }
    for i in 0..attrs {
        if !str_ok(t.attrs.name[i], false) || !str_ok(t.attrs.value[i], false) {
            return Err(DecodeError::Dangling("attribute string"));
        }
    }
    for &h in &t.roots.host[1..] {
        if h as usize >= n || nd.kind[h as usize] != KIND_ELEMENT {
            return Err(DecodeError::Dangling("shadow host"));
        }
    }
    if !str_ok(t.document.title[0], false) {
        return Err(DecodeError::Dangling("document title"));
    }
    internals(t, n, &str_ok)
}

/// Internals rows name elements in node order, with valid strings.
fn internals(t: &Tables, n: usize, str_ok: &dyn Fn(u32, bool) -> bool) -> Result<(), DecodeError> {
    let it = &t.internals;
    for i in 0..it.rows()? {
        let node = it.node[i];
        if node as usize >= n || t.nodes.kind[node as usize] != KIND_ELEMENT {
            return Err(DecodeError::Dangling("internals node"));
        }
        if i > 0 && it.node[i - 1] > node {
            return Err(DecodeError::Dangling(
                "internals rows must be in node order",
            ));
        }
        if !str_ok(it.name[i], false) || !str_ok(it.value[i], false) {
            return Err(DecodeError::Dangling("internals string"));
        }
    }
    Ok(())
}
