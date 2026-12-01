//! The `target-size` check, option `minSize`: the target's uncovered rect (facts::target_paint)
//! is at least `minSize` wide and high. Data `{minSize, width, height}` (one decimal), with
//! `messageKey` `obscured` (wholly covered: passes, related = every cover, in document order),
//! `partiallyObscured` (targets above made it too small: fails, related = them) or
//! `partiallyObscuredNonTabbable` (only because of targets outside the tab order: cannot tell,
//! related = those). A target already too small reports its whole box and no related nodes.
//! A target that does not pass outright and has content overflowing it (overflow.rs) cannot be
//! told: data `{minSize, messageKey: contentOverflow}`, related = that content. Before all of
//! that, a `large` target (ten times `minSize` both ways) passes with `{messageKey: large,
//! minSize}`, in fast mode too.

use alloc::vec::Vec;
use serde_json::{Value, json};

use super::overflow::overflowing;
use super::round1;
use crate::engine::rule::{CheckError, CheckOptions, CheckOutcome, Tri};
use crate::facts::target_paint::uncovered;
use crate::facts::targets::targets;
use crate::geometry::{best, best_free_rect};
use crate::host::Rect;
use crate::page::Page;
use crate::snapshot::NodeId;

/// A number option; absent options behave as `undefined` (every comparison false).
pub(super) fn number(check: &str, o: &CheckOptions, key: &str) -> Result<Option<f64>, CheckError> {
    match o.get(key) {
        None => Ok(None),
        Some(v) => v
            .as_f64()
            .map(Some)
            .ok_or_else(|| CheckError::bad_options(check, "a size option must be a number")),
    }
}

pub(super) fn big_enough(r: &Rect, min: Option<f64>) -> bool {
    min.is_none_or(|m| r.width >= m && r.height >= m)
}

/// A target at least ten times `min` wide and high passes either check outright, whatever
/// covers, overflows or neighbours it: the box is measured, not its free part (observed:
/// 240x240 at the default 24, 239x300 not, 300x300 at `minSize` 30). Lengths are rounded to
/// one decimal first: 239.953125 counts as 240, 239.9375 does not.
pub(super) fn large(r: &Rect, min: Option<f64>) -> bool {
    min.is_some_and(|m| round1(r.width) >= 10.0 * m && round1(r.height) >= 10.0 * m)
}

/// The data of a `large` pass: `messageKey` then the option (`minSize` or `minOffset`).
pub(super) fn large_data(option: &str, min: Option<f64>) -> Value {
    let mut d = serde_json::Map::new();
    d.insert("messageKey".into(), json!("large"));
    if let Some(m) = min {
        d.insert(option.into(), json!(m));
    }
    Value::Object(d)
}

pub(super) fn size_data(key: Option<&str>, min: Option<f64>, r: &Rect) -> Value {
    let mut d = serde_json::Map::new();
    if let Some(k) = key {
        d.insert("messageKey".into(), json!(k));
    }
    if let Some(m) = min {
        d.insert("minSize".into(), json!(m));
    }
    d.insert("width".into(), json!(round1(r.width)));
    d.insert("height".into(), json!(round1(r.height)));
    Value::Object(d)
}

fn overflow_data(min: Option<f64>) -> Value {
    let mut d = serde_json::Map::new();
    if let Some(m) = min {
        d.insert("minSize".into(), json!(m));
    }
    d.insert("messageKey".into(), json!("contentOverflow"));
    Value::Object(d)
}

pub(super) fn target_size(
    page: &Page<'_>,
    n: NodeId,
    o: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let min = number("target-size", o, "minSize")?;
    let idx = targets(page)?;
    let i = idx
        .item(n)
        .ok_or_else(|| CheckError::new("Error", "target-size: not a target"))?;
    let me = &idx.items[i as usize];
    if large(&me.rect, min) {
        return Ok(CheckOutcome::with_data(
            Tri::True,
            large_data("minSize", min),
        ));
    }
    if page.fast() {
        return super::fast::target_size(page, n, o);
    }
    let u = uncovered(page, i)?;
    let nodes = |items: &[u32]| -> Vec<NodeId> {
        items.iter().map(|&j| idx.items[j as usize].node).collect()
    };
    let open = if u.covered_by.is_empty() {
        best(&u.pieces, min)
    } else {
        None
    };
    if let Some(free) = open.filter(|f| big_enough(&me.rect, min) && big_enough(f, min)) {
        return Ok(CheckOutcome {
            result: Tri::True,
            data: size_data(None, min, &free),
            related: nodes(&u.above),
        });
    }
    let spilled = overflowing(page, n, &me.rect)?;
    if !spilled.is_empty() {
        return Ok(CheckOutcome {
            result: Tri::Undefined,
            data: overflow_data(min),
            related: spilled,
        });
    }
    let obscured = json!({ "messageKey": "obscured" });
    if !u.covered_by.is_empty() {
        return Ok(CheckOutcome {
            result: Tri::True,
            data: obscured,
            related: u.covered_by.clone(),
        });
    }
    let Some(free) = best(&u.pieces, min) else {
        return Ok(CheckOutcome {
            result: Tri::True,
            data: obscured,
            related: nodes(&u.above),
        });
    };
    if !big_enough(&me.rect, min) {
        return Ok(CheckOutcome::with_data(
            Tri::False,
            size_data(None, min, &me.rect),
        ));
    }
    let (tab, untab): (Vec<u32>, Vec<u32>) = u
        .above
        .iter()
        .partition(|&&j| idx.items[j as usize].tabbable);
    let tab_rects: Vec<Rect> = tab.iter().map(|&j| idx.items[j as usize].rect).collect();
    let tabbable_only = best_free_rect(&me.rect, &tab_rects, min);
    if !untab.is_empty() && tabbable_only.is_some_and(|r| big_enough(&r, min)) {
        let d = size_data(Some("partiallyObscuredNonTabbable"), min, &free);
        return Ok(CheckOutcome {
            result: Tri::Undefined,
            data: d,
            related: nodes(&untab),
        });
    }
    let d = size_data(Some("partiallyObscured"), min, &free);
    Ok(CheckOutcome {
        result: Tri::False,
        data: d,
        related: nodes(&u.above),
    })
}
