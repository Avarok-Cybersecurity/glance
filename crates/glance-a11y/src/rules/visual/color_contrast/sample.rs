//! Where color-contrast samples the text: the middle of the part of its first text box that
//! no `overflow: hidden|clip` ancestor cuts away (cases #75, c6), or of a control's box.

use alloc::vec::Vec;

use super::subject::{Subject, text_rects};
use crate::engine::rule::CheckError;
use crate::host::{Pseudo, Rect};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::Overflow;

fn center(r: Rect) -> (f64, f64) {
    (r.x + r.width / 2.0, r.y + r.height / 2.0)
}

/// Where the text is sampled, and the text box the point lies in.
pub struct Sample {
    pub x: f64,
    pub y: f64,
    pub text: Rect,
}

/// The part of `r` that no `overflow: hidden|clip` ancestor of `n` cuts away.
fn visible_part(page: &Page<'_>, n: NodeId, r: Rect) -> Result<Option<Rect>, CheckError> {
    let (mut x0, mut y0, mut x1, mut y1) = (r.x, r.y, r.right(), r.bottom());
    for a in page.snapshot().ancestors(n) {
        let s = page.style(a, Pseudo::None)?;
        let clips = |o: Overflow| matches!(o, Overflow::Hidden | Overflow::Clip);
        if !(clips(s.overflow_x) || clips(s.overflow_y)) {
            continue;
        }
        let b = page.border_box(a)?;
        if clips(s.overflow_x) {
            (x0, x1) = (x0.max(b.x), x1.min(b.right()));
        }
        if clips(s.overflow_y) {
            (y0, y1) = (y0.max(b.y), y1.min(b.bottom()));
        }
    }
    Ok((x1 > x0 && y1 > y0).then_some(Rect {
        x: x0,
        y: y0,
        width: x1 - x0,
        height: y1 - y0,
    }))
}

/// The middles of the visible parts of every text box (none for a control).
pub fn text_points(
    page: &Page<'_>,
    n: NodeId,
    subject: Subject,
) -> Result<Vec<(f64, f64)>, CheckError> {
    let mut out = Vec::new();
    if subject == Subject::Control {
        return Ok(out);
    }
    for r in text_rects(page, n)? {
        if r.width > 0.0
            && r.height > 0.0
            && let Some(v) = visible_part(page, n, r)?
        {
            out.push(center(v));
        }
    }
    Ok(out)
}

/// The middle of the visible part of the first text box that has one (of the control's box).
pub fn sample(page: &Page<'_>, n: NodeId, subject: Subject) -> Result<Sample, CheckError> {
    let rects = match subject {
        Subject::Text => text_rects(page, n)?,
        Subject::Control => alloc::vec![page.border_box(n)?],
    };
    let rects: Vec<Rect> = rects
        .into_iter()
        .filter(|r| r.width > 0.0 && r.height > 0.0)
        .collect();
    for &r in &rects {
        if let Some(v) = visible_part(page, n, r)? {
            let (x, y) = center(v);
            return Ok(Sample { x, y, text: r });
        }
    }
    let r = match rects.first() {
        Some(&r) => r,
        None => page.border_box(n)?,
    };
    let (x, y) = center(r);
    Ok(Sample { x, y, text: r })
}
