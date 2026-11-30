//! A uniform grid over rects for neighbour queries: each cell lists the rects touching it.

use alloc::vec::Vec;

use crate::host::Rect;

/// Side of a cell in CSS px; about twice the default 24px target spacing.
const CELL: f64 = 64.0;
/// Bounds on the grid so a huge page cannot allocate without limit; far rects share edge cells.
const MAX_CELLS: usize = 1 << 20;

pub struct Grid {
    min_x: f64,
    min_y: f64,
    cols: usize,
    rows: usize,
    cells: Vec<Vec<u32>>,
}

impl Grid {
    /// Indexes `rects` by position; item `i` is reported as `i`.
    pub fn new(rects: &[Rect]) -> Self {
        let min_x = rects.iter().map(|r| r.x).fold(0.0, f64::min);
        let min_y = rects.iter().map(|r| r.y).fold(0.0, f64::min);
        let max_x = rects.iter().map(Rect::right).fold(1.0, f64::max);
        let max_y = rects.iter().map(Rect::bottom).fold(1.0, f64::max);
        let cols = (libm::floor((max_x - min_x) / CELL) as usize + 1).clamp(1, 4096);
        let rows = (libm::floor((max_y - min_y) / CELL) as usize + 1).clamp(1, MAX_CELLS / cols);
        let mut g = Self {
            min_x,
            min_y,
            cols,
            rows,
            cells: (0..cols * rows).map(|_| Vec::new()).collect(),
        };
        for (i, r) in rects.iter().enumerate() {
            let (c0, r0, c1, r1) = g.span(r.x, r.y, r.right(), r.bottom());
            for row in r0..=r1 {
                for col in c0..=c1 {
                    g.cells[row * g.cols + col].push(i as u32);
                }
            }
        }
        g
    }

    fn cell(&self, v: f64, min: f64, n: usize) -> usize {
        let c = libm::floor((v - min) / CELL);
        if c <= 0.0 { 0 } else { (c as usize).min(n - 1) }
    }

    fn span(&self, x0: f64, y0: f64, x1: f64, y1: f64) -> (usize, usize, usize, usize) {
        (
            self.cell(x0, self.min_x, self.cols),
            self.cell(y0, self.min_y, self.rows),
            self.cell(x1, self.min_x, self.cols),
            self.cell(y1, self.min_y, self.rows),
        )
    }

    /// The items whose rects may touch the area, each once, in ascending order.
    pub fn query(&self, area: &Rect) -> Vec<u32> {
        let (c0, r0, c1, r1) = self.span(area.x, area.y, area.right(), area.bottom());
        let mut out = Vec::new();
        for row in r0..=r1 {
            for col in c0..=c1 {
                out.extend_from_slice(&self.cells[row * self.cols + col]);
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }
}
