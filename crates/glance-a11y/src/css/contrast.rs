//! WCAG 2.2 relative luminance and contrast ratio, and the reporting forms the color-contrast
//! and link-in-text-block checks use (docs/spec/rules-visual-color-contrast-1.md).

use super::rgba::Rgba;
use super::spaces::srgb_decode;
use alloc::format;
use alloc::string::String;

/// WCAG 2.2 relative luminance of the colour's RGB channels; alpha is ignored, so composite
/// translucent colours first.
pub fn relative_luminance(c: Rgba) -> f64 {
    let lin = |v: f64| srgb_decode(v / 255.0);
    0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
}

/// WCAG 2.2 contrast ratio `(L1 + 0.05) / (L2 + 0.05)`, lighter over darker, unrounded.
/// Pass/fail decisions use this value.
pub fn contrast_ratio(a: Rgba, b: Rgba) -> f64 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// The `contrastRatio` shown in data: floored (not rounded) to two decimals, computed as
/// `floor(ratio * 100) / 100` in binary floating point.
pub fn floor_ratio_2dp(ratio: f64) -> f64 {
    libm::floor(ratio * 100.0) / 100.0
}

/// Expected ratios for normal and large text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContrastThresholds {
    pub normal: f64,
    pub large: f64,
}

/// `color-contrast` defaults (spec-defined interface): 4.5 and 3.
pub const AA_THRESHOLDS: ContrastThresholds = ContrastThresholds {
    normal: 4.5,
    large: 3.0,
};
/// `color-contrast-enhanced` defaults (spec-defined interface): 7 and 4.5.
pub const AAA_THRESHOLDS: ContrastThresholds = ContrastThresholds {
    normal: 7.0,
    large: 4.5,
};

/// The ratio the text must reach.
pub fn expected_ratio(is_large: bool, thresholds: ContrastThresholds) -> f64 {
    if is_large {
        thresholds.large
    } else {
        thresholds.normal
    }
}

/// `expectedContrastRatio` as reported: `"4.5:1"`, `"3:1"`.
pub fn format_expected_ratio(ratio: f64) -> String {
    format!("{ratio}:1")
}
