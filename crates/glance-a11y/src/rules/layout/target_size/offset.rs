//! The `target-offset` check, option `minOffset` (docs/spec/rules-visual-target-size-1.md).
//! The target is measured from c, the centre of its smallest free piece (facts::target_paint);
//! every neighbour target (not an ancestor or descendant, not wholly hidden, not of zero
//! width or height) is measured:
//! an undersized one (largest free piece below `minOffset` either way) as twice the distance
//! from c to its own c, less `minOffset`; another as twice the distance from c to its nearest
//! free piece. Distances are rounded to one decimal first (observed). `closestOffset` is the
//! smallest, capped at `minOffset` and floored at 0. Fails with every neighbour closer than
//! `minOffset` related, in document order; cannot tell (`nonTabbableNeighbor`) when all of
//! those are outside the tab order. A wholly hidden target, or one of zero width or height,
//! passes.

use alloc::vec::Vec;
use serde_json::{Value, json};

use super::round1;
use super::size::number;
use crate::engine::rule::{CheckError, CheckOptions, CheckOutcome, Tri};
use crate::facts::target_paint::uncovered;
use crate::facts::targets::{related_in_tree, targets};
use crate::geometry::{distance, distance_to_rect};
use crate::host::Rect;
use crate::page::Page;
use crate::snapshot::NodeId;

fn data(key: Option<&str>, closest: f64, min: Option<f64>) -> Value {
    let mut d = serde_json::Map::new();
    if let Some(k) = key {
        d.insert("messageKey".into(), json!(k));
    }
    d.insert("closestOffset".into(), json!(round1(closest)));
    if let Some(m) = min {
        d.insert("minOffset".into(), json!(m));
    }
    Value::Object(d)
}

pub(super) fn target_offset(
    page: &Page<'_>,
    n: NodeId,
    o: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let min_opt = number("target-offset", o, "minOffset")?;
    let min = min_opt.unwrap_or(f64::NAN);
    let idx = targets(page)?;
    let i = idx
        .item(n)
        .ok_or_else(|| CheckError::new("Error", "target-offset: not a target"))?;
    let u = uncovered(page, i)?;
    let me = &idx.items[i as usize].rect;
    if me.width <= 0.0 || me.height <= 0.0 {
        return Ok(CheckOutcome::with_data(Tri::True, data(None, min, min_opt)));
    }
    let Some(c) = u.offset_centre.filter(|_| u.covered_by.is_none()) else {
        return Ok(CheckOutcome::with_data(Tri::True, data(None, min, min_opt)));
    };
    let reach = if min.is_nan() { 0.0 } else { min };
    let area = Rect {
        x: c.0 - reach,
        y: c.1 - reach,
        width: 2.0 * reach,
        height: 2.0 * reach,
    };
    let mut closest = min;
    let mut close: Vec<u32> = Vec::new();
    for j in idx.grid.query(&area) {
        let other = &idx.items[j as usize];
        let empty = other.rect.width <= 0.0 || other.rect.height <= 0.0;
        if j == i || empty || related_in_tree(page, n, other.node) {
            continue;
        }
        let ou = uncovered(page, j)?;
        let (Some(of), Some(oc)) = (ou.free, ou.offset_centre) else {
            continue;
        };
        if ou.covered_by.is_some() {
            continue;
        }
        let offset = if of.width < min || of.height < min {
            2.0 * (round1(distance(c, oc)) - min / 2.0)
        } else {
            let near = ou
                .pieces
                .iter()
                .map(|r| distance_to_rect(c, r))
                .fold(f64::INFINITY, f64::min);
            2.0 * round1(near)
        };
        if offset < min {
            close.push(j);
            closest = closest.min(offset);
        }
    }
    let closest = closest.max(0.0);
    if close.is_empty() {
        return Ok(CheckOutcome::with_data(
            Tri::True,
            data(None, closest, min_opt),
        ));
    }
    close.sort_unstable_by_key(|&j| idx.items[j as usize].node);
    let related: Vec<NodeId> = close.iter().map(|&j| idx.items[j as usize].node).collect();
    if close.iter().all(|&j| !idx.items[j as usize].tabbable) {
        let d = data(Some("nonTabbableNeighbor"), closest, min_opt);
        return Ok(CheckOutcome {
            result: Tri::Undefined,
            data: d,
            related,
        });
    }
    Ok(CheckOutcome {
        result: Tri::False,
        data: data(None, closest, min_opt),
        related,
    })
}
