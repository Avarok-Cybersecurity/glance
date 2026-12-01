//! Whether something is painted over the centre of a link's box (`bgOverlap`): an element of
//! the link's own subtree that is topmost there, or a visible positioned element outside the
//! link's ancestry and subtree whose box holds the centre and paints above the link.
//! Positioned boxes paint above in-flow content; when the link is itself inside a positioned box, only those
//! later in tree order count (no `z-index` is read). Hit-testing is not used for the second
//! kind, so boxes with `pointer-events: none` and fully transparent boxes count (observed).

use alloc::vec::Vec;

use super::child_elements;
use crate::facts::cache::memo;
use crate::geometry::centre;
use crate::host::{HostError, Pseudo, Rect};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::{Position, Visibility};

fn positioned<'p>(page: &'p Page<'_>) -> Result<&'p Vec<(NodeId, Rect)>, HostError> {
    memo(&page.facts().positioned, || {
        let snap = page.snapshot();
        let mut out = Vec::new();
        for n in snap.nodes() {
            if !snap.is_element(n) {
                continue;
            }
            let s = page.style(n, Pseudo::None);
            if s.position()? != Position::Static && s.visibility()? == Visibility::Visible {
                let r = page.border_box(n)?;
                if r.width > 0.0 && r.height > 0.0 {
                    out.push((n, r));
                }
            }
        }
        Ok(out)
    })
}

fn holds(r: &Rect, (x, y): (f64, f64)) -> bool {
    x >= r.x && x <= r.x + r.width && y >= r.y && y <= r.y + r.height
}

pub(super) fn overlapped(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let at = centre(&page.border_box(n)?);
    let boxes = positioned(page)?;
    if !boxes.is_empty() {
        let snap = page.snapshot();
        let mut in_positioned = false;
        for a in core::iter::once(n).chain(snap.ancestors(n)) {
            if snap.is_element(a) && page.style(a, Pseudo::None).position()? != Position::Static {
                in_positioned = true;
                break;
            }
        }
        for &(p, ref r) in boxes {
            let related = snap.ancestors(n).any(|a| a == p) || snap.ancestors(p).any(|a| a == n);
            if p == n || !holds(r, at) || related {
                continue;
            }
            if !in_positioned || p > n {
                return Ok(true);
            }
        }
    }
    let stack = page.elements_from_point(at.0, at.1)?;
    Ok(stack
        .first()
        .is_some_and(|&top| top != n && child_elements(page, n).any(|c| c == top)))
}
