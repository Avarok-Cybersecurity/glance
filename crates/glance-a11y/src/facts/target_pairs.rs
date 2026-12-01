//! Pairs of targets that leave each other out of their neighbours and covers
//! (docs/spec/rules-visual-target-size-1.md, "Pairs that do not count"), observed black-box:
//! a widget that is all of another's content, and two links to one destination.

use alloc::boxed::Box;

use super::targets::TargetIndex;
use crate::host::HostError;
use crate::page::Page;
use crate::snapshot::NodeId;

/// Where an HTML `<a>` goes: its resolved `href`, or `None` when it has no `href` or the
/// trimmed value is empty, ends with `#` or is a `javascript:` URL (case-insensitive).
pub fn destination(page: &Page<'_>, n: NodeId) -> Result<Option<Box<str>>, HostError> {
    let snap = page.snapshot();
    if !snap.is_html(n, "a") {
        return Ok(None);
    }
    let Some(raw) = snap.attr(n, "href").map(str::trim) else {
        return Ok(None);
    };
    let script = raw
        .get(..11)
        .is_some_and(|p| p.eq_ignore_ascii_case("javascript:"));
    if raw.is_empty() || raw.ends_with('#') || script {
        return Ok(None);
    }
    Ok(Some(page.link_url(n)?.into_boxed_str()))
}

/// `inner` is all of `outer`'s content: from `outer`, each element down to `inner` has one
/// child element and no text but white space (comments aside; any element counts, even
/// `display: none`).
fn sole_content(page: &Page<'_>, outer: NodeId, inner: NodeId) -> bool {
    let snap = page.snapshot();
    let mut at = outer;
    loop {
        let text = snap
            .children(at)
            .any(|c| !snap.is_element(c) && !snap.text(c).trim().is_empty());
        let mut elements = snap.children(at).filter(|&c| snap.is_element(c));
        let (Some(only), None) = (elements.next(), elements.next()) else {
            return false;
        };
        if text {
            return false;
        }
        if only == inner {
            return true;
        }
        at = only;
    }
}

/// Items `i` and `j` leave each other out: one is the other's sole content (flattened tree),
/// or both are links to the same destination. A target nested beside other content counts.
pub fn ignore_each_other(page: &Page<'_>, idx: &TargetIndex, i: u32, j: u32) -> bool {
    let (a, b) = (&idx.items[i as usize], &idx.items[j as usize]);
    if a.dest.is_some() && a.dest == b.dest {
        return true;
    }
    let snap = page.snapshot();
    (snap.ancestors(b.node).any(|x| x == a.node) && sole_content(page, a.node, b.node))
        || (snap.ancestors(a.node).any(|x| x == b.node) && sole_content(page, b.node, a.node))
}
