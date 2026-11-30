//! Plane geometry over border boxes: free rectangles left by obstacles, distances, and a
//! uniform grid for neighbour queries. Pure functions of plain rects; nothing reads a page.

mod free_rect;
mod grid;

pub use free_rect::{all_free_pieces, best, best_free_rect, free_pieces};
pub use grid::Grid;

use crate::host::Rect;

/// The overlap of two rects, when it has an area.
pub fn intersection(a: &Rect, b: &Rect) -> Option<Rect> {
    let x = a.x.max(b.x);
    let y = a.y.max(b.y);
    let right = a.right().min(b.right());
    let bottom = a.bottom().min(b.bottom());
    (right > x && bottom > y).then_some(Rect {
        x,
        y,
        width: right - x,
        height: bottom - y,
    })
}

/// True when `outer` holds all of `inner`.
pub fn contains(outer: &Rect, inner: &Rect) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.right() <= outer.right()
        && inner.bottom() <= outer.bottom()
}

/// The smallest rect holding all of `rects`; `None` for none.
pub fn bounds(rects: &[Rect]) -> Option<Rect> {
    let first = rects.first()?;
    let (mut x, mut y, mut right, mut bottom) = (first.x, first.y, first.right(), first.bottom());
    for r in &rects[1..] {
        x = x.min(r.x);
        y = y.min(r.y);
        right = right.max(r.right());
        bottom = bottom.max(r.bottom());
    }
    Some(Rect {
        x,
        y,
        width: right - x,
        height: bottom - y,
    })
}

pub fn centre(r: &Rect) -> (f64, f64) {
    (r.x + r.width / 2.0, r.y + r.height / 2.0)
}

/// Euclidean distance between two points.
pub fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    libm::hypot(a.0 - b.0, a.1 - b.1)
}

/// Euclidean distance from a point to the nearest point of a rect (0 inside it).
pub fn distance_to_rect(p: (f64, f64), r: &Rect) -> f64 {
    let dx = (r.x - p.0).max(0.0).max(p.0 - r.right());
    let dy = (r.y - p.1).max(0.0).max(p.1 - r.bottom());
    libm::hypot(dx, dy)
}
