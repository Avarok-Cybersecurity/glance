//! Every rendered element box, indexed for point queries: the elements a point lies in,
//! without asking the page. Built once per run, on first use, from the border boxes and styles
//! the Page already memoises. Left out: anything not rendered (`display: none` subtrees,
//! `visibility: hidden|collapse`), `display: contents` and empty boxes. `pointer-events: none`
//! boxes are kept: hit testing skips them, color-contrast does not (x-pe-none-cover).

use alloc::vec::Vec;

use super::visibility::is_hidden_for_everyone;
use crate::geometry::{Grid, intersection};
use crate::host::{HostError, Pseudo, Rect};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::Display;

/// Side of a grid cell in CSS px.
const CELL: f64 = 256.0;

/// The boxes, with a uniform grid over them for point queries.
pub struct BoxIndex {
    grid: Grid,
    rects: Vec<(NodeId, Rect)>,
}

fn contains(r: &Rect, x: f64, y: f64) -> bool {
    x >= r.x && x < r.right() && y >= r.y && y < r.bottom()
}

impl BoxIndex {
    fn build(rects: Vec<(NodeId, Rect)>) -> Self {
        let plain: Vec<Rect> = rects.iter().map(|&(_, r)| r).collect();
        Self {
            grid: Grid::new(&plain, CELL),
            rects,
        }
    }

    /// The indexed elements whose border box contains the point (left and top edges in, right
    /// and bottom out, as hit testing counts them), in tree order.
    pub fn at(&self, x: f64, y: f64) -> Vec<NodeId> {
        let point = Rect {
            x,
            y,
            width: 0.0,
            height: 0.0,
        };
        let mut out: Vec<NodeId> = self
            .grid
            .query(&point)
            .into_iter()
            .map(|i| &self.rects[i as usize])
            .filter(|(_, r)| contains(r, x, y))
            .map(|(n, _)| *n)
            .collect();
        out.sort_unstable();
        out
    }

    /// The indexed elements whose border box overlaps `area` with some area, in tree order.
    pub fn overlapping(&self, area: &Rect) -> Vec<(NodeId, Rect)> {
        let mut out: Vec<(NodeId, Rect)> = self
            .grid
            .query(area)
            .into_iter()
            .map(|i| self.rects[i as usize])
            .filter(|(_, r)| intersection(r, area).is_some())
            .collect();
        out.sort_unstable_by_key(|&(n, _)| n);
        out
    }
}

fn indexed(page: &Page<'_>, n: NodeId) -> Result<Option<Rect>, HostError> {
    if is_hidden_for_everyone(page, n)? {
        return Ok(None);
    }
    let s = page.style(n, Pseudo::None);
    if s.display()? == Display::Contents {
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
