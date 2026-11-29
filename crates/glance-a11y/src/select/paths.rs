//! Full paths: `ancestry` and `xpath`.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::escape;
use super::index::tag_of;
use crate::snapshot::{NodeId, Snapshot};

/// DOM ancestors-or-self within the node's root, top element first.
fn path(snap: &Snapshot, n: NodeId) -> Vec<NodeId> {
    let mut steps: Vec<NodeId> = core::iter::successors(Some(n), |&c| snap.dom_parent(c)).collect();
    steps.reverse();
    steps
}

/// Steps written without a position even when they have siblings.
const BARE: [&str; 3] = ["html", "body", "head"];

/// `tag` or `tag:nth-child(n)`, the latter unless the element is its parent's only element
/// child; `html`, `head` and `body` always bare; tags lower-case.
pub fn ancestry(snap: &Snapshot, n: NodeId) -> String {
    let steps: Vec<String> = path(snap, n)
        .into_iter()
        .map(|s| {
            let lower = tag_of(snap, s);
            let tag = escape::ident(&lower);
            if BARE.contains(&&*lower) || snap.sibling_count(s) <= 1 {
                tag
            } else {
                format!("{tag}:nth-child({})", snap.nth_child(s))
            }
        })
        .collect();
    steps.join(" > ")
}

/// `//tag[@id='v']` for a unique id; otherwise tag steps (`[k]` when k > 1 among same-tag
/// siblings) from the nearest ancestor with a unique id, or from the root.
pub fn xpath(snap: &Snapshot, n: NodeId, id_unique: impl Fn(&str) -> bool) -> String {
    let steps = path(snap, n);
    let mut out = String::new();
    for &s in steps.iter().rev() {
        let tag = snap.tag(s).to_ascii_lowercase();
        if let Some(id) = snap.attr(s, "id").filter(|id| id_unique(id)) {
            return format!("//{tag}[@id='{id}']{out}");
        }
        let k = snap.nth_of_type(s);
        out = if k > 1 {
            format!("/{tag}[{k}]{out}")
        } else {
            format!("/{tag}{out}")
        };
    }
    out
}
