//! The largest axis-aligned rectangle of a box that no obstacle covers. Each obstacle splits
//! every free piece it overlaps into the full-width strip above it, the full-height strip to
//! its right, the full-width strip below and the full-height strip to its left; pieces inside
//! other pieces are dropped. The largest piece by area among those meeting a minimum size both
//! ways wins, or the largest of all when none does (observed: a 24x30 strip beats an 80x22
//! one); the later one on a tie (a left strip beats an equal top strip, a bottom strip an equal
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

/// The best free piece (see `best`); `None` when nothing is free.
pub fn best_free_rect(target: &Rect, obstacles: &[Rect], min: Option<f64>) -> Option<Rect> {
    best(&free_pieces(target, obstacles), min)
}

/// The largest of `pieces` by area among those at least `min` wide and high, or of all of
/// them when none is (or `min` is `None`); the later on a tie.
pub fn best(pieces: &[Rect], min: Option<f64>) -> Option<Rect> {
    let meets = |r: &Rect| min.is_some_and(|m| r.width >= m && r.height >= m);
    let any_meets = pieces.iter().any(meets);
    let mut best: Option<Rect> = None;
    for p in pieces.iter().filter(|p| !any_meets || meets(p)) {
        if best.is_none_or(|b| p.width * p.height >= b.width * b.height) {
            best = Some(*p);
        }
    }
    best
}

/// Every piece of the unpruned splitting, including strips inside larger pieces: the offset
/// check measures from each one's centre and keeps the worst (observed).
pub fn all_free_pieces(target: &Rect, obstacles: &[Rect]) -> Vec<Rect> {
    pieces(target, obstacles, false)
}
