//! Lengths, font weight and the large-text decision of color-contrast
//! (docs/spec/rules-visual-color-contrast-1.md § Large text, -2.md § Options).

use alloc::format;
use alloc::string::String;

/// CSS: 1px = 0.75pt.
pub const PT_PER_PX: f64 = 0.75;

pub fn px_to_pt(px: f64) -> f64 {
    px * PT_PER_PX
}

pub fn pt_to_px(pt: f64) -> f64 {
    pt / PT_PER_PX
}

/// The text-size options of color-contrast. All three are required when an author
/// configures the check (the spec's partial-configure case errors), so there is no partial
/// constructor; [`LargeTextOptions::SPEC_DEFAULT`] is the spec-defined default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LargeTextOptions {
    /// `boldValue`: computed weights at or above it are bold.
    pub bold_value: f64,
    /// `boldTextPt`: bold text at or above this size is large.
    pub bold_text_pt: f64,
    /// `largeTextPt`: text at or above this size is large.
    pub large_text_pt: f64,
}

impl LargeTextOptions {
    /// `boldValue: 700, boldTextPt: 14, largeTextPt: 18`.
    pub const SPEC_DEFAULT: LargeTextOptions = LargeTextOptions {
        bold_value: 700.0,
        bold_text_pt: 14.0,
        large_text_pt: 18.0,
    };
}

pub fn is_bold(font_weight: f64, bold_value: f64) -> bool {
    font_weight >= bold_value
}

/// `fontWeight` in data: `"bold"` or `"normal"`.
pub fn font_weight_label(font_weight: f64, bold_value: f64) -> &'static str {
    if is_bold(font_weight, bold_value) {
        "bold"
    } else {
        "normal"
    }
}

/// Large text: unrounded pt ≥ `largeTextPt`, or bold and pt ≥ `boldTextPt`.
pub fn is_large_text(font_size_px: f64, font_weight: f64, opts: &LargeTextOptions) -> bool {
    let pt = px_to_pt(font_size_px);
    pt >= opts.large_text_pt || (is_bold(font_weight, opts.bold_value) && pt >= opts.bold_text_pt)
}

/// Why a computed `font-weight` could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontWeightParseError;

/// A computed `font-weight`: a number (Chrome serialises numbers), or `normal`/`bold` as
/// CSS Fonts 4 defines them (400, 700).
pub fn parse_font_weight(value: &str) -> Result<f64, FontWeightParseError> {
    let v = value.trim();
    if v.eq_ignore_ascii_case("normal") {
        return Ok(400.0);
    }
    if v.eq_ignore_ascii_case("bold") {
        return Ok(700.0);
    }
    match v.parse::<f64>() {
        Ok(w) if w.is_finite() => Ok(w),
        _ => Err(FontWeightParseError),
    }
}

/// `Number.prototype.toFixed(1)`: the exact binary value rounded to one decimal, ties
/// (values whose tenths sit exactly half-way, `k / 4` for odd `k`) going up.
pub fn js_to_fixed_1(x: f64) -> String {
    let q = x * 4.0;
    let exact_tie = q == libm::floor(q) && libm::fmod(q, 2.0) != 0.0;
    if exact_tie {
        format!("{:.1}", libm::floor(x * 10.0 + 0.5) / 10.0)
    } else {
        format!("{x:.1}")
    }
}

/// A number as CSS serialises a computed length: at most six significant digits, trailing
/// zeros dropped (`13.333333` → `13.3333`, `18.6` → `18.6`, `16` → `16`).
pub fn format_css_number(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return String::from("0");
    }
    let magnitude = libm::floor(libm::log10(x.abs())) as i32;
    let decimals = (5 - magnitude).clamp(0, 17) as usize;
    let s = format!("{x:.decimals$}");
    let s = if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        &s
    };
    String::from(s)
}

/// `fontSize` in data: `"<pt to one decimal>pt (<px as CSS serialises it>px)"`,
/// e.g. `"12.0pt (16px)"`, `"10.0pt (13.3333px)"`.
pub fn format_font_size(font_size_px: f64) -> String {
    format!(
        "{}pt ({}px)",
        // Shown as px * 72 / 96, which rounds differently from px * 0.75 at 14.2px
        // (10.65 → "10.7"; MDN's sidebar heading, x-font-size-pt).
        js_to_fixed_1(font_size_px * 72.0 / 96.0),
        format_css_number(font_size_px)
    )
}
