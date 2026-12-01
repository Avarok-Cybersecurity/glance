//! The elements painted over a target that facts::target_paint does not already count as
//! targets above it: the offset check splits the target around them too (observed, docs/spec/
//! rules-visual-target-size-1.md; the size check does not). An element counts when its box
//! overlaps the target's, it is not the target, an ancestor, another target, or a descendant
//! that cannot take focus (a target nested inside counts), and the hit test at the centre of
//! the overlap finds it above the target. One the hit test does not find (off screen, say) is
//! left out: document order would put a block that floats sit over above them.

use alloc::vec::Vec;

use super::boxes::box_index;
use super::focus::is_focusable;
use super::targets::TargetIndex;
use crate::geometry::{centre, intersection};
use crate::host::{HostError, Rect};
use crate::page::Page;
use crate::snapshot::NodeId;

fn depth(page: &Page<'_>, stack: &[NodeId], n: NodeId) -> Option<usize> {
    let snap = page.snapshot();
    let mut at = Some(n);
    while let Some(x) = at {
        if let Some(d) = stack.iter().position(|&s| s == x) {
            return Some(d);
        }
        at = snap.root_host(snap.root(x));
    }
    None
}

/// The non-target elements painted over target item `i`, with their boxes, in tree order.
pub(super) fn non_target_covers(
    page: &Page<'_>,
    idx: &TargetIndex,
    i: u32,
) -> Result<Vec<(NodeId, Rect)>, HostError> {
    let snap = page.snapshot();
    let me = &idx.items[i as usize];
    let mut out = Vec::new();
    for (e, r) in box_index(page)?.overlapping(&me.rect) {
        let inside = snap.ancestors(e).any(|a| a == me.node);
        // Other targets above it are the caller's; a target inside it is not one of those.
        let other_target = idx.item(e).is_some() && !inside;
        if e == me.node || other_target || snap.ancestors(me.node).any(|a| a == e) {
            continue;
        }
        if inside && !is_focusable(page, e)? {
            continue;
        }
        let Some(overlap) = intersection(&me.rect, &r) else {
            continue;
        };
        let (x, y) = centre(&overlap);
        let stack = page.elements_from_point(x, y)?;
        let above = match (depth(page, &stack, e), depth(page, &stack, me.node)) {
            (Some(de), Some(dm)) => de < dm,
            (Some(_), None) => true,
            // Neither hit (off screen, say): without a hit test there is no telling, and a
            // block that floats sit over is later in document order yet painted below them.
            (None, _) => false,
        };
        if above {
            out.push((e, r));
        }
    }
    Ok(out)
}
