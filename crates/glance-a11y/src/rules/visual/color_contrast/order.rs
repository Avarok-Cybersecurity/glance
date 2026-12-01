//! The painting order color-contrast sorts a point's elements by, top first. It follows CSS
//! 2.1 Appendix E with one simplification the observed cases require: every positioned box
//! orders its own descendants as a stacking context would, whatever its `z-index`. Within a
//! context: its own background, then negative `z-index` children, then in-flow descendants in
//! tree order (a later block counts as above an earlier one, cases a5 and a11, but content in a
//! float counts as above the blocks beside it), then children
//! with `z-index` auto or 0 in tree order, then positive ones. The root element's background
//! is the canvas, under everything.
//!
//! So a negative `z-index` box inside a relatively positioned wrapper sits under the wrapper's
//! in-flow content but above the body (#84), while one directly in the body sits under the
//! body (g4), and a later in-flow sibling covering the text is above it.

use alloc::vec::Vec;
use core::cmp::Ordering;

use crate::host::{HostError, Pseudo};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::{Display, Float, Position};

fn positioned(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    Ok(page.style(n, Pseudo::None).position()? != Position::Static)
}

fn z_index(page: &Page<'_>, n: NodeId) -> Result<i64, HostError> {
    Ok(page
        .style(n, Pseudo::None)
        .z_index()?
        .trim()
        .parse::<i64>()
        .unwrap_or(0))
}

/// The positioned ancestors-or-self of `n`, root first.
fn contexts(page: &Page<'_>, n: NodeId) -> Result<Vec<NodeId>, HostError> {
    let snap = page.snapshot();
    let mut out = Vec::new();
    for a in core::iter::once(n).chain(snap.ancestors(n)) {
        if snap.is_element(a) && positioned(page, a)? {
            out.push(a);
        }
    }
    out.reverse();
    Ok(out)
}

/// Whether `x` sits in a float that `other` is not in: floats paint over the in-flow blocks
/// beside them (Wikipedia's infobox over the paragraphs that wrap it).
fn in_own_float(page: &Page<'_>, x: NodeId, other: NodeId) -> Result<bool, HostError> {
    let snap = page.snapshot();
    for a in core::iter::once(x).chain(snap.ancestors(x)) {
        if a == other || snap.ancestors(other).any(|o| o == a) {
            return Ok(false);
        }
        if snap.is_element(a) && page.style(a, Pseudo::None).float()? != Float::None {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The sort key of `x` inside the context its chain shares with `other`:
/// (bucket, z-index or float, inline, tree order). An inline element paints over the
/// in-flow blocks around it, even later ones (x-inline-over-block).
fn key(
    page: &Page<'_>,
    x: NodeId,
    other: NodeId,
    is_context: bool,
) -> Result<(u8, i64, bool, u32), HostError> {
    if !is_context {
        let float = in_own_float(page, x, other)?;
        let inline = page.style(x, Pseudo::None).display()? == Display::Inline;
        return Ok((2, i64::from(float), inline, x.0));
    }
    let z = z_index(page, x)?;
    let bucket = match z.cmp(&0) {
        Ordering::Less => 1,
        Ordering::Equal => 3,
        Ordering::Greater => 4,
    };
    Ok((bucket, z, false, x.0))
}

/// `Greater` when `a` paints above `b`.
pub fn compare(page: &Page<'_>, a: NodeId, b: NodeId) -> Result<Ordering, HostError> {
    if a == b {
        return Ok(Ordering::Equal);
    }
    let (ca, cb) = (contexts(page, a)?, contexts(page, b)?);
    let common = ca.iter().zip(&cb).take_while(|(x, y)| x == y).count();
    let shared = common.checked_sub(1).map(|i| ca[i]);
    let snap = page.snapshot();
    let side = |chain: &[NodeId], n: NodeId| -> (NodeId, bool, bool) {
        match chain.get(common) {
            Some(&c) => (c, true, false),
            None if Some(n) == shared || snap.parent(n).is_none() => (n, false, true),
            None => (n, false, false),
        }
    };
    let (xa, ctx_a, own_a) = side(&ca, a);
    let (xb, ctx_b, own_b) = side(&cb, b);
    if own_a || own_b {
        return Ok(if own_a {
            Ordering::Less
        } else {
            Ordering::Greater
        });
    }
    Ok(key(page, xa, b, ctx_a)?.cmp(&key(page, xb, a, ctx_b)?))
}

/// Sorts `items` top first.
pub fn sort_top_first(page: &Page<'_>, items: &mut [NodeId]) -> Result<(), HostError> {
    for i in 1..items.len() {
        let mut j = i;
        while j > 0 && compare(page, items[j], items[j - 1])? == Ordering::Greater {
            items.swap(j, j - 1);
            j -= 1;
        }
    }
    Ok(())
}
