//! Full paths: `ancestry`, `absolutePaths` targets and `xpath`.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::escape;
use crate::snapshot::{NodeId, Snapshot};

/// DOM ancestors-or-self within the node's root, top element first.
fn path(snap: &Snapshot, n: NodeId) -> Vec<NodeId> {
    let mut steps: Vec<NodeId> = core::iter::successors(Some(n), |&c| snap.dom_parent(c)).collect();
    steps.reverse();
    steps
}

fn is_html_or_body(snap: &Snapshot, n: NodeId) -> bool {
    snap.is_html(n, "html") || snap.is_html(n, "body")
}

/// `tag` or `tag:nth-child(n)`, the latter unless the element is its parent's only element
/// child; `html` and `body` always bare.
pub fn ancestry(snap: &Snapshot, n: NodeId) -> String {
    let steps: Vec<String> = path(snap, n)
        .into_iter()
        .map(|s| {
            let tag = escape::ident(snap.tag(s));
            if is_html_or_body(snap, s) || snap.sibling_count(s) <= 1 {
                tag
            } else {
                format!("{tag}:nth-child({})", snap.nth_child(s))
            }
        })
        .collect();
    steps.join(" > ")
}

/// `absolutePaths`: every ancestor step `#id` (unique) or the tag, with `:nth-child` when a
/// sibling shares its tag; the last step is the element's default selector.
pub fn absolute(snap: &Snapshot, n: NodeId, own: &str, id_unique: impl Fn(&str) -> bool) -> String {
    let steps = path(snap, n);
    let mut out: Vec<String> = Vec::with_capacity(steps.len());
    for &s in &steps[..steps.len() - 1] {
        match snap.attr(s, "id").filter(|id| id_unique(id)) {
            Some(id) => out.push(format!("#{}", escape::ident(id))),
            None if snap.same_type_count(s) > 1 => out.push(format!(
                "{}:nth-child({})",
                escape::ident(snap.tag(s)),
                snap.nth_child(s)
            )),
            None => out.push(escape::ident(snap.tag(s))),
        }
    }
    out.push(String::from(own));
    out.join(" > ")
}

/// `//tag[@id='v']` for a unique id; otherwise tag steps (`[k]` when k > 1 among same-tag
/// siblings) from the nearest ancestor with a unique id, or from the root.
pub fn xpath(snap: &Snapshot, n: NodeId, id_unique: impl Fn(NodeId, &str) -> bool) -> String {
    let steps = path(snap, n);
    let mut out = String::new();
    for &s in steps.iter().rev() {
        let tag = snap.tag(s).to_ascii_lowercase();
        if let Some(id) = snap.attr(s, "id").filter(|id| id_unique(s, id)) {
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
