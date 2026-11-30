//! The largest axis-aligned rectangle of a box that no obstacle covers. Each obstacle splits
//! every free piece it overlaps into the full-width strip above it, the full-height strip to
//! its right, the full-width strip below and the full-height strip to its left; pieces inside
//! other pieces are dropped. The largest piece by area wins, the later one on a tie (the order
//! the black-box cases showed: a left strip beats an equal top strip, a bottom strip an equal
//! right one).

use alloc::vec::Vec;

use super::{contains, intersection};
use crate::host::Rect;

fn rect(x: f64, y: f64, right: f64, bottom: f64) -> Option<Rect> {
    (right > x && bottom > y).then_some(Rect {
        x,
        y,
        width: right - x,
        height: bottom - y,
    })
}

fn split(piece: &Rect, o: &Rect) -> [Option<Rect>; 4] {
    [
        rect(piece.x, piece.y, piece.right(), o.y),
        rect(o.right(), piece.y, piece.right(), piece.bottom()),
        rect(piece.x, o.bottom(), piece.right(), piece.bottom()),
        rect(piece.x, piece.y, o.x, piece.bottom()),
    ]
}

/// The maximal free pieces of `target` after removing `obstacles`, in split order.
pub fn free_pieces(target: &Rect, obstacles: &[Rect]) -> Vec<Rect> {
    pieces(target, obstacles, true)
}

/// Every piece the splitting makes, in split order; with `prune`, pieces inside other pieces
/// are dropped after each obstacle.
fn pieces(target: &Rect, obstacles: &[Rect], prune: bool) -> Vec<Rect> {
    let mut pieces = alloc::vec![*target];
    for o in obstacles {
        let mut next: Vec<Rect> = Vec::with_capacity(pieces.len() + 3);
        for p in &pieces {
            match intersection(p, o) {
                None => next.push(*p),
                Some(cut) => next.extend(split(p, &cut).into_iter().flatten()),
            }
        }
        if !prune {
            pieces = next;
            continue;
        }
        let keep: Vec<bool> = (0..next.len())
            .map(|i| {
                !next.iter().enumerate().any(|(j, q)| {
                    j != i && contains(q, &next[i]) && (!contains(&next[i], q) || j < i)
                })
            })
            .collect();
        pieces = next
            .into_iter()
            .zip(keep)
            .filter_map(|(p, k)| k.then_some(p))
            .collect();
    }
    pieces
}

/// The largest free piece by area (the later on a tie); `None` when nothing is free.
pub fn largest_free_rect(target: &Rect, obstacles: &[Rect]) -> Option<Rect> {
    largest(&free_pieces(target, obstacles))
}

/// The largest of `pieces` by area, the later on a tie.
pub fn largest(pieces: &[Rect]) -> Option<Rect> {
    let mut best: Option<Rect> = None;
    for &p in pieces {
        if best.is_none_or(|b| p.width * p.height >= b.width * b.height) {
            best = Some(p);
        }
    }
    best
}

/// The smallest piece by area (the earlier on a tie) of the unpruned splitting, where the
/// offset check measures from (observed: a big target under small ones measures from a thin
/// strip, including strips that lie inside larger pieces).
pub fn smallest_free_rect(target: &Rect, obstacles: &[Rect]) -> Option<Rect> {
    let mut best: Option<Rect> = None;
    for p in pieces(target, obstacles, false) {
        if best.is_none_or(|b| p.width * p.height < b.width * b.height) {
            best = Some(p);
        }
    }
    best
}
