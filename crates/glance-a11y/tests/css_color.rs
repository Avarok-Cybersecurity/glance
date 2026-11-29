//! Colour parsing (computed values as Chrome serialises them), compositing and hex output.
use glance_a11y::css::{ColorParseError, Rgba, parse_color};

fn hex(s: &str) -> String {
    parse_color(s)
        .unwrap_or_else(|e| panic!("{s}: {e:?}"))
        .to_hex()
}

#[test]
fn legacy_and_modern_rgb() {
    assert_eq!(hex("rgb(119, 119, 119)"), "#777777");
    assert_eq!(hex("rgb(100 125 102)"), "#647d66");
    assert_eq!(hex("rgb(100% 0% 50%)"), "#ff0080");
    let c = parse_color("rgba(0, 0, 0, 0.4)").unwrap();
    assert_eq!((c.r, c.g, c.b, c.a), (0.0, 0.0, 0.0, 0.4));
    assert_eq!(parse_color("rgb(0 0 0 / 50%)").unwrap().a, 0.5);
    assert_eq!(parse_color("RGB(300, -5, 0)").unwrap().to_hex(), "#ff0000");
}

#[test]
fn keywords_hex_and_names() {
    assert_eq!(parse_color("transparent").unwrap(), Rgba::TRANSPARENT);
    assert_eq!(hex("#abc"), "#aabbcc");
    assert_eq!(hex("#AbCdEf"), "#abcdef");
    assert_eq!(parse_color("#00000080").unwrap().a, 128.0 / 255.0);
    assert_eq!(hex("gray"), "#808080");
    assert_eq!(hex("rebeccapurple"), "#663399");
    assert_eq!(hex("WhiteSmoke"), "#f5f5f5");
    assert_eq!(
        parse_color("currentcolor"),
        Err(ColorParseError::CurrentColor)
    );
    assert!(parse_color("nonsense").is_err());
    assert!(parse_color("rgb(1, 2)").is_err());
    assert!(parse_color("#12345").is_err());
}

#[test]
fn spec_colour_functions_resolve_to_the_recorded_hex() {
    assert_eq!(hex("hsl(0, 0%, 46%)"), "#757575"); // #46
    assert_eq!(hex("oklch(0.6 0 0)"), "#808080"); // #70
    assert_eq!(hex("color(display-p3 0.5 0.5 0.5)"), "#808080"); // #71
    assert_eq!(hex("color(srgb 0.5 0.5 0.5)"), "#808080"); // #72 as color-mix computes
}

#[test]
fn other_spaces_map_known_colours() {
    assert_eq!(hex("hsl(120deg 100% 25%)"), "#008000");
    assert_eq!(hex("hsla(0.5turn, 100%, 50%, 1)"), "#00ffff");
    assert_eq!(hex("hwb(0 0% 0%)"), "#ff0000");
    assert_eq!(hex("hwb(0 60% 60%)"), "#808080");
    assert_eq!(hex("lab(100 0 0)"), "#ffffff");
    assert_eq!(hex("lab(0 0 0)"), "#000000");
    assert_eq!(hex("lch(54.29 106.84 40.86)"), "#ff0000");
    assert_eq!(hex("lab(54.29 80.8 69.89)"), "#ff0000");
    assert_eq!(hex("oklab(1 0 0)"), "#ffffff");
    assert_eq!(hex("oklab(0.628 0.2249 0.1258)"), "#ff0000");
    assert_eq!(hex("color(srgb-linear 1 0 0)"), "#ff0000");
    for space in [
        "display-p3",
        "a98-rgb",
        "prophoto-rgb",
        "rec2020",
        "xyz-d65",
        "xyz",
    ] {
        let white = if space.starts_with("xyz") {
            "0.9505 1 1.089"
        } else {
            "1 1 1"
        };
        assert_eq!(
            hex(&format!("color({space} {white})")),
            "#ffffff",
            "{space}"
        );
    }
    assert_eq!(hex("color(xyz-d50 0.9642 1 0.8251)"), "#ffffff");
    // Out of gamut: clipped per channel.
    assert_eq!(hex("color(display-p3 1 0 0)"), "#ff0000");
    assert_eq!(parse_color("oklch(0.6 0 0 / 0.25)").unwrap().a, 0.25);
    assert_eq!(hex("lab(none none none)"), "#000000");
}

#[test]
fn compositing_rounds_channels_as_observed() {
    let white = Rgba::WHITE;
    let black = Rgba::BLACK;
    // #09: opacity .5 black on white -> #808080.
    assert_eq!(black.with_opacity(0.5).over(white).to_hex(), "#808080");
    // #10: rgba(0,0,0,.4) on white -> #999999.
    assert_eq!(
        parse_color("rgba(0,0,0,.4)").unwrap().over(white).to_hex(),
        "#999999"
    );
    // #12: rgba(0,0,255,.5) on white -> #8080ff.
    assert_eq!(
        parse_color("rgba(0,0,255,.5)")
            .unwrap()
            .over(white)
            .to_hex(),
        "#8080ff"
    );
    // o-fg-alpha: the backdrop is rounded to 128 before the foreground is laid over it.
    let bg = parse_color("rgba(0,0,0,.5)").unwrap().over(white);
    assert_eq!(bg.r, 128.0);
    let fg = parse_color("rgba(255,255,255,.5)").unwrap().over(bg);
    assert_eq!(fg.to_hex(), "#c0c0c0");
    // o-op-.05 and o-a-.01.
    assert_eq!(black.with_opacity(0.05).over(white).to_hex(), "#f2f2f2");
    assert_eq!(black.with_opacity(0.01).over(white).to_hex(), "#fcfcfc");
    // #11: opacity .3.
    assert_eq!(black.with_opacity(0.3).over(white).to_hex(), "#b3b3b3");
}

#[test]
fn exact_compositing_keeps_fractions() {
    let c = Rgba::BLACK.with_opacity(0.5).over_exact(Rgba::WHITE);
    assert_eq!(c.r, 127.5);
    assert_eq!(c.to_hex(), "#808080");
}

#[test]
fn compositing_edge_cases() {
    assert_eq!(Rgba::TRANSPARENT.over(Rgba::TRANSPARENT), Rgba::TRANSPARENT);
    let half_red = Rgba::new(255.0, 0.0, 0.0, 0.5);
    let both = half_red.over(half_red);
    assert_eq!(both.a, 0.75);
    assert_eq!(both.to_hex(), "#ff0000");
    assert!(Rgba::WHITE.is_opaque());
    assert!(!half_red.is_opaque());
}

#[test]
fn css_string_form() {
    assert_eq!(Rgba::new(1.0, 2.0, 3.0, 1.0).to_css(), "rgb(1, 2, 3)");
    assert_eq!(Rgba::new(1.0, 2.0, 3.0, 0.4).to_css(), "rgba(1, 2, 3, 0.4)");
}

#[test]
fn named_table_is_sorted_and_complete() {
    use glance_a11y::css::{NAMED_COLORS, named_color};
    assert_eq!(NAMED_COLORS.len(), 148);
    assert!(NAMED_COLORS.windows(2).all(|w| w[0].0 < w[1].0));
    for (name, _) in NAMED_COLORS {
        assert!(named_color(name).is_some(), "{name}");
    }
}
