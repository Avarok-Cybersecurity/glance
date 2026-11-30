//! Large text, font weight and the `fontSize` data format
//! (docs/spec/rules-visual-color-contrast-1.md § Large text, -3.md sizes cases).
use glance_a11y::css::{
    LargeTextOptions, font_weight_label, format_css_number, format_font_size, is_large_text,
    js_to_fixed_1, parse_font_weight, pt_to_px, px_to_pt,
};

const D: LargeTextOptions = LargeTextOptions::SPEC_DEFAULT;

/// The f32 value Chrome's style system holds for a px size, as the engine receives it.
fn chrome_px(px: f32) -> f64 {
    f64::from(px)
}

#[test]
fn large_text_cases() {
    assert!(is_large_text(24.0, 400.0, &D)); // #03
    assert!(!is_large_text(23.9, 400.0, &D)); // #04
    assert!(is_large_text(chrome_px(18.67), 700.0, &D)); // #05
    assert!(!is_large_text(chrome_px(18.6), 700.0, &D)); // #06: 13.95pt
    assert!(!is_large_text(19.0, 600.0, &D)); // #07
    assert!(is_large_text(19.0, 800.0, &D)); // #54
    assert!(is_large_text(16.0 * 1.5, 400.0, &D)); // #102
}

#[test]
fn options_move_the_thresholds() {
    let bold600 = LargeTextOptions {
        bold_value: 600.0,
        ..D
    };
    assert!(is_large_text(19.0, 600.0, &bold600)); // #55
    let large12 = LargeTextOptions {
        large_text_pt: 12.0,
        ..D
    };
    assert!(is_large_text(16.0, 400.0, &large12)); // #56
    let bold12 = LargeTextOptions {
        bold_text_pt: 12.0,
        ..D
    };
    assert!(is_large_text(16.0, 700.0, &bold12)); // #57
    assert!(!is_large_text(16.0, 400.0, &bold12));
}

#[test]
fn font_weight_labels() {
    assert_eq!(font_weight_label(600.0, 700.0), "normal");
    assert_eq!(font_weight_label(700.0, 700.0), "bold");
    assert_eq!(font_weight_label(800.0, 700.0), "bold");
    assert_eq!(parse_font_weight("700"), Ok(700.0));
    assert_eq!(parse_font_weight(" bold "), Ok(700.0));
    assert_eq!(parse_font_weight("normal"), Ok(400.0));
    assert!(parse_font_weight("heavy").is_err());
    assert!(parse_font_weight("NaN").is_err());
}

#[test]
fn font_size_strings_match_the_cases() {
    assert_eq!(format_font_size(16.0), "12.0pt (16px)");
    assert_eq!(format_font_size(chrome_px(13.333333)), "10.0pt (13.3333px)");
    assert_eq!(format_font_size(chrome_px(18.6)), "14.0pt (18.6px)");
    assert_eq!(format_font_size(chrome_px(23.9)), "17.9pt (23.9px)");
    // 14.2 * 0.75 is 10.649999…, 14.2 * 72 / 96 is 10.65: the reference shows "10.7".
    assert_eq!(format_font_size(14.2), "10.7pt (14.2px)");
    assert_eq!(format_font_size(chrome_px(18.67)), "14.0pt (18.67px)");
    assert_eq!(format_font_size(24.0), "18.0pt (24px)");
}

#[test]
fn to_fixed_follows_javascript() {
    assert_eq!(js_to_fixed_1(0.25), "0.3");
    assert_eq!(js_to_fixed_1(0.75), "0.8");
    assert_eq!(js_to_fixed_1(13.95), "13.9"); // binary 13.9499…
    assert_eq!(js_to_fixed_1(17.925), "17.9");
    assert_eq!(js_to_fixed_1(12.0), "12.0");
}

#[test]
fn css_numbers_have_six_significant_digits() {
    assert_eq!(format_css_number(13.333333333), "13.3333");
    assert_eq!(format_css_number(16.0), "16");
    assert_eq!(format_css_number(0.5), "0.5");
    assert_eq!(format_css_number(1234.5678), "1234.57");
}

#[test]
fn pt_px_conversion() {
    assert_eq!(px_to_pt(24.0), 18.0);
    assert_eq!(pt_to_px(18.0), 24.0);
    assert_eq!(px_to_pt(16.0), 12.0);
}
