//! Text content and the boxes of its runs: whether an element holds rendered text, and over
//! how many lines that text is laid out (docs/spec/rules-visual-layout.md).

use alloc::vec::Vec;

use super::visibility::{before_origin, has_own_box, is_hidden_for_everyone};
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

/// Consecutive runs of text overlapping by more than this many px share a line (observed:
/// Arial runs at 20px overlap by 3px at line-height 20px and count as one line, by 2px at 21px
/// as two; the overlap chains, so a paragraph of such lines is one line).
const LINE_OVERLAP: f64 = 2.0;

/// True when the runs of `n`'s text lie on more than one line: some run starts no more than
/// [`LINE_OVERLAP`] above the bottom of the run before it, or ends that close below its top.
pub fn is_multi_line(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let rects = text_run_rects(page, n)?;
    Ok(rects.windows(2).any(|w| {
        let (a, b) = (&w[0], &w[1]);
        b.y >= a.bottom() - LINE_OVERLAP || b.bottom() <= a.y + LINE_OVERLAP
    }))
}

/// The element's box is somewhere a reader can scroll to: not wholly above or left of the page
/// origin beyond what the window and its scrolling ancestors scroll back
/// ([`before_origin`]), and not wholly outside an ancestor with `overflow: hidden` on that
/// axis. Unlike the
/// visibility fact, `overflow: clip` does not hide here (observed for avoid-inline-spacing).
/// An element with no box of its own ([`has_own_box`]) is not placed off the page by it.
pub fn is_box_reachable(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let own = page.border_box(n)?;
    if has_own_box(page, n)? && before_origin(page, n, own)? {
        return Ok(false);
    }
    let outside = |lo: f64, size: f64, alo: f64, asize: f64| lo >= alo + asize || lo + size <= alo;
    // The element itself counts: with no width or height its own `overflow: hidden` clips
    // its text away.
    for a in core::iter::once(n).chain(page.snapshot().ancestors(n)) {
        let s = page.style(a, Pseudo::None);
        let (hx, hy) = (
            s.overflow_x()? == Overflow::Hidden,
            s.overflow_y()? == Overflow::Hidden,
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
