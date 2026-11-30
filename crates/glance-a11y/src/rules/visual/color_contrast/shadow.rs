//! How text shadows change the colours color-contrast compares
//! (docs/spec/rules-visual-color-contrast-2.md § Text shadows), using the shadow model of
//! `crate::css` (classification, alpha curve, compositing).
//!
//! Shadows offset along one axis are read as a group (spec rule 5, fitted to probes):
//! - one direction only: ignored (`1px 0 0`, also repeated);
//! - two or three directions without blur: the rule cannot judge the text (complex);
//! - all four directions (the CSS outline idiom): the smallest offset `m` decides. `m ≤ 0.5px`
//!   is ignored; up to 1.5px each shadow counts at alpha [`THIN_ALPHA`], beyond that fully.
//!   The horizontal pair darkens the background (composited exactly, rounded once); the
//!   unblurred vertical pair is the outline colour over it. Blurred members keep their usual
//!   outline role over the darkened background.
//!
//! A blurred outline whose offset exceeds its blur does not reach under the glyphs: it is still
//! reported, but adds no colour (`2px 2px 1px` gives `shadowColor` equal to the background).

use alloc::vec::Vec;

use crate::css::{
    Rgba, ShadowKind, TextShadow, classify_shadow, js_round, shadow_alpha, shadow_color_over,
};

/// Per-shadow alpha of a thin four-direction outline, fitted to the probes: black on white
/// gives background `#8a8a8a` and outline `#4b4b4b` (8.79 against white text); `#888` gives
/// `#c8c8c8` and `#ababab`.
const THIN_ALPHA: f64 = 0.2648;
/// Offsets up to this (px) are invisible to the rule.
const IGNORED_MAX: f64 = 0.5;
/// Offsets up to this (px) are thin.
const THIN_MAX: f64 = 1.5;

/// The shadows of one node, sorted by the part they play.
#[derive(Clone, Debug, PartialEq)]
pub struct Shadows {
    /// A zero-offset, zero-blur shadow: it paints the glyphs when the text is transparent.
    pub glyph: Option<Rgba>,
    /// Blurred outlines, compared with the text.
    pub outlines: Vec<TextShadow>,
    /// Wide blurs, composited into the background.
    pub backgrounds: Vec<TextShadow>,
    /// The four-direction group, when present.
    pub ring: Option<Ring>,
    /// The rule cannot judge the text.
    pub complex: bool,
}

/// The four-direction group: alpha per shadow, the horizontal pair's colours, the unblurred
/// vertical pair's colours.
pub type Ring = (f64, Vec<Rgba>, Vec<Rgba>);

/// Two or three one-axis directions without blur: the rule cannot judge the text.
pub struct Complex;

/// Direction index of a one-axis shadow (+x, -x, +y, -y).
fn direction(s: &TextShadow) -> Option<usize> {
    match (s.offset_x, s.offset_y) {
        (x, y) if y == 0.0 && x > 0.0 => Some(0),
        (x, y) if y == 0.0 && x < 0.0 => Some(1),
        (x, y) if x == 0.0 && y > 0.0 => Some(2),
        (x, y) if x == 0.0 && y < 0.0 => Some(3),
        _ => None,
    }
}

fn ring(list: &[TextShadow]) -> Result<Option<Ring>, Complex> {
    let mut seen = [false; 4];
    let mut min = f64::INFINITY;
    let (mut across, mut down) = (Vec::new(), Vec::new());
    let mut unblurred = [false; 4];
    for s in list {
        let Some(d) = direction(s) else { continue };
        seen[d] = true;
        unblurred[d] |= s.blur == 0.0;
        min = min.min(libm::fabs(s.offset_x + s.offset_y));
        if d < 2 {
            across.push(s.color);
        } else if s.blur == 0.0 {
            down.push(s.color);
        }
    }
    match seen.iter().filter(|&&s| s).count() {
        0 | 1 => Ok(None),
        4 if min <= IGNORED_MAX => Ok(None),
        4 => {
            let alpha = if min <= THIN_MAX { THIN_ALPHA } else { 1.0 };
            Ok(Some((alpha, across, down)))
        }
        _ if unblurred.iter().any(|&u| u) => Err(Complex),
        _ => Ok(None),
    }
}

pub fn sort(list: &[TextShadow], font_size: f64, em_max: f64) -> Shadows {
    let mut out = Shadows {
        glyph: None,
        outlines: Vec::new(),
        backgrounds: Vec::new(),
        ring: None,
        complex: false,
    };
    match ring(list) {
        Ok(r) => out.ring = r,
        Err(Complex) => out.complex = true,
    }
    for s in list {
        match classify_shadow(s, font_size, em_max) {
            ShadowKind::Coincident => {
                out.glyph.get_or_insert(s.color);
            }
            ShadowKind::Complex => out.complex = true,
            ShadowKind::OneAxis => {}
            ShadowKind::Outline => out.outlines.push(*s),
            ShadowKind::Background => out.backgrounds.push(*s),
        }
    }
    out
}

fn fold_exact(colors: &[Rgba], alpha: f64, bg: Rgba) -> Rgba {
    colors
        .iter()
        .fold(bg, |acc, c| c.with_opacity(alpha).over_exact(acc))
}

fn rounded(c: Rgba) -> Rgba {
    Rgba::new(js_round(c.r), js_round(c.g), js_round(c.b), c.a)
}

impl Shadows {
    /// `bg` with the wide shadows composited in (rounded, like any background).
    fn wide(&self, bg: Rgba, font_size: f64) -> Rgba {
        self.backgrounds.iter().fold(bg, |acc, s| {
            s.color
                .with_opacity(shadow_alpha(s.blur, font_size))
                .over(acc)
        })
    }

    /// The wide shadows and the ring's horizontal pair over `bg`, unrounded.
    fn under(&self, bg: Rgba, font_size: f64) -> Rgba {
        let bg = self.wide(bg, font_size);
        match &self.ring {
            Some((alpha, across, _)) => fold_exact(across, *alpha, bg),
            None => bg,
        }
    }

    /// The background the text is compared with: [`Self::under`], rounded.
    pub fn background(&self, bg: Rgba, font_size: f64) -> Rgba {
        rounded(self.under(bg, font_size))
    }

    /// The outline colour, unrounded, built on the unrounded background over `page_bg`;
    /// `None` without outline shadows.
    pub fn outline(&self, page_bg: Rgba, font_size: f64) -> Option<Rgba> {
        let down = self.ring.as_ref().filter(|(_, _, d)| !d.is_empty());
        if self.outlines.is_empty() && down.is_none() {
            return None;
        }
        let bg = self.under(page_bg, font_size);
        let bg = down.map_or(bg, |(alpha, _, d)| fold_exact(d, *alpha, bg));
        Some(self.outlines.iter().fold(bg, |acc, s| {
            let reach = libm::fabs(s.offset_x).max(libm::fabs(s.offset_y));
            if reach > s.blur {
                acc
            } else {
                shadow_color_over(s, font_size, acc)
            }
        }))
    }
}
