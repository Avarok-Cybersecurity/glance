//! Label association: an explicit `<label for=id>` in the same root naming the element (the
//! first element with that id in the root), and the implicit wrapping `<label>` (the nearest
//! DOM ancestor label). The label index is built once per run, on first use.

use alloc::string::String;
use alloc::vec::Vec;

use super::cache::LabelIndex;
use super::ids::element_by_id;
use super::name::{TextOptions, accessible_text};
use crate::host::HostError;
use crate::page::Page;
use crate::snapshot::NodeId;

fn index<'p, 'a>(page: &'p Page<'a>) -> &'p LabelIndex<'a> {
    page.facts().label_for.get_or_init(|| {
        let snap = page.snapshot();
        let mut map = LabelIndex::new();
        for n in snap.nodes().filter(|&n| snap.is_html(n, "label")) {
            if let Some(target) = snap.attr(n, "for") {
                map.entry((snap.root(n), target)).or_default().push(n);
            }
        }
        map
    })
}

/// The `<label for>` elements naming `n`, in tree order.
pub fn explicit_labels(page: &Page<'_>, n: NodeId) -> Vec<NodeId> {
    let snap = page.snapshot();
    let Some(id) = snap.attr(n, "id").filter(|id| !id.is_empty()) else {
        return Vec::new();
    };
    let root = snap.root(n);
    if element_by_id(page, root, id) != Some(n) {
        return Vec::new();
    }
    index(page).get(&(root, id)).cloned().unwrap_or_default()
}

/// The nearest DOM ancestor `<label>` (the wrapping label).
pub fn implicit_label(page: &Page<'_>, n: NodeId) -> Option<NodeId> {
    let snap = page.snapshot();
    core::iter::successors(snap.dom_parent(n), |&p| snap.dom_parent(p))
        .find(|&a| snap.is_html(a, "label"))
}

/// Every label of `n` (explicit and wrapping), in tree order, each once.
pub fn labels_of(page: &Page<'_>, n: NodeId) -> Vec<NodeId> {
    let mut all = explicit_labels(page, n);
    all.extend(implicit_label(page, n));
    all.sort();
    all.dedup();
    all
}

/// A label's own text: its accessible text, the controls it contains contributing theirs.
pub fn label_text(page: &Page<'_>, label: NodeId) -> Result<String, HostError> {
    accessible_text(page, label, TextOptions::NAME)
}
