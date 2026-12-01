//! The elements painted at the text's sample point, as hit testing lists them (topmost first)
//! once the text is scrolled into view (docs/design/03-speed.md § 3.1 item 3).
//!
//! When no element other than the text's own ancestors has a box at the point, the stack is
//! those ancestors, taken from the snapshot without asking the page. Otherwise the page's own
//! hit test says which elements are at the point when it is on screen and not scrolled away
//! (else the boxes do), and `order` sorts them as the observed cases require.

use alloc::vec::Vec;
use core::cmp::Ordering;

use super::order::{compare, sort_top_first};
use crate::facts::boxes::box_index;
use crate::host::{HostError, Pseudo, Rect};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::{Overflow, PointerEvents, Position, Visibility};

/// The stack around the tested element `E`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stack {
    /// Elements hit above `E`, topmost first.
    pub above: Vec<NodeId>,
    /// Elements hit below `E`, topmost first.
    pub below: Vec<NodeId>,
    /// Scroll containers that hide the text until it is scrolled into view.
    pub scrolled: Vec<NodeId>,
    /// `E` itself is not hit at the point (hit testing skips it).
    pub missing: bool,
    /// A scrolling ancestor has been scrolled past the text (the point lies before its box,
    /// or to either side of it, x-scroll-side):
    /// only the ancestors count, and a background whose box misses the point obscures
    /// (cases x-scr-onscreen*, x-root-scrolled-*). Text not yet scrolled to (after the box)
    /// is judged as if scrolled into view instead (x-scroll-*).
    pub scrolled_past: bool,
}

pub(super) fn contains(r: Rect, x: f64, y: f64) -> bool {
    x >= r.x && x < r.right() && y >= r.y && y < r.bottom()
}

pub(super) fn is_scroller(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let s = page.style(n, Pseudo::None);
    let scrolls = |o: Overflow| matches!(o, Overflow::Auto | Overflow::Scroll);
    Ok(scrolls(s.overflow_x()?) || scrolls(s.overflow_y()?))
}

/// Fixed-position boxes, and everything inside them, never take part (cases #82, #83).
pub(super) fn in_fixed_layer(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let snap = page.snapshot();
    for a in core::iter::once(n).chain(snap.ancestors(n)) {
        if snap.is_element(a) && page.style(a, Pseudo::None).position()? == Position::Fixed {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether the text or an ancestor paints a box at all. `pointer-events: none` does not hide
/// them from the rule (cases x-pe-none*), though it hides them from the page's hit test.
fn hittable(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let s = page.style(n, Pseudo::None);
    Ok(s.visibility()? == Visibility::Visible && s.display()? != crate::style::Display::Contents)
}

/// The ancestors hit at the point, the scroll containers it had to be scrolled through, and
/// whether `E` itself is hit. Text out to either side of a scroller counts as scrolled past
/// it (x-scroll-side-*).
fn ancestor_stack(page: &Page<'_>, n: NodeId, x: f64, y: f64) -> Result<Stack, HostError> {
    let snap = page.snapshot();
    let mut out = Stack {
        missing: !hittable(page, n)?,
        ..Stack::default()
    };
    let (mut x, mut y) = (x, y);
    for a in snap.ancestors(n).filter(|&a| snap.is_element(a)) {
        let b = page.border_box(a)?;
        let inside = contains(b, x, y);
        if !inside && is_scroller(page, a)? {
            out.scrolled.push(a);
            out.scrolled_past |= x < b.x || y < b.y || x >= b.right();
            x = x.clamp(b.x, (b.right() - 1.0).max(b.x));
            y = y.clamp(b.y, (b.bottom() - 1.0).max(b.y));
        } else if !inside {
            continue;
        }
        if hittable(page, a)? {
            out.below.push(a);
        }
    }
    Ok(out)
}

/// True when an ancestor of `c` that is not an ancestor of `n` clips `c` away at the point.
fn clipped_away(page: &Page<'_>, c: NodeId, n: NodeId, x: f64, y: f64) -> Result<bool, HostError> {
    let snap = page.snapshot();
    for a in snap.ancestors(c) {
        if a == n || snap.ancestors(n).any(|b| b == a) {
            return Ok(false);
        }
        let s = page.style(a, Pseudo::None);
        let clips = s.overflow_x()? != Overflow::Visible || s.overflow_y()? != Overflow::Visible;
        if clips && !contains(page.border_box(a)?, x, y) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether `n` scrolls its own content: a scroller whose content overflows it. What it holds
/// then does not take part over its text (x-scroll-own-content; a listbox `select` with more
/// options than fit).
fn scrolls_own_content(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    if !is_scroller(page, n)? {
        return Ok(false);
    }
    let s = page.scroll(n)?;
    Ok(s.scroll_height > s.client_height || s.scroll_width > s.client_width)
}

/// Elements with a box at the point that are neither `E` nor its ancestors, nor fixed, nor
/// content `E` scrolls, nor `pointer-events: none` content of `E`.
fn candidates(page: &Page<'_>, n: NodeId, x: f64, y: f64) -> Result<Vec<NodeId>, HostError> {
    let snap = page.snapshot();
    let own_content = scrolls_own_content(page, n)?;
    let mut out = Vec::new();
    for c in box_index(page)?.at(x, y) {
        if c == n || snap.ancestors(n).any(|a| a == c) {
            continue;
        }
        let inside = snap.ancestors(c).any(|a| a == n);
        let unhittable = page.style(c, Pseudo::None).pointer_events()? == PointerEvents::None;
        if inside && (own_content || unhittable) {
            continue;
        }
        if in_fixed_layer(page, c)? || clipped_away(page, c, n, x, y)? {
            continue;
        }
        out.push(c);
    }
    Ok(out)
}

fn on_screen(page: &Page<'_>, x: f64, y: f64) -> Result<bool, HostError> {
    let vp = page.viewport()?;
    Ok(x >= 0.0 && y >= 0.0 && x < vp.width && y < vp.height)
}

/// Whether a candidate's own boxes hold the point: an inline element's fragments, not its
/// bounding box (a wrapped link's box spans lines it does not paint on).
fn holds(page: &Page<'_>, c: NodeId, x: f64, y: f64) -> Result<bool, HostError> {
    if page.style(c, Pseudo::None).display()? != crate::style::Display::Inline {
        return Ok(true);
    }
    Ok(page.client_rects(c)?.iter().any(|&r| contains(r, x, y)))
}

/// The stack at the point for element `n`.
pub fn stack_at(page: &Page<'_>, n: NodeId, x: f64, y: f64) -> Result<Stack, HostError> {
    let mut stack = ancestor_stack(page, n, x, y)?;
    if stack.scrolled_past {
        return Ok(stack);
    }
    let mut others = Vec::new();
    for c in candidates(page, n, x, y)? {
        if holds(page, c, x, y)? {
            others.push(c);
        }
    }
    if others.is_empty() {
        return Ok(stack);
    }
    let mut members: Vec<NodeId> = if stack.scrolled.is_empty() && on_screen(page, x, y)? {
        let own_content = scrolls_own_content(page, n)?;
        let snap = page.snapshot();
        let mut kept = Vec::new();
        for e in page.elements_from_point(x, y)? {
            if own_content && e != n && snap.ancestors(e).any(|a| a == n) {
                continue;
            }
            if !in_fixed_layer(page, e)? || is_ancestor_or_self(page, e, n) {
                kept.push(e);
            }
        }
        // The page's hit test skips `pointer-events: none` boxes; the rule does not
        // (x-pe-none-cover).
        for &c in &others {
            if !kept.contains(&c)
                && page.style(c, Pseudo::None).pointer_events()? == PointerEvents::None
            {
                kept.push(c);
            }
        }
        let own = (!stack.missing).then_some(n);
        for a in own.into_iter().chain(stack.below.iter().copied()) {
            if !kept.contains(&a) {
                kept.push(a);
            }
        }
        kept
    } else {
        let mut all = stack.below.clone();
        all.extend(others);
        if !stack.missing {
            all.push(n);
        }
        all
    };
    sort_top_first(page, &mut members)?;
    match members.iter().position(|&e| e == n) {
        Some(pos) => {
            stack.above = members[..pos].to_vec();
            stack.below = members[pos + 1..].to_vec();
            stack.missing = false;
        }
        None => {
            stack.below = members;
            stack.missing = true;
        }
    }
    Ok(stack)
}

/// Whether text in a fixed box counts as overlapped: something painting above that box holds
/// the centre of the root element's box. Nothing over the text itself counts (probed:
/// x-fixed-centre-*). `None` when the text is not in a fixed box.
pub fn fixed_overlapped(page: &Page<'_>, n: NodeId) -> Result<Option<bool>, HostError> {
    let Some(root) = page.snapshot().ancestors(n).last() else {
        return Ok(None);
    };
    if !in_fixed_layer(page, n)? {
        return Ok(None);
    }
    let b = page.border_box(root)?;
    let (x, y) = (b.x + b.width / 2.0, b.y + b.height / 2.0);
    for c in candidates(page, n, x, y)? {
        if holds(page, c, x, y)? && compare(page, c, n)? == Ordering::Greater {
            return Ok(Some(true));
        }
    }
    Ok(Some(false))
}

fn is_ancestor_or_self(page: &Page<'_>, a: NodeId, n: NodeId) -> bool {
    a == n || page.snapshot().ancestors(n).any(|x| x == a)
}
