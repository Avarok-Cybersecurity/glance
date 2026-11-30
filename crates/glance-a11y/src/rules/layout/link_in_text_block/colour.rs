//! The `link-in-text-block` check, options `requiredContrastRatio` and `allowSameColor`.
//! Both backgrounds are resolved first: a background image or gradient on the way makes the
//! check incomplete (`bgImage`, `bgGradient`), as does an element over the link's centre
//! (`bgOverlap`). Then text colours (each composited on its background) with a contrast of at
//! least the ratio pass, as do backgrounds with that contrast; identical colours pass when
//! allowed and the backgrounds are the same. A failure reports the text colours
//! (`fgContrast`) unless they are identical and allowed (`bgContrast`).

use alloc::vec::Vec;
use serde_json::{Value, json};

use super::{block_of, child_elements};
use crate::css::{Rgba, contrast_ratio, floor_ratio_2dp, parse_color};
use crate::engine::rule::{CheckError, CheckOptions, CheckOutcome, Tri};
use crate::geometry::centre;
use crate::host::{HostError, Pseudo};
use crate::page::Page;
use crate::snapshot::NodeId;

/// The page canvas under every background (Chrome's default).
const CANVAS: Rgba = Rgba::WHITE;

enum Backdrop {
    Colour(Rgba),
    Unknown(&'static str),
}

fn colour(v: &str) -> Result<Rgba, CheckError> {
    parse_color(v)
        .map_err(|_| CheckError::new("Error", alloc::format!("link-in-text-block: colour {v}")))
}

/// The background behind `n`: its own and its ancestors' background colours composited up to
/// the first opaque one, over the canvas.
fn backdrop(page: &Page<'_>, n: NodeId) -> Result<Backdrop, CheckError> {
    let mut layers: Vec<Rgba> = Vec::new();
    for e in core::iter::once(n).chain(page.snapshot().ancestors(n)) {
        let s = page.style(e, Pseudo::None)?;
        if s.background_image != "none" {
            let key = if s.background_image.contains("gradient(") {
                "bgGradient"
            } else {
                "bgImage"
            };
            return Ok(Backdrop::Unknown(key));
        }
        let c = colour(&s.background_color)?;
        if !c.is_transparent() {
            layers.push(c);
        }
        if c.is_opaque() {
            break;
        }
    }
    Ok(Backdrop::Colour(
        layers.iter().rev().fold(CANVAS, |under, &c| c.over(under)),
    ))
}

/// Something other than the link is topmost at its centre.
fn overlapped(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let (x, y) = centre(&page.border_box(n)?);
    let stack = page.elements_from_point(x, y)?;
    Ok(stack
        .first()
        .is_some_and(|&top| top != n && child_elements(page, n).any(|c| c == top)))
}

fn incomplete(key: &str, block: NodeId) -> CheckOutcome {
    CheckOutcome {
        result: Tri::Undefined,
        data: json!({ "messageKey": key }),
        related: alloc::vec![block],
    }
}

fn fail(
    block: NodeId,
    key: &str,
    ratio: f64,
    required: &Value,
    pair: (&str, Rgba, &str, Rgba),
) -> CheckOutcome {
    let mut d = serde_json::Map::new();
    d.insert("messageKey".into(), json!(key));
    d.insert("contrastRatio".into(), json!(floor_ratio_2dp(ratio)));
    if !required.is_null() {
        d.insert("requiredContrastRatio".into(), required.clone());
    }
    d.insert(pair.0.into(), json!(pair.1.to_hex()));
    d.insert(pair.2.into(), json!(pair.3.to_hex()));
    CheckOutcome {
        result: Tri::False,
        data: Value::Object(d),
        related: alloc::vec![block],
    }
}

pub(super) fn colour_check(
    page: &Page<'_>,
    n: NodeId,
    o: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let block = block_of(page, n)?
        .ok_or_else(|| CheckError::new("Error", "link-in-text-block: no block"))?;
    let required = o
        .get("requiredContrastRatio")
        .cloned()
        .unwrap_or(Value::Null);
    let min = required.as_f64().unwrap_or(f64::NAN);
    let allow_same = o
        .get("allowSameColor")
        .is_some_and(|v| v.as_bool() == Some(true));
    let (link_bg, block_bg) = match (backdrop(page, n)?, backdrop(page, block)?) {
        (Backdrop::Unknown(k), _) | (_, Backdrop::Unknown(k)) => return Ok(incomplete(k, block)),
        (Backdrop::Colour(a), Backdrop::Colour(b)) => (a, b),
    };
    if overlapped(page, n)? {
        return Ok(incomplete("bgOverlap", block));
    }
    let pass = CheckOutcome {
        result: Tri::True,
        data: Value::Null,
        related: alloc::vec![block],
    };
    let fg = colour(&page.style(n, Pseudo::None)?.color)?.over(link_bg);
    let parent_fg = colour(&page.style(block, Pseudo::None)?.color)?.over(block_bg);
    let fg_pair = ("nodeColor", fg, "parentColor", parent_fg);
    if fg.to_hex() != parent_fg.to_hex() {
        let ratio = contrast_ratio(fg, parent_fg);
        let bg_differs = link_bg.to_hex() != block_bg.to_hex();
        return Ok(
            if ratio >= min || (bg_differs && contrast_ratio(link_bg, block_bg) >= min) {
                pass
            } else {
                fail(block, "fgContrast", ratio, &required, fg_pair)
            },
        );
    }
    if !allow_same {
        return Ok(fail(block, "fgContrast", 1.0, &required, fg_pair));
    }
    if link_bg.to_hex() == block_bg.to_hex() {
        return Ok(pass);
    }
    let ratio = contrast_ratio(link_bg, block_bg);
    let bg_pair = (
        "nodeBackgroundColor",
        link_bg,
        "parentBackgroundColor",
        block_bg,
    );
    Ok(if ratio >= min {
        pass
    } else {
        fail(block, "bgContrast", ratio, &required, bg_pair)
    })
}
