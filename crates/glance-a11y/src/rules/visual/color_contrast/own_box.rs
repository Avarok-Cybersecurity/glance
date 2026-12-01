//! Where the text meets the edges of the boxes under it (docs/spec/rules-visual-color-contrast-4.md).
//!
//! - The element's own box, when it holds the middle of the sampled text, must also hold the
//!   point one pixel past it, `(floor(x) + 1, floor(y) + 1)`; otherwise the text counts as
//!   overlapped (x-own-box-column, x-own-box-row).
//! - The stack is read one pixel past that middle, or past the own box's middle when the box
//!   does not hold the text's (x-hit-point).
//! - Layers must cover the text that shows: every text box, less what an `overflow: hidden`
//!   box, the element's own included, cuts away (its own `clip` too; a box cut away wholly
//!   is left out). The element's own box takes part only for
//!   text on one line, and only for the boxes whose middle it holds (x-cover-*).

use super::sample::{Sample, visible_parts};
use super::stack::is_scroller;
use super::subject::Subject;
use crate::engine::rule::CheckError;
use crate::style::Overflow;
use alloc::vec::Vec;

use crate::host::{Pseudo, Rect};
use crate::page::Page;
use crate::snapshot::NodeId;

pub(super) fn holds(b: Rect, x: f64, y: f64) -> bool {
    b.x <= x && x <= b.right() && b.y <= y && y <= b.bottom()
}

/// Half a layout unit (1/64 px): boxes sit on that grid, so a point this far before a pixel
/// edge `p` lies in exactly the boxes with `left < p <= right`.
const NUDGE: f64 = 1.0 / 128.0;

/// Where the stack is read: one pixel past the middle of the sampled text, or past the middle
/// of the element's own box when that box does not hold the text's middle; a box takes part
/// when `left < p <= right` on both axes (x-hit-point).
pub fn hit_point(page: &Page<'_>, n: NodeId, x: f64, y: f64) -> Result<(f64, f64), CheckError> {
    let own = page.border_box(n)?;
    let (sx, sy) = if holds(own, x, y) {
        (x, y)
    } else {
        (own.x + own.width / 2.0, own.y + own.height / 2.0)
    };
    Ok((libm::floor(sx) + 1.0 - NUDGE, libm::floor(sy) + 1.0 - NUDGE))
}

/// True when the element's box holds the text's middle but not the pixel past it.
pub fn misses_next_pixel(page: &Page<'_>, n: NodeId, at: &Sample) -> Result<bool, CheckError> {
    let own = page.border_box(n)?;
    let next = (libm::floor(at.x) + 1.0, libm::floor(at.y) + 1.0);
    Ok(holds(own, at.x, at.y) && !holds(own, next.0, next.1))
}

/// The text that layers must cover: the visible part of every text box, each cut to the
/// element's own box on an axis it hides overflow on, or on both when it scrolls (none for a
/// control), and whether it all sits on one line.
pub struct Shown {
    pub lines: Vec<Rect>,
    pub one_line: bool,
}

pub fn shown(page: &Page<'_>, n: NodeId, subject: Subject) -> Result<Shown, CheckError> {
    let mut lines = Vec::new();
    if subject == Subject::Text {
        let own = page.border_box(n)?;
        let s = page.style(n, Pseudo::None);
        // A scroll container's own text is judged in view: only what its box shows takes part,
        // the rest left out (x-own-scroll-area).
        let scrolls = is_scroller(page, n)?;
        // Painting is cut by `clip` as well as `hidden`, though `clip` hides nothing from the
        // rule's applicability (x-clip-tiny-clip, x-clip-tiny-hidden-clip).
        let cuts = |o: Overflow| matches!(o, Overflow::Hidden | Overflow::Clip);
        let clip_x = scrolls || cuts(s.overflow_x()?);
        let clip_y = scrolls || cuts(s.overflow_y()?);
        for r in visible_parts(page, n)? {
            let (mut x0, mut y0, mut x1, mut y1) = (r.x, r.y, r.right(), r.bottom());
            if clip_x {
                (x0, x1) = (x0.max(own.x), x1.min(own.right()));
            }
            if clip_y {
                (y0, y1) = (y0.max(own.y), y1.min(own.bottom()));
            }
            if (clip_x && x1 <= x0) || (clip_y && y1 <= y0) {
                continue;
            }
            lines.push(Rect {
                x: x0,
                y: y0,
                width: (x1 - x0).max(0.0),
                height: (y1 - y0).max(0.0),
            });
        }
    }
    let one_line = lines
        .windows(2)
        .all(|w| w[0].y == w[1].y && w[0].bottom() == w[1].bottom());
    Ok(Shown { lines, one_line })
}
