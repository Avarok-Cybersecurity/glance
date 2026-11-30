//! Text content and the boxes of its runs: whether an element holds rendered text, and over
//! how many lines that text is laid out (docs/spec/rules-visual-layout.md).

use alloc::vec::Vec;

use super::visibility::is_hidden_for_everyone;
use crate::host::{HostError, Pseudo, Rect};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::Overflow;

/// Flattened-tree descendants of `n` (not `n` itself), in document order.
pub fn descendants(page: &Page<'_>, n: NodeId) -> Vec<NodeId> {
    let snap = page.snapshot();
    let mut out = Vec::new();
    let mut stack: Vec<NodeId> = snap.children(n).collect();
    stack.reverse();
    while let Some(c) = stack.pop() {
        out.push(c);
        let at = stack.len();
        stack.extend(snap.children(c));
        stack[at..].reverse();
    }
    out
}

/// The descendant text nodes of `n` that hold more than white space and are rendered.
pub fn rendered_text_nodes(page: &Page<'_>, n: NodeId) -> Result<Vec<NodeId>, HostError> {
    let snap = page.snapshot();
    let mut out = Vec::new();
    for d in descendants(page, n) {
        if snap.is_element(d) || snap.text(d).trim().is_empty() {
            continue;
        }
        if !is_hidden_for_everyone(page, d)? {
            out.push(d);
        }
    }
    Ok(out)
}

/// The rects of the runs of `n`'s rendered text, in document order.
pub fn text_run_rects(page: &Page<'_>, n: NodeId) -> Result<Vec<Rect>, HostError> {
    let mut out = Vec::new();
    for t in rendered_text_nodes(page, n)? {
        out.extend(
            page.text_rects(t)?
                .iter()
                .filter(|r| r.width > 0.0 || r.height > 0.0),
        );
    }
    Ok(out)
}

/// True when the runs of `n`'s text lie on more than one line: a run whose vertical centre
/// is outside the first run's vertical extent (runs overlap when line-height is small).
pub fn is_multi_line(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let rects = text_run_rects(page, n)?;
    let Some(first) = rects.first() else {
        return Ok(false);
    };
    let (top, bottom) = (first.y, first.bottom());
    Ok(rects.iter().any(|r| {
        let mid = r.y + r.height / 2.0;
        mid < top || mid >= bottom
    }))
}

/// The element's box is somewhere a reader can scroll to: not wholly above or left of the page
/// origin, and not wholly outside an ancestor with `overflow: hidden` on that axis. Unlike the
/// visibility fact, `overflow: clip` does not hide here (observed for avoid-inline-spacing).
pub fn is_box_reachable(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let own = page.border_box(n)?;
    let vp = page.viewport()?;
    if own.right() + vp.scroll_x <= 0.0 || own.bottom() + vp.scroll_y <= 0.0 {
        return Ok(false);
    }
    let outside = |lo: f64, size: f64, alo: f64, asize: f64| lo >= alo + asize || lo + size <= alo;
    // The element itself counts: with no width or height its own `overflow: hidden` clips
    // its text away.
    for a in core::iter::once(n).chain(page.snapshot().ancestors(n)) {
        let s = page.style(a, Pseudo::None)?;
        let (hx, hy) = (
            s.overflow_x == Overflow::Hidden,
            s.overflow_y == Overflow::Hidden,
        );
        if !(hx || hy) {
            continue;
        }
        let b = page.border_box(a)?;
        if (hx && outside(own.x, own.width, b.x, b.width))
            || (hy && outside(own.y, own.height, b.y, b.height))
        {
            return Ok(false);
        }
    }
    Ok(true)
}
