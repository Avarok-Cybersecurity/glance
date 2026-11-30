//! The free-rectangle splitting and the neighbour grid (src/geometry).

use glance_a11y::geometry::{Grid, free_pieces, largest_free_rect, smallest_free_rect};
use glance_a11y::host::Rect;

fn r(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect {
        x,
        y,
        width: w,
        height: h,
    }
}

#[test]
fn a_cover_on_one_corner_leaves_the_larger_strip() {
    // A 40x40 box under a 40x40 box at its bottom-right corner keeps a 20x40 strip.
    let free = largest_free_rect(&r(10.0, 10.0, 40.0, 40.0), &[r(30.0, 30.0, 40.0, 40.0)]);
    assert_eq!(free, Some(r(10.0, 10.0, 20.0, 40.0)));
}

#[test]
fn a_box_covered_entirely_has_no_free_piece() {
    assert_eq!(
        largest_free_rect(&r(0.0, 0.0, 10.0, 10.0), &[r(-1.0, -1.0, 12.0, 12.0)]),
        None
    );
}

#[test]
fn pruning_drops_pieces_inside_others_but_the_smallest_sees_them() {
    let big = r(10.0, 10.0, 60.0, 60.0);
    let covers = [r(12.0, 12.0, 8.0, 8.0), r(60.0, 60.0, 8.0, 8.0)];
    let pruned = free_pieces(&big, &covers);
    assert!(
        pruned.iter().all(|p| p.width * p.height >= 120.0),
        "{pruned:?}"
    );
    let s = smallest_free_rect(&big, &covers).expect("free");
    assert_eq!(s.width * s.height, 100.0, "a 2x50 strip inside a 2x60 one");
}

#[test]
fn the_grid_finds_overlapping_rects_only() {
    let rects = [
        r(0.0, 0.0, 10.0, 10.0),
        r(200.0, 200.0, 10.0, 10.0),
        r(5.0, 5.0, 300.0, 2.0),
    ];
    let mut hits = Grid::new(&rects, 64.0).query(&r(0.0, 0.0, 20.0, 20.0));
    hits.sort_unstable();
    assert_eq!(hits, [0, 2]);
}
