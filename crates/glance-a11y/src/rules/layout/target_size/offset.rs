//! The `target-offset` check, option `minOffset` (docs/spec/rules-visual-target-size-1.md).
//! The target is measured from the centre c of each piece of its unpruned free splitting, of
//! each line box when inline (facts::target_paint); each neighbour keeps its smallest offset
//! over those centres (observed). Every neighbour target (not one ignoring it,
//! facts::target_pairs; not wholly hidden, not of zero width or height) is measured by
//! edge = twice the distance from c to its nearest edge piece, and, when its box or its largest
//! free piece is below `minOffset` either way, by the smaller of edge and circle = twice the
//! distance from c to the centre of the bounds of its free pieces, less `minOffset`. Distances
//! are rounded to one decimal first (observed). `closestOffset` is the smallest, capped at
//! `minOffset` and floored at 0. Fails with every neighbour closer than `minOffset` related, in
//! document order; cannot tell (`nonTabbableNeighbor`) when all of those are outside the tab
//! order. A wholly hidden target, or one of zero width or height, passes. A target ten times
//! `minOffset` both ways passes first, with `{messageKey: large, minOffset}` (size.rs `large`).

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use serde_json::{Value, json};

use super::round1;
use super::size::{large, large_data, number};
use crate::engine::rule::{CheckError, CheckOptions, CheckOutcome, Tri};
use crate::facts::target_paint::uncovered;
use crate::facts::target_pairs::ignore_each_other;
use crate::facts::targets::{TargetIndex, targets};
use crate::geometry::{best, distance, distance_to_rect};
use crate::host::Rect;
use crate::page::Page;
use crate::snapshot::NodeId;

pub(super) fn offset_data(key: Option<&str>, closest: f64, min: Option<f64>) -> Value {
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

/// Adds to `close` each neighbour closer than `min` to `c`, keeping its smallest offset.
fn measure(
    page: &Page<'_>,
    idx: &TargetIndex,
    i: u32,
    c: (f64, f64),
    min: f64,
    close: &mut BTreeMap<u32, f64>,
) -> Result<(), CheckError> {
    let reach = if min.is_nan() { 0.0 } else { min };
    let area = Rect {
        x: c.0 - reach,
        y: c.1 - reach,
        width: 2.0 * reach,
        height: 2.0 * reach,
    };
    for j in idx.grid.query(&area) {
        let other = &idx.items[j as usize];
        let empty = other.rect.width <= 0.0 || other.rect.height <= 0.0;
        if j == i || empty || ignore_each_other(page, idx, i, j) {
            continue;
        }
        let ou = uncovered(page, j)?;
        let (Some(of), Some(oc)) = (best(&ou.pieces, None), ou.neighbour_centre) else {
            continue;
        };
        if !ou.covered_by.is_empty() {
            continue;
        }
        let small = |r: &Rect| r.width < min || r.height < min;
        let circle = 2.0 * (round1(distance(c, oc)) - min / 2.0);
        let near = ou
            .edge_pieces
            .iter()
            .map(|r| distance_to_rect(c, r))
            .fold(f64::INFINITY, f64::min);
        let edge = 2.0 * round1(near);
        let offset = if small(&other.rect) || small(&of) {
            circle.min(edge)
        } else {
            edge
        };
        if offset < min {
            let e = close.entry(j).or_insert(offset);
            *e = e.min(offset);
        }
    }
    Ok(())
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
    if large(&idx.items[i as usize].rect, min_opt) {
        return Ok(CheckOutcome::with_data(
            Tri::True,
            large_data("minOffset", min_opt),
        ));
    }
    if page.fast() {
        return super::fast::target_offset(page, n, o);
    }
    let u = uncovered(page, i)?;
    let me = &idx.items[i as usize].rect;
    let pass = || {
        Ok(CheckOutcome::with_data(
            Tri::True,
            offset_data(None, min, min_opt),
        ))
    };
    let empty = me.width <= 0.0 || me.height <= 0.0;
    if empty || !u.covered_by.is_empty() || u.offset_centres.is_empty() {
        return pass();
    }
    let mut near = BTreeMap::new();
    for &c in &u.offset_centres {
        measure(page, idx, i, c, min, &mut near)?;
    }
    let closest = near.values().fold(min, |a, &b| a.min(b)).max(0.0);
    let mut close: Vec<u32> = near.into_keys().collect();
    close.sort_unstable_by_key(|&j| idx.items[j as usize].node);
    if close.is_empty() {
        return Ok(CheckOutcome::with_data(
            Tri::True,
            offset_data(None, closest, min_opt),
        ));
    }
    let related: Vec<NodeId> = close.iter().map(|&j| idx.items[j as usize].node).collect();
    if close.iter().all(|&j| !idx.items[j as usize].tabbable) {
        let d = offset_data(Some("nonTabbableNeighbor"), closest, min_opt);
        return Ok(CheckOutcome {
            result: Tri::Undefined,
            data: d,
            related,
        });
    }
    Ok(CheckOutcome {
        result: Tri::False,
        data: offset_data(None, closest, min_opt),
        related,
    })
}
