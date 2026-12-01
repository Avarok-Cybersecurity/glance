//! Label association: an explicit `<label for=id>` in the same root naming the element (the
//! label checks match every element with that id; the DOM and the accessible name only the
//! first), and the implicit wrapping `<label>` (the nearest DOM ancestor label). The label index is built once per run, on first use.

use alloc::string::String;
use alloc::vec::Vec;

use super::cache::LabelIndex;
use super::ids::element_by_id;
use super::name::{Skip, is_embedded_control, label_text_for};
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

/// The `<label for>` elements of `n`'s root whose `for` is `n`'s id, in tree order, as the label
/// checks read them: every element sharing that id is matched (observed).
pub fn explicit_labels(page: &Page<'_>, n: NodeId) -> Vec<NodeId> {
    let snap = page.snapshot();
    let Some(id) = snap.attr(n, "id").filter(|id| !id.is_empty()) else {
        return Vec::new();
    };
    index(page)
        .get(&(snap.root(n), id))
        .cloned()
        .unwrap_or_default()
}

/// The `<label for>` elements that label `n` in the DOM: only the first element with the id.
fn dom_explicit_labels(page: &Page<'_>, n: NodeId) -> Vec<NodeId> {
    let snap = page.snapshot();
    let first = snap
        .attr(n, "id")
        .is_some_and(|id| element_by_id(page, snap.root(n), id) == Some(n));
    if first {
        explicit_labels(page, n)
    } else {
        Vec::new()
    }
}

/// The nearest DOM ancestor `<label>` (the wrapping label).
pub fn implicit_label(page: &Page<'_>, n: NodeId) -> Option<NodeId> {
    let snap = page.snapshot();
    core::iter::successors(snap.dom_parent(n), |&p| snap.dom_parent(p))
        .find(|&a| snap.is_html(a, "label"))
}

/// Every DOM label of `n` (explicit for the first element with the id, and wrapping), in tree
/// order, each once: the labels the accessible name reads.
pub fn labels_of(page: &Page<'_>, n: NodeId) -> Vec<NodeId> {
    let mut all = dom_explicit_labels(page, n);
    all.extend(implicit_label(page, n));
    all.sort();
    all.dedup();
    all
}

/// A label's text as the label checks read it: the labelled control is skipped when it is an
/// embedded value control (a labelled button keeps its name).
pub fn label_text(page: &Page<'_>, label: NodeId, control: NodeId) -> Result<String, HostError> {
    let skip = Skip {
        node: control,
        own_label: false,
    };
    label_text_for(
        page,
        label,
        is_embedded_control(page, control)?.then_some(skip),
    )
}

/// A label's text as `no-implicit-explicit-label` compares it with the control's name: the
/// control contributes only its own `aria-label`, or else its `title`, in its place.
pub fn label_text_own_label(
    page: &Page<'_>,
    label: NodeId,
    control: NodeId,
) -> Result<String, HostError> {
    let skip = Skip {
        node: control,
        own_label: true,
    };
    label_text_for(page, label, Some(skip))
}
