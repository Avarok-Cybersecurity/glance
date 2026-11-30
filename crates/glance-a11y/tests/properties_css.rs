//! Property tests (docs/design/04-proof.md 4.4): colour parsing and compositing round-trips,
//! and the contrast ratio's symmetry and bounds.
use glance_a11y::css::{NAMED_COLORS, Rgba, contrast_ratio, parse_color};
use proptest::prelude::*;

fn channel() -> impl Strategy<Value = f64> {
    prop_oneof![(0u8..=255).prop_map(f64::from), 0.0f64..=255.0]
}

fn alpha() -> impl Strategy<Value = f64> {
    prop_oneof![
        Just(0.0),
        Just(1.0),
        (0u8..=255).prop_map(|a| f64::from(a) / 255.0),
        0.0f64..=1.0
    ]
}

fn rgba() -> impl Strategy<Value = Rgba> {
    (channel(), channel(), channel(), alpha()).prop_map(|(r, g, b, a)| Rgba::new(r, g, b, a))
}

fn opaque_bytes() -> impl Strategy<Value = Rgba> {
    (any::<u8>(), any::<u8>(), any::<u8>())
        .prop_map(|(r, g, b)| Rgba::new(r.into(), g.into(), b.into(), 1.0))
}

const EPS: f64 = 1e-9;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2048))]

    /// What glance serialises (Chrome's computed-colour form) parses back to the same colour.
    #[test]
    fn css_serialisation_round_trips(c in rgba()) {
        prop_assert_eq!(parse_color(&c.to_css()), Ok(c), "{}", c.to_css());
    }

    /// Hex out, hex in: an opaque colour with byte channels survives `to_hex`, in either case.
    #[test]
    fn hex_round_trips(c in opaque_bytes()) {
        prop_assert_eq!(parse_color(&c.to_hex()), Ok(c));
        prop_assert_eq!(parse_color(&c.to_hex().to_uppercase()), Ok(c));
    }

    /// The legacy comma syntax and the modern space syntax name the same colour.
    #[test]
    fn legacy_and_modern_syntax_agree(r in any::<u8>(), g in any::<u8>(), b in any::<u8>(), a in 0u8..=100) {
        let legacy = parse_color(&format!("rgba({r}, {g}, {b}, {})", f64::from(a) / 100.0));
        let modern = parse_color(&format!("rgb({r} {g} {b} / {a}%)"));
        prop_assert_eq!(legacy, modern);
    }

    /// Painting an opaque colour hides the backdrop; painting nothing shows it unchanged.
    #[test]
    fn compositing_identities(fg in opaque_bytes(), bg in rgba()) {
        prop_assert_eq!(fg.over(bg), fg);
        let bytes = Rgba::new(bg.r.round(), bg.g.round(), bg.b.round(), bg.a);
        prop_assert_eq!(Rgba::TRANSPARENT.over(bytes), if bytes.a > 0.0 { bytes } else { Rgba::TRANSPARENT });
    }

    /// Source-over is a convex mix: each channel lies between the two inputs', the alpha is
    /// at least either input's, and an opaque backdrop gives an opaque result.
    #[test]
    fn compositing_is_a_convex_mix(fg in rgba(), bg in rgba()) {
        let out = fg.over_exact(bg);
        prop_assert!(out.a + EPS >= fg.a.max(bg.a) && out.a <= 1.0);
        if bg.is_opaque() {
            prop_assert!(out.is_opaque());
        }
        if fg.a > 0.0 && bg.a > 0.0 {
            for (o, s, d) in [(out.r, fg.r, bg.r), (out.g, fg.g, bg.g), (out.b, fg.b, bg.b)] {
                prop_assert!(o + EPS >= s.min(d) && o <= s.max(d) + EPS, "{o} not in [{s}, {d}]");
            }
        }
    }

    /// The contrast ratio is symmetric, at least 1 (exactly 1 against itself) and at most 21.
    #[test]
    fn contrast_ratio_is_symmetric_and_bounded(a in rgba(), b in rgba()) {
        let ab = contrast_ratio(a, b);
        prop_assert_eq!(ab, contrast_ratio(b, a));
        prop_assert!((1.0..=21.0).contains(&ab), "{ab}");
        prop_assert_eq!(contrast_ratio(a, a), 1.0);
    }
}

#[test]
fn contrast_extremes_are_exact() {
    assert_eq!(contrast_ratio(Rgba::BLACK, Rgba::WHITE), 21.0);
}

#[test]
fn every_named_colour_parses_in_any_case_to_its_table_value() {
    for &(name, rgb) in NAMED_COLORS {
        let want = Rgba::new(
            f64::from(rgb >> 16),
            f64::from((rgb >> 8) & 0xff),
            f64::from(rgb & 0xff),
            1.0,
        );
        assert_eq!(parse_color(name), Ok(want), "{name}");
        assert_eq!(parse_color(&name.to_uppercase()), Ok(want), "{name}");
    }
}
