//! Id lookup per DOM root, for idrefs (`aria-labelledby`, `for`, `usemap` and the like).
//! References resolve only in the referring node's own root: a reference out of a shadow root,
//! or into one, does not resolve (concepts-tree.md, concepts-accessible-name.md). The index is
//! built once per run, on first use. Only elements in the flattened tree are indexed, so light
//! children no slot renders cannot be referenced.

use alloc::vec::Vec;

use super::cache::IdIndex;
use crate::page::Page;
use crate::snapshot::NodeId;

fn index<'p, 'a>(page: &'p Page<'a>) -> &'p IdIndex<'a> {
    page.facts().ids.get_or_init(|| {
        let snap = page.snapshot();
        let mut map = IdIndex::new();
        for n in snap.nodes().filter(|&n| snap.is_element(n)) {
            if let Some(id) = snap.attr(n, "id").filter(|id| !id.is_empty()) {
                map.entry((snap.root(n), id)).or_insert(n);
            }
        }
        map
    })
}

/// The first element with this id in the root (`getElementById` of that root).
pub fn element_by_id(page: &Page<'_>, root: u32, id: &str) -> Option<NodeId> {
    index(page).get(&(root, id)).copied()
}

/// The elements an idref list attribute of `n` names, in attribute order, resolved in `n`'s
/// root. Tokens that name no element are dropped; an absent attribute gives an empty list.
pub fn idrefs(page: &Page<'_>, n: NodeId, attr: &str) -> Vec<NodeId> {
    let snap = page.snapshot();
    let Some(value) = snap.attr(n, attr) else {
        return Vec::new();
    };
    let root = snap.root(n);
    value
        .split_ascii_whitespace()
        .filter_map(|id| element_by_id(page, root, id))
        .collect()
}
