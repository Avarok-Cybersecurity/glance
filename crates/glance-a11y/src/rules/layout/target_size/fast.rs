//! Fast mode's `target-size` trade (conformance/fast/trades.json): no hit tests. A target is
//! judged from stored rects only where no other target could change the answer: a large one
//! that overlaps no target passes on size, and one with no target within `minOffset` of its box
//! passes on spacing. Everything else needs painting order or what covers it, so it is
//! "cannot tell", with no data.

use super::offset;
use super::size::{big_enough, number, size_data};
use crate::engine::rule::{CheckError, CheckOptions, CheckOutcome, Tri};
use crate::facts::target_pairs::ignore_each_other;
use crate::facts::targets::{Target, TargetIndex, targets};
use crate::geometry::intersection;
use crate::host::Rect;
use crate::page::Page;
use crate::snapshot::NodeId;

/// Margin over `minOffset` for the one-decimal rounding of measured distances.
const ROUNDING: f64 = 1.0;

fn item<'p>(idx: &'p TargetIndex, n: NodeId, check: &str) -> Result<(u32, &'p Target), CheckError> {
    let i = idx
        .item(n)
        .ok_or_else(|| CheckError::new("Error", alloc::format!("{check}: not a target")))?;
    Ok((i, &idx.items[i as usize]))
}

/// Whether some other target, not one ignoring this one, has a box within `reach` of `r`
/// (overlapping it when `reach` is 0).
fn any_near(page: &Page<'_>, idx: &TargetIndex, i: u32, r: &Rect, reach: f64) -> bool {
    let area = Rect {
        x: r.x - reach,
        y: r.y - reach,
        width: r.width + 2.0 * reach,
        height: r.height + 2.0 * reach,
    };
    idx.grid.query(&area).into_iter().any(|j| {
        let o = &idx.items[j as usize].rect;
        j != i
            && o.width > 0.0
            && o.height > 0.0
            && intersection(&area, o).is_some()
            && !ignore_each_other(page, idx, i, j)
    })
}

fn unknown() -> CheckOutcome {
    CheckOutcome::bare(Tri::Undefined)
}

pub(super) fn target_size(
    page: &Page<'_>,
    n: NodeId,
    o: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let min = number("target-size", o, "minSize")?;
    let idx = targets(page)?;
    let (i, me) = item(idx, n, "target-size")?;
    if !big_enough(&me.rect, min) || any_near(page, idx, i, &me.rect, 0.0) {
        return Ok(unknown());
    }
    Ok(CheckOutcome::with_data(
        Tri::True,
        size_data(None, min, &me.rect),
    ))
}

pub(super) fn target_offset(
    page: &Page<'_>,
    n: NodeId,
    o: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let min_opt = number("target-offset", o, "minOffset")?;
    let min = min_opt.unwrap_or(f64::NAN);
    let idx = targets(page)?;
    let (i, me) = item(idx, n, "target-offset")?;
    let reach = if min.is_nan() { 0.0 } else { min + ROUNDING };
    let empty = me.rect.width <= 0.0 || me.rect.height <= 0.0;
    if !empty && !min.is_nan() && any_near(page, idx, i, &me.rect, reach) {
        return Ok(unknown());
    }
    Ok(CheckOutcome::with_data(
        Tri::True,
        offset::offset_data(None, min, min_opt),
    ))
}
