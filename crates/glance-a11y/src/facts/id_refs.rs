//! Duplicate ids and referenced ids, per DOM root (concepts-tree.md: ids resolve in their own
//! root). Every element in the snapshot counts, hidden or not. A referenced id is a token of an
//! ARIA ID-reference attribute (type idref or idrefs) or of a `<label for>`.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use crate::aria::{AttrValueType, attr_value_type};
use crate::page::Page;
use crate::snapshot::NodeId;

/// `(root row, id)` to every element carrying it, in tree order.
pub(crate) type IdGroups<'a> = BTreeMap<(u32, &'a str), Vec<NodeId>>;

/// `(root row, id)` of every id some element refers to.
pub(crate) type RefSet<'a> = BTreeSet<(u32, &'a str)>;

fn groups<'p, 'a>(page: &'p Page<'a>) -> &'p IdGroups<'a> {
    page.facts().id_groups.get_or_init(|| {
        let snap = page.snapshot();
        let mut map = IdGroups::new();
        for n in snap.nodes().filter(|&n| snap.is_element(n)) {
            if let Some(id) = snap.attr(n, "id").filter(|id| !id.is_empty()) {
                map.entry((snap.root(n), id)).or_default().push(n);
            }
        }
        map
    })
}

fn refs<'p, 'a>(page: &'p Page<'a>) -> &'p RefSet<'a> {
    page.facts().referenced_ids.get_or_init(|| {
        let snap = page.snapshot();
        let mut set = RefSet::new();
        for n in snap.nodes().filter(|&n| snap.is_element(n)) {
            let root = snap.root(n);
            for (name, value) in snap.attrs(n) {
                let idref = matches!(
                    attr_value_type(name),
                    Some(AttrValueType::IdRef | AttrValueType::IdRefs)
                );
                if idref || (name == "for" && snap.is_html(n, "label")) {
                    set.extend(value.split_ascii_whitespace().map(|t| (root, t)));
                }
            }
        }
        set
    })
}

/// Every element sharing `n`'s id in its root, `n` included, in tree order (empty when `n`
/// has no id).
pub fn same_id<'p>(page: &'p Page<'_>, n: NodeId) -> &'p [NodeId] {
    let snap = page.snapshot();
    snap.attr(n, "id")
        .and_then(|id| groups(page).get(&(snap.root(n), id)))
        .map_or(&[], Vec::as_slice)
}

/// Some element in `n`'s root refers to `n`'s id.
pub fn is_id_referenced(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    snap.attr(n, "id")
        .is_some_and(|id| refs(page).contains(&(snap.root(n), id)))
}
