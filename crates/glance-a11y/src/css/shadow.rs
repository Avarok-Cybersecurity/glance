//! `text-shadow` as computed (Chrome: `rgb(0, 0, 0) 1px 1px 0px, …` or `none`) and the
//! shadow model documented in docs/spec/rules-visual-color-contrast-2.md § Text shadows.
//! The alpha curve is the spec's empirical fit, not a published formula.

use super::parse::{ColorParseError, parse_color};
use super::rgba::Rgba;
use alloc::vec::Vec;

/// One text shadow, lengths in px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextShadow {
    pub color: Rgba,
    pub offset_x: f64,
    pub offset_y: f64,
    pub blur: f64,
}

/// Why a `text-shadow` value could not be read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TextShadowParseError {
    /// A shadow without exactly two or three lengths.
    Lengths,
    /// A length that is not a px number.
    Length,
    /// A shadow without a colour (computed values always carry one).
    MissingColor,
    /// The colour did not parse.
    Color(ColorParseError),
}

/// Parses a computed `text-shadow` list; `none` and the empty string give no shadows. The
/// colour may come first (as computed) or last (as authored); lengths must be px or `0`.
pub fn parse_text_shadows(value: &str) -> Result<Vec<TextShadow>, TextShadowParseError> {
    let v = value.trim();
    if v.is_empty() || v.eq_ignore_ascii_case("none") {
        return Ok(Vec::new());
    }
    split_top_level(v, b',')
        .into_iter()
        .map(parse_one)
        .collect()
}

fn split_top_level(s: &str, sep: u8) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut depth, mut start) = (0i32, 0usize);
    for (i, b) in s.bytes().enumerate() {
        match b {
            b'(' => depth += 1,
            b')' => depth -= 1,
            _ if b == sep && depth == 0 => {
                parts.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&s[start..]);
    parts
}

fn parse_length(t: &str) -> Option<Result<f64, TextShadowParseError>> {
    let first = t.as_bytes().first()?;
    if !(first.is_ascii_digit() || matches!(first, b'-' | b'+' | b'.')) {
        return None;
    }
    let num = t.strip_suffix("px").unwrap_or(t);
    Some(match num.parse::<f64>() {
        Ok(n) if n.is_finite() && (num.len() != t.len() || n == 0.0) => Ok(n),
        _ => Err(TextShadowParseError::Length),
    })
}

fn parse_one(item: &str) -> Result<TextShadow, TextShadowParseError> {
    let mut lengths = [0.0f64; 3];
    let mut count = 0;
    let mut color = None;
    let mut rest = item.trim();
    while !rest.is_empty() {
        let end = token_end(rest);
        let token = &rest[..end];
        match parse_length(token) {
            Some(len) => {
                if count == 3 {
                    return Err(TextShadowParseError::Lengths);
                }
                lengths[count] = len?;
                count += 1;
            }
            None => color = Some(parse_color(token).map_err(TextShadowParseError::Color)?),
        }
        rest = rest[end..].trim_start();
    }
    if count < 2 {
        return Err(TextShadowParseError::Lengths);
    }
    let color = color.ok_or(TextShadowParseError::MissingColor)?;
    Ok(TextShadow {
        color,
        offset_x: lengths[0],
        offset_y: lengths[1],
        blur: lengths[2],
    })
}

/// End of the next whitespace-delimited token, keeping parenthesised groups whole.
fn token_end(s: &str) -> usize {
    let mut depth = 0i32;
    for (i, b) in s.bytes().enumerate() {
        match b {
            b'(' => depth += 1,
            b')' => depth -= 1,
            _ if b.is_ascii_whitespace() && depth == 0 => return i,
            _ => {}
        }
    }
    s.len()
}

/// How a single shadow takes part in the contrast decision, from the observed cases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShadowKind {
    /// No offset and no blur: drawn exactly under the glyphs. Ignored, except that it paints
    /// the glyphs when the text colour is transparent (case #92).
    Coincident,
    /// Offset in both axes without blur: `complexTextShadows` (case #31).
    Complex,
    /// Offset in one axis without blur (cases sh-offset, sh-4dir). How these combine is not
    /// fully specified; see the spec's ambiguity list.
    OneAxis,
    /// Blurred and `blur / 2 < shadowOutlineEmMax × font-size`: an outline compared with the
    /// foreground.
    Outline,
    /// Blurred wider than the outline limit: composited into the background.
    Background,
}

/// Classifies a shadow (`shadow_outline_em_max` is the check option, default 0.1).
pub fn classify_shadow(
    s: &TextShadow,
    font_size_px: f64,
    shadow_outline_em_max: f64,
) -> ShadowKind {
    let (dx, dy) = (s.offset_x != 0.0, s.offset_y != 0.0);
    if s.blur == 0.0 {
        return match (dx, dy) {
            (false, false) => ShadowKind::Coincident,
            (true, true) => ShadowKind::Complex,
            _ => ShadowKind::OneAxis,
        };
    }
    if is_outline_blur(s.blur, font_size_px, shadow_outline_em_max) {
        ShadowKind::Outline
    } else {
        ShadowKind::Background
    }
}

/// Rule 1: a blur is an outline when half of it is strictly below `em_max` × font size.
pub fn is_outline_blur(blur_px: f64, font_size_px: f64, shadow_outline_em_max: f64) -> bool {
    blur_px / 2.0 < shadow_outline_em_max * font_size_px
}

/// Rule 2: the shadow colour's effective alpha, `0.185 / (blur / fontSize + 0.4)`.
pub fn shadow_alpha(blur_px: f64, font_size_px: f64) -> f64 {
    0.185 / (blur_px / font_size_px + 0.4)
}

/// The shadow's effective colour over `backdrop`: its colour at alpha
/// `shadow_alpha × own alpha`, composited without rounding (outline comparisons use the
/// unrounded value; round with [`Rgba::to_hex`] for `shadowColor`).
pub fn shadow_color_over(s: &TextShadow, font_size_px: f64, backdrop: Rgba) -> Rgba {
    s.color
        .with_opacity(shadow_alpha(s.blur, font_size_px))
        .over_exact(backdrop)
}
