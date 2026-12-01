//! What covers a target: the targets painted above it (which reduce its usable area) and any
//! element above it whose box holds the whole target (which hides it). Order comes from hit
//! tests at the centre of the target and of each overlap, never from stored rects alone.

use alloc::vec::Vec;

use super::cache::memo;
use super::target_covers::non_target_covers;
use super::target_pairs::ignore_each_other;
use super::targets::{TargetIndex, targets};
use crate::geometry::{all_free_pieces, bounds, centre, contains, free_pieces, intersection};
use crate::host::{HostError, Pseudo, Rect};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::Display;

/// A target's uncovered part.
pub struct Uncovered {
    /// Items of the targets painted above this one that overlap it, in document order.
    pub above: Vec<u32>,
    /// The free pieces of its border box (pruned; empty when the targets above cover all of
    /// it): the checks pick one with geometry::best.
    pub pieces: Vec<Rect>,
    /// What a neighbour's distance to this target is to (the nearest): the free pieces of each
    /// line of an inline target (observed: a link wrapped round a neighbour is measured to its
    /// lines, not its bounding box), else of its border box.
    /// Where the offset check measures from: the centre of every piece of the unpruned
    /// splitting of each line (it keeps the worst); empty when nothing is free.
    pub offset_centres: Vec<(f64, f64)>,
    pub edge_pieces: Vec<Rect>,
    /// Where an undersized neighbour is measured to: the centre of the bounds of its free
    /// pieces (observed: a target with a small one at its corner is measured to its own centre).
    pub neighbour_centre: Option<(f64, f64)>,
    /// The elements above the target whose boxes hold all of it, in document order.
    pub covered_by: Vec<NodeId>,
}

impl Uncovered {
    /// Wholly hidden: by one covering element, or by the targets above it together.
    pub fn hidden(&self) -> bool {
        !self.covered_by.is_empty() || self.pieces.is_empty()
    }
}

/// Position of `n` in a topmost-first stack. Hit tests from the document report a node in a
/// shadow tree as its host, so a node not listed takes its nearest listed host's position.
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

/// Whether item `b` is painted above item `a` where they overlap. When the hit test finds
/// neither (both covered there, or not hit-testable), the later one in document order is.
fn is_above(
    page: &Page<'_>,
    idx: &TargetIndex,
    a: u32,
    b: u32,
    overlap: &Rect,
) -> Result<bool, HostError> {
    if let Some(v) = idx.order.borrow().get(&(a, b)) {
        return Ok(*v);
    }
    let (x, y) = centre(overlap);
    let stack = page.elements_from_point(x, y)?;
    let (na, nb) = (idx.items[a as usize].node, idx.items[b as usize].node);
    let v = match (depth(page, &stack, na), depth(page, &stack, nb)) {
        (Some(da), Some(db)) if da != db => db < da,
        (None, Some(_)) => true,
        (Some(_), None) => false,
        _ => nb > na,
    };
    let mut order = idx.order.borrow_mut();
    order.insert((a, b), v);
    order.insert((b, a), !v);
    Ok(v)
}

fn compute(page: &Page<'_>, idx: &TargetIndex, i: u32) -> Result<Uncovered, HostError> {
    let me = &idx.items[i as usize];
    let mut above = Vec::new();
    for j in idx.grid.query(&me.rect) {
        let other = &idx.items[j as usize];
        if j == i || ignore_each_other(page, idx, i, j) {
            continue;
        }
        if let Some(overlap) = intersection(&me.rect, &other.rect)
            && is_above(page, idx, i, j, &overlap)?
        {
            above.push(j);
        }
    }
    let rects: Vec<Rect> = above.iter().map(|&j| idx.items[j as usize].rect).collect();
    let pieces = free_pieces(&me.rect, &rects);
    let lines: Vec<Rect> = if page.style(me.node, Pseudo::None).display()? == Display::Inline {
        let all = page.client_rects(me.node)?.iter();
        all.filter(|r| r.width > 0.0 && r.height > 0.0)
            .copied()
            .collect()
    } else {
        alloc::vec![me.rect]
    };
    // The offset check splits around everything painted over the target, targets or not, in
    // document order (observed: p14 cases 110 to 113); the size check around targets only.
    let mut painted: Vec<(NodeId, Rect)> = above
        .iter()
        .map(|&j| (idx.items[j as usize].node, idx.items[j as usize].rect))
        .collect();
    painted.extend(non_target_covers(page, idx, i)?);
    painted.sort_unstable_by_key(|&(n, _)| n);
    let painted: Vec<Rect> = painted.into_iter().map(|(_, r)| r).collect();
    let neighbour_centre = bounds(&free_pieces(&me.rect, &painted)).map(|r| centre(&r));
    let offset_centres = lines
        .iter()
        .flat_map(|l| all_free_pieces(l, &painted))
        .map(|r| centre(&r))
        .collect();
    let edge_pieces = lines
        .iter()
        .flat_map(|l| free_pieces(l, &painted))
        .collect();
    let (x, y) = centre(&me.rect);
    let stack = page.elements_from_point(x, y)?;
    let mut covered_by = Vec::new();
    if let Some(d) = depth(page, &stack, me.node) {
        for &e in &stack[..d] {
            // A descendant covers only when it is a target itself (#nested).
            let descendant = page.snapshot().ancestors(e).any(|x| x == me.node);
            let counts = !descendant || idx.item(e).is_some();
            if counts && contains(&page.border_box(e)?, &me.rect) {
                covered_by.push(e);
            }
        }
    }
    covered_by.sort_unstable();
    Ok(Uncovered {
        above,
        pieces,
        offset_centres,
        edge_pieces,
        neighbour_centre,
        covered_by,
    })
}

/// The uncovered part of target item `i`, memoised.
pub fn uncovered<'p>(page: &'p Page<'_>, i: u32) -> Result<&'p Uncovered, HostError> {
    let idx = targets(page)?;
    memo(&idx.uncovered[i as usize], || compute(page, idx, i))
}
