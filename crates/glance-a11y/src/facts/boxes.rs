//! Every element box that hit testing can find, indexed for point queries: the elements a
//! point lies in, without asking the page. Built once per run, on first use, from the border
//! boxes and styles the Page already memoises. Elements that hit testing skips are left out:
//! anything not rendered (`display: none` subtrees, `visibility: hidden|collapse`),
//! `pointer-events: none`, and empty boxes.

use alloc::vec::Vec;

use super::visibility::is_hidden_for_everyone;
use crate::host::{HostError, Pseudo, Rect};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::{Display, PointerEvents};

/// Side of a grid cell in CSS px.
const CELL: f64 = 256.0;

/// A uniform grid over the boxes: each cell lists the boxes that touch it.
pub struct BoxIndex {
    min_x: f64,
    min_y: f64,
    cols: usize,
    rows: usize,
    cells: Vec<Vec<u32>>,
    rects: Vec<(NodeId, Rect)>,
}

fn contains(r: &Rect, x: f64, y: f64) -> bool {
    x >= r.x && x < r.right() && y >= r.y && y < r.bottom()
}

impl BoxIndex {
    fn build(rects: Vec<(NodeId, Rect)>) -> Self {
        let min_x = rects.iter().map(|(_, r)| r.x).fold(0.0, f64::min);
        let min_y = rects.iter().map(|(_, r)| r.y).fold(0.0, f64::min);
        let max_x = rects.iter().map(|(_, r)| r.right()).fold(1.0, f64::max);
        let max_y = rects.iter().map(|(_, r)| r.bottom()).fold(1.0, f64::max);
        let cols = (libm::floor((max_x - min_x) / CELL) as usize + 1).min(4096);
        let rows = (libm::floor((max_y - min_y) / CELL) as usize + 1).min(1 << 16);
        let mut idx = Self {
            min_x,
            min_y,
            cols,
            rows,
            cells: (0..cols * rows).map(|_| Vec::new()).collect(),
            rects,
        };
        for (i, (_, r)) in idx.rects.iter().enumerate() {
            let (c0, r0) = idx.cell_of(r.x, r.y);
            let (c1, r1) = idx.cell_of(r.right(), r.bottom());
            for row in r0..=r1 {
                for col in c0..=c1 {
                    idx.cells[row * cols + col].push(i as u32);
                }
            }
        }
        idx
    }

    fn cell_of(&self, x: f64, y: f64) -> (usize, usize) {
        let clamp = |v: f64, n: usize| (libm::floor(v / CELL).max(0.0) as usize).min(n - 1);
        (
            clamp(x - self.min_x, self.cols),
            clamp(y - self.min_y, self.rows),
        )
    }

    /// The indexed elements whose border box contains the point (left and top edges in, right
    /// and bottom out, as hit testing counts them), in tree order.
    pub fn at(&self, x: f64, y: f64) -> Vec<NodeId> {
        let (col, row) = self.cell_of(x, y);
        let mut out: Vec<NodeId> = self.cells[row * self.cols + col]
            .iter()
            .map(|&i| &self.rects[i as usize])
            .filter(|(_, r)| contains(r, x, y))
            .map(|(n, _)| *n)
            .collect();
        out.sort_unstable();
        out
    }
}

fn indexed(page: &Page<'_>, n: NodeId) -> Result<Option<Rect>, HostError> {
    if is_hidden_for_everyone(page, n)? {
        return Ok(None);
    }
    let s = page.style(n, Pseudo::None)?;
    if s.pointer_events == PointerEvents::None || s.display == Display::Contents {
        return Ok(None);
    }
    let r = page.border_box(n)?;
    Ok((r.width > 0.0 && r.height > 0.0).then_some(r))
}

/// The run's box index, built on first use.
pub fn box_index<'p>(page: &'p Page<'_>) -> Result<&'p BoxIndex, HostError> {
    let cell = &page.facts().boxes;
    if let Some(idx) = cell.get() {
        return Ok(idx);
    }
    let snap = page.snapshot();
    let mut rects = Vec::new();
    for n in snap.nodes().filter(|&n| snap.is_element(n)) {
        if let Some(r) = indexed(page, n)? {
            rects.push((n, r));
        }
    }
    Ok(cell.get_or_init(|| BoxIndex::build(rects)))
}
