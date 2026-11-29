//! Contrast maths against the colour pairs recorded in docs/spec/rules-visual-color-contrast-*.md
//! and rules-visual-link-in-text-block.md.
use glance_a11y::css::{
    AA_THRESHOLDS, AAA_THRESHOLDS, Rgba, contrast_ratio, expected_ratio, floor_ratio_2dp,
    format_expected_ratio, parse_color, relative_luminance,
};

fn c(s: &str) -> Rgba {
    parse_color(s).unwrap_or_else(|e| panic!("{s}: {e:?}"))
}

/// (foreground, background, reported contrastRatio) from the case tables.
const PAIRS: &[(&str, &str, f64)] = &[
    ("#777777", "#ffffff", 4.47),            // #01
    ("#767676", "#ffffff", 4.54),            // #02
    ("#949494", "#ffffff", 3.03),            // #03
    ("#999999", "#ffffff", 2.84),            // #08
    ("rgb(100, 125, 102)", "#ffffff", 4.49), // #51, true ratio 4.4995
    ("rgb(102, 120, 146)", "#ffffff", 4.5),  // #52, true ratio 4.50006
    ("rgb(101, 119, 156)", "#ffffff", 4.49), // #53
    ("#757575", "#ffffff", 4.6),             // #46 hsl(0,0%,46%)
    ("#808080", "#ffffff", 3.94),            // #46 gray, #09, #70-72
    ("#b3b3b3", "#ffffff", 2.09),            // #11
    ("#ffffff", "#8080ff", 3.25),            // #12
    ("#c0c0c0", "#808080", 2.17),            // o-fg-alpha
    ("#f2f2f2", "#ffffff", 1.11),            // o-op-.05
    ("#fcfcfc", "#ffffff", 1.02),            // o-a-.01
    ("#ffffff", "#ffffff", 1.0),             // #23
    ("#444444", "#222222", 1.63),            // #42
    ("#555555", "#333333", 1.69),            // #43
    ("#444444", "#000000", 2.15),            // #85
    ("#555555", "#000000", 2.81),            // #77
    ("#777777", "#000000", 4.68),            // #84
    ("#000000", "#ffffff", 21.0),            // #92
    ("#aaaaaa", "#ffffff", 2.32),            // #38, #a7
    ("#aaaaaa", "#efefef", 2.02),            // #89
    ("#cccccc", "#ffffff", 1.6),             // #62
    ("#595959", "#ffffff", 7.0),             // #86
    ("#333333", "#000000", 1.66),            // link #03
    ("#ffff00", "#ffffff", 1.07),            // link #08
    ("#eeeeee", "#ffffff", 1.16),            // link #29
    ("#ffffff", "#b0b0b0", 2.16),            // shadow 3.2px as background
    ("#ffffff", "#b6b6b6", 2.02),            // shadow 4px
    ("#ffffff", "#bdbdbd", 1.87),            // shadow 5px
    ("#ffffff", "#c2c2c2", 1.78),            // #30
    ("#ffffff", "#cbcbcb", 1.62),            // sh-big
];

#[test]
fn reported_ratios_match_the_case_tables() {
    for &(fg, bg, want) in PAIRS {
        let got = floor_ratio_2dp(contrast_ratio(c(fg), c(bg)));
        assert_eq!(
            got,
            want,
            "{fg} on {bg}: raw {}",
            contrast_ratio(c(fg), c(bg))
        );
    }
}

#[test]
fn unrounded_ratios_reported_by_threshold_passes() {
    // #59 and #60 report the raw ratio.
    assert_eq!(contrast_ratio(c("#ccc"), c("#fff")), 1.6059285649300714);
    assert_eq!(contrast_ratio(c("#777"), c("#fff")), 4.478089453577214);
}

#[test]
fn decisions_use_the_raw_ratio() {
    let raw = contrast_ratio(c("rgb(100, 125, 102)"), c("#fff"));
    assert!(raw < 4.5 && raw > 4.499, "{raw}");
    let raw = contrast_ratio(c("rgb(102, 120, 146)"), c("#fff"));
    assert!(raw >= 4.5, "{raw}");
}

#[test]
fn floor_truncates_two_decimals() {
    assert_eq!(floor_ratio_2dp(4.4776), 4.47);
    assert_eq!(floor_ratio_2dp(4.4995), 4.49);
    assert_eq!(floor_ratio_2dp(4.50006), 4.5);
    assert_eq!(floor_ratio_2dp(21.0), 21.0);
    assert_eq!(floor_ratio_2dp(1.0), 1.0);
}

#[test]
fn luminance_end_points() {
    assert_eq!(relative_luminance(c("#000")), 0.0);
    assert_eq!(relative_luminance(c("#fff")), 1.0);
    // Below the 0.04045 knee the curve is linear.
    let l = relative_luminance(c("rgb(10, 0, 0)"));
    assert!((l - 0.2126 * (10.0 / 255.0) / 12.92).abs() < 1e-15);
}

#[test]
fn expected_ratios_and_their_format() {
    assert_eq!(expected_ratio(false, AA_THRESHOLDS), 4.5);
    assert_eq!(expected_ratio(true, AA_THRESHOLDS), 3.0);
    assert_eq!(expected_ratio(false, AAA_THRESHOLDS), 7.0);
    assert_eq!(expected_ratio(true, AAA_THRESHOLDS), 4.5);
    assert_eq!(format_expected_ratio(4.5), "4.5:1");
    assert_eq!(format_expected_ratio(3.0), "3:1");
    assert_eq!(format_expected_ratio(7.0), "7:1");
}
