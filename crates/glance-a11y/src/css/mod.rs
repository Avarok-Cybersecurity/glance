//! CSS values: colours, compositing, relative luminance, contrast, lengths, text shadows.
//! Pure functions of plain values; nothing here reads a page.

pub mod angles;
mod contrast;
mod named;
pub(crate) mod parse;
mod predefined;
mod rgba;
mod shadow;
mod spaces;
mod text;

pub use contrast::{
    AA_THRESHOLDS, AAA_THRESHOLDS, ContrastThresholds, contrast_ratio, expected_ratio,
    floor_ratio_2dp, format_expected_ratio, relative_luminance,
};
pub use named::{NAMED_COLORS, named_color};
pub use parse::{ColorParseError, parse_color};
pub use rgba::{Rgba, js_round};
pub use shadow::{
    ShadowKind, TextShadow, TextShadowParseError, classify_shadow, is_outline_blur,
    parse_text_shadows, shadow_alpha, shadow_color_over,
};
pub use text::{
    FontWeightParseError, LargeTextOptions, PT_PER_PX, font_weight_label, format_css_number,
    format_font_size, is_bold, is_large_text, js_to_fixed_1, parse_font_weight, pt_to_px, px_to_pt,
};
