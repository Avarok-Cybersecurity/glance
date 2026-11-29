//! The text colour (docs/spec/rules-visual-color-contrast-1.md § Foreground colour): computed
//! `color`, or the stroke colour when `-webkit-text-stroke-width` reaches `textStrokeEmMin`
//! em; its alpha multiplied by the opacity of the element and its ancestors up to the nearest
//! one whose background it sits on (that one's opacity fades the background and the text
//! together, case e1); composited over the resolved background.

use super::background::color_of;
use super::px;
use crate::css::Rgba;
use crate::engine::rule::CheckError;
use crate::host::Pseudo;
use crate::page::Page;
use crate::snapshot::NodeId;

/// The text's own colour before opacity and compositing: the stroke colour when the stroke is
/// at least `stroke_em_min` em wide (inclusive), else `color`.
pub fn text_color(
    page: &Page<'_>,
    n: NodeId,
    font_size: f64,
    stroke_em_min: f64,
) -> Result<Rgba, CheckError> {
    let s = page.style(n, Pseudo::None)?;
    let stroke = px(&s.text_stroke_width).unwrap_or(0.0);
    if stroke > 0.0 && stroke >= stroke_em_min * font_size {
        return color_of(&s.text_stroke_color);
    }
    color_of(&s.color)
}

/// The product of the element's and its flattened ancestors' `opacity`, stopping before
/// `until` when given.
pub fn opacity_until(page: &Page<'_>, n: NodeId, until: Option<NodeId>) -> Result<f64, CheckError> {
    let snap = page.snapshot();
    let mut o = 1.0;
    for a in core::iter::once(n).chain(snap.ancestors(n)) {
        if Some(a) == until {
            break;
        }
        o *= page.style(a, Pseudo::None)?.opacity;
    }
    Ok(o)
}

/// The product of the element's and its flattened ancestors' `opacity`.
pub fn opacity(page: &Page<'_>, n: NodeId) -> Result<f64, CheckError> {
    opacity_until(page, n, None)
}

/// `color` with `opacity` applied, flattened over `bg` (rounded per channel).
pub fn flatten(color: Rgba, opacity: f64, bg: Rgba) -> Rgba {
    color.with_opacity(opacity).over(bg)
}
