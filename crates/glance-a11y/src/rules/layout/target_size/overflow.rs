//! Content overflowing a target (observed, docs/spec/rules-visual-target-size-2.md, cases 97 to
//! 100): the element descendants whose boxes reach outside the target's border box, so that
//! the target's real size cannot be told. A descendant counts when it is visible on screen,
//! has an area, is not itself focusable, and shares a 200px cell of the viewport with the
//! target, in the same layer (both under `position: fixed`, or neither). A box spans the cells
//! from its start to one pixel before its end.

use alloc::vec::Vec;

use crate::facts::focus::is_focusable;
use crate::facts::text_boxes::descendants;
use crate::facts::visibility::is_visible_on_screen;
use crate::host::{HostError, Pseudo, Rect};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::Position;

const CELL: f64 = 200.0;

/// First and last cell along one axis.
fn span(start: f64, end: f64) -> (f64, f64) {
    (libm::floor(start / CELL), libm::floor((end - 1.0) / CELL))
}

fn share_a_cell(a: &Rect, b: &Rect) -> bool {
    let meet = |(s0, e0): (f64, f64), (s1, e1): (f64, f64)| s0 <= e1 && s1 <= e0;
    meet(span(a.x, a.right()), span(b.x, b.right()))
        && meet(span(a.y, a.bottom()), span(b.y, b.bottom()))
}

fn spills(target: &Rect, r: &Rect) -> bool {
    r.x < target.x || r.y < target.y || r.right() > target.right() || r.bottom() > target.bottom()
}

fn in_fixed_layer(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let snap = page.snapshot();
    for a in core::iter::once(n).chain(snap.ancestors(n)) {
        if snap.is_element(a) && page.style(a, Pseudo::None).position()? == Position::Fixed {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The descendants of target `n` (border box `me`) that overflow it, in document order.
pub(super) fn overflowing(page: &Page<'_>, n: NodeId, me: &Rect) -> Result<Vec<NodeId>, HostError> {
    let snap = page.snapshot();
    let mut out = Vec::new();
    let mut layer = None;
    for d in descendants(page, n) {
        if !snap.is_element(d) {
            continue;
        }
        let r = page.border_box(d)?;
        if r.width <= 0.0 || r.height <= 0.0 || !spills(me, &r) || !share_a_cell(me, &r) {
            continue;
        }
        if is_focusable(page, d)? || !is_visible_on_screen(page, d)? {
            continue;
        }
        let mine = match layer {
            Some(v) => v,
            None => *layer.insert(in_fixed_layer(page, n)?),
        };
        if in_fixed_layer(page, d)? == mine {
            out.push(d);
        }
    }
    Ok(out)
}
