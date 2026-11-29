//! Painted pseudo-elements (docs/spec/rules-visual-color-contrast-2.md § Pseudo-elements): a
//! generated, absolutely positioned `::before`/`::after` box with a background, at least
//! `pseudoSizeThreshold` of the element's area, makes the background unknown
//! (`pseudoContent`). Text-only pseudo-elements do not matter (#93). In-flow ones never count:
//! that is why the inline-block 4×4 box of #33 stays out even at a 0.001 threshold (#64), and
//! MDN's static 20×20 menu icons are judged normally.

use super::background::color_of;
use super::px;
use crate::engine::rule::CheckError;
use crate::host::Pseudo;
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::Position;

fn generated(content: &str) -> bool {
    !matches!(content.trim(), "none" | "normal" | "")
}

/// True when a painted pseudo-element of `owner` is at least `threshold` of the area of the
/// text element `n`. The owner is the element itself or any element painted under it: an
/// ancestor's "Note" label counts wherever it sits (WHATWG's notes and examples).
pub fn has_large_pseudo(
    page: &Page<'_>,
    owner: NodeId,
    n: NodeId,
    threshold: f64,
) -> Result<bool, CheckError> {
    let own = page.border_box(n)?;
    let area = own.width * own.height;
    for which in [Pseudo::Before, Pseudo::After] {
        if !generated(page.pseudo_content(owner, which)?) {
            continue;
        }
        let s = page.style(owner, which)?;
        if !matches!(s.position, Position::Absolute | Position::Fixed) {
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
