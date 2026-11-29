//! Painted pseudo-elements (docs/spec/rules-visual-color-contrast-2.md § Pseudo-elements): a
//! generated `::before`/`::after` box with a background, at least `pseudoSizeThreshold` of the
//! element's area, makes the background unknown (`pseudoContent`). Text-only pseudo-elements
//! do not matter (#93); a 4×4 box stays below even a 0.001 threshold (#64).

use super::background::color_of;
use super::px;
use crate::engine::rule::CheckError;
use crate::host::Pseudo;
use crate::page::Page;
use crate::snapshot::NodeId;

fn generated(content: &str) -> bool {
    !matches!(content.trim(), "none" | "normal" | "")
}

/// True when a painted pseudo-element covers enough of the element.
pub fn has_large_pseudo(page: &Page<'_>, n: NodeId, threshold: f64) -> Result<bool, CheckError> {
    let own = page.border_box(n)?;
    let area = own.width * own.height;
    for which in [Pseudo::Before, Pseudo::After] {
        let s = page.style(n, which)?;
        if !generated(&s.content) {
            continue;
        }
        let painted =
            !color_of(&s.background_color)?.is_transparent() || s.background_image.trim() != "none";
        if !painted {
            continue;
        }
        let (Some(w), Some(h)) = (px(&s.width), px(&s.height)) else {
            continue;
        };
        if area > 0.0 && w * h / area >= threshold {
            return Ok(true);
        }
    }
    Ok(false)
}
