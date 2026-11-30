//! The free-rectangle splitting and the neighbour grid (src/geometry).

use glance_a11y::geometry::{Grid, all_free_pieces, best_free_rect, free_pieces};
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
    let free = best_free_rect(
        &r(10.0, 10.0, 40.0, 40.0),
        &[r(30.0, 30.0, 40.0, 40.0)],
        None,
    );
    assert_eq!(free, Some(r(10.0, 10.0, 20.0, 40.0)));
}

#[test]
fn a_box_covered_entirely_has_no_free_piece() {
    assert_eq!(
        best_free_rect(
            &r(0.0, 0.0, 10.0, 10.0),
            &[r(-1.0, -1.0, 12.0, 12.0)],
            Some(24.0)
        ),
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
    let all = all_free_pieces(&big, &covers);
    assert!(
        all.iter().any(|p| p.width * p.height == 100.0),
        "a 2x50 strip inside a 2x60 one"
    );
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

#[test]
fn a_piece_meeting_the_minimum_beats_a_larger_one_that_does_not() {
    // 54x300 under a 30x270 cover: the 24x300 strip right and the 54x30 strip below both
    // meet 24, and the larger wins; 80x30 under 40x8 leaves 80x22 and 24x30, and only the
    // smaller meets 24.
    let both = best_free_rect(
        &r(0.0, 0.0, 54.0, 300.0),
        &[r(0.0, 0.0, 30.0, 270.0)],
        Some(24.0),
    );
    assert_eq!(both, Some(r(30.0, 0.0, 24.0, 300.0)));
    let one = best_free_rect(
        &r(0.0, 0.0, 80.0, 30.0),
        &[r(16.0, -22.0, 40.0, 30.0)],
        Some(24.0),
    );
    assert_eq!(one, Some(r(56.0, 0.0, 24.0, 30.0)));
    let none = best_free_rect(
        &r(0.0, 0.0, 80.0, 30.0),
        &[r(16.0, -22.0, 40.0, 30.0)],
        None,
    );
    assert_eq!(
        none,
        Some(r(0.0, 8.0, 80.0, 22.0)),
        "without a minimum the largest wins"
    );
}
