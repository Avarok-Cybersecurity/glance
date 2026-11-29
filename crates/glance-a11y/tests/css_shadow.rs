//! Text-shadow parsing and the alpha model of docs/spec/rules-visual-color-contrast-2.md.
use glance_a11y::css::{
    Rgba, ShadowKind, TextShadow, TextShadowParseError, classify_shadow, contrast_ratio,
    floor_ratio_2dp, parse_color, parse_text_shadows, shadow_color_over,
};

fn black(blur: f64) -> TextShadow {
    TextShadow {
        color: Rgba::BLACK,
        offset_x: 0.0,
        offset_y: 0.0,
        blur,
    }
}

/// (blur px at 16px, hex of the shadow over white, contrastRatio white vs that colour,
/// kind) from the text-shadow table.
const BLURS: &[(f64, &str, f64, ShadowKind)] = &[
    (0.5, "#929292", 3.12, ShadowKind::Outline),
    (1.0, "#999999", 2.84, ShadowKind::Outline),
    (1.6, "#a1a1a1", 2.59, ShadowKind::Outline),
    (1.7, "#a2a2a2", 2.55, ShadowKind::Outline),
    (2.0, "#a5a5a5", 2.45, ShadowKind::Outline),
    (3.0, "#afafaf", 2.2, ShadowKind::Outline),
    (3.2, "#b0b0b0", 2.16, ShadowKind::Background),
    (3.3, "#b1b1b1", 2.14, ShadowKind::Background),
    (4.0, "#b6b6b6", 2.02, ShadowKind::Background),
    (5.0, "#bdbdbd", 1.87, ShadowKind::Background),
    (6.0, "#c2c2c2", 1.78, ShadowKind::Background),
];

#[test]
fn blur_table_reproduces() {
    for &(blur, hex, ratio, kind) in BLURS {
        let s = black(blur);
        assert_eq!(classify_shadow(&s, 16.0, 0.1), kind, "blur {blur}");
        let exact = shadow_color_over(&s, 16.0, Rgba::WHITE);
        assert_eq!(exact.to_hex(), hex, "blur {blur}");
        // Outlines compare unrounded; background shadows are composited with rounding.
        let compared = if kind == ShadowKind::Outline {
            exact
        } else {
            Rgba::BLACK
                .with_opacity(exact_alpha(blur))
                .over(Rgba::WHITE)
        };
        assert_eq!(
            floor_ratio_2dp(contrast_ratio(Rgba::WHITE, compared)),
            ratio,
            "blur {blur}"
        );
    }
}

fn exact_alpha(blur: f64) -> f64 {
    glance_a11y::css::shadow_alpha(blur, 16.0)
}

#[test]
fn composite_shadow_cases() {
    // #65: shadowOutlineEmMax 1 makes the 6px blur an outline, compared unrounded: 1.77.
    let s = black(6.0);
    assert_eq!(classify_shadow(&s, 16.0, 1.0), ShadowKind::Outline);
    let c = shadow_color_over(&s, 16.0, Rgba::WHITE);
    assert_eq!(floor_ratio_2dp(contrast_ratio(Rgba::WHITE, c)), 1.77);
    // #80: two 1px shadows composite twice -> #5c5c5c, 6.7.
    let once = shadow_color_over(&black(1.0), 16.0, Rgba::WHITE);
    let twice = shadow_color_over(&black(1.0), 16.0, once);
    assert_eq!(twice.to_hex(), "#5c5c5c");
    assert_eq!(floor_ratio_2dp(contrast_ratio(Rgba::WHITE, twice)), 6.7);
    // #79: #888 1px over white -> #cfcfcf.
    let grey = TextShadow {
        color: parse_color("#888").unwrap(),
        ..black(1.0)
    };
    assert_eq!(
        shadow_color_over(&grey, 16.0, Rgba::WHITE).to_hex(),
        "#cfcfcf"
    );
    // #81: white 1px over black -> #666666, and 3.65 against the black background.
    let white = TextShadow {
        color: Rgba::WHITE,
        ..black(1.0)
    };
    let on_black = shadow_color_over(&white, 16.0, Rgba::BLACK);
    assert_eq!(on_black.to_hex(), "#666666");
    assert_eq!(floor_ratio_2dp(contrast_ratio(on_black, Rgba::BLACK)), 3.65);
    // sh-big: 3px 3px 8px composites into the background as #cbcbcb.
    let big = TextShadow {
        offset_x: 3.0,
        offset_y: 3.0,
        ..black(8.0)
    };
    assert_eq!(classify_shadow(&big, 16.0, 0.1), ShadowKind::Background);
    assert_eq!(
        shadow_color_over(&big, 16.0, Rgba::WHITE).to_hex(),
        "#cbcbcb"
    );
}

#[test]
fn offset_classes() {
    assert_eq!(
        classify_shadow(&black(0.0), 16.0, 0.1),
        ShadowKind::Coincident
    );
    let both = TextShadow {
        offset_x: 1.0,
        offset_y: 1.0,
        ..black(0.0)
    };
    assert_eq!(classify_shadow(&both, 16.0, 0.1), ShadowKind::Complex);
    let one = TextShadow {
        offset_x: 1.0,
        ..black(0.0)
    };
    assert_eq!(classify_shadow(&one, 16.0, 0.1), ShadowKind::OneAxis);
    let neg = TextShadow {
        offset_y: -1.0,
        ..black(0.0)
    };
    assert_eq!(classify_shadow(&neg, 16.0, 0.1), ShadowKind::OneAxis);
}

#[test]
fn parses_computed_and_authored_forms() {
    assert_eq!(parse_text_shadows("none"), Ok(vec![]));
    assert_eq!(parse_text_shadows(""), Ok(vec![]));
    let got =
        parse_text_shadows("rgb(0, 0, 0) 1px 1px 0px, rgba(255, 0, 0, 0.5) -2px 0px 3px").unwrap();
    assert_eq!(got.len(), 2);
    assert_eq!(
        got[0],
        TextShadow {
            offset_x: 1.0,
            offset_y: 1.0,
            ..black(0.0)
        }
    );
    assert_eq!(got[1].color, Rgba::new(255.0, 0.0, 0.0, 0.5));
    assert_eq!(
        (got[1].offset_x, got[1].offset_y, got[1].blur),
        (-2.0, 0.0, 3.0)
    );
    let authored = parse_text_shadows("0 0 1px #000").unwrap();
    assert_eq!(authored, vec![black(1.0)]);
    assert_eq!(
        parse_text_shadows("1px 1px").unwrap_err(),
        TextShadowParseError::MissingColor
    );
    assert_eq!(
        parse_text_shadows("red 1px").unwrap_err(),
        TextShadowParseError::Lengths
    );
    assert_eq!(
        parse_text_shadows("red 1px 1px 1px 1px").unwrap_err(),
        TextShadowParseError::Lengths
    );
    assert_eq!(
        parse_text_shadows("red 1em 1px").unwrap_err(),
        TextShadowParseError::Length
    );
}
