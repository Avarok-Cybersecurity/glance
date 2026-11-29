//! Properties of the colour maths, checked with proptest.
use glance_a11y::css::{Rgba, contrast_ratio, parse_color, relative_luminance};
use proptest::prelude::*;

fn channel() -> impl Strategy<Value = f64> {
    (0u8..=255).prop_map(f64::from)
}

fn opaque() -> impl Strategy<Value = Rgba> {
    (channel(), channel(), channel()).prop_map(|(r, g, b)| Rgba::new(r, g, b, 1.0))
}

fn any_rgba() -> impl Strategy<Value = Rgba> {
    (channel(), channel(), channel(), 0u16..=1000)
        .prop_map(|(r, g, b, a)| Rgba::new(r, g, b, f64::from(a) / 1000.0))
}

proptest! {
    #[test]
    fn css_form_round_trips(c in any_rgba()) {
        prop_assert_eq!(parse_color(&c.to_css()).unwrap(), c);
    }

    #[test]
    fn hex_form_round_trips(c in opaque()) {
        prop_assert_eq!(parse_color(&c.to_hex()).unwrap(), c);
    }

    #[test]
    fn contrast_is_symmetric_and_bounded(a in opaque(), b in opaque()) {
        let ab = contrast_ratio(a, b);
        prop_assert_eq!(ab, contrast_ratio(b, a));
        prop_assert!((1.0..=21.0).contains(&ab), "{}", ab);
    }

    #[test]
    fn over_an_opaque_backdrop_is_opaque(fg in any_rgba(), bg in opaque()) {
        prop_assert!(fg.over(bg).is_opaque());
        prop_assert!(fg.over_exact(bg).is_opaque());
    }

    #[test]
    fn luminance_is_monotone_in_each_channel(c in opaque(), which in 0usize..3, up in 1u8..=255) {
        let mut d = c;
        let ch = match which { 0 => &mut d.r, 1 => &mut d.g, _ => &mut d.b };
        *ch = (*ch + f64::from(up)).min(255.0);
        prop_assert!(relative_luminance(d) >= relative_luminance(c));
        if d != c {
            prop_assert!(relative_luminance(d) > relative_luminance(c));
        }
    }

    #[test]
    fn compositing_stays_between_the_inputs(fg in opaque(), bg in opaque(), a in 0u16..=1000) {
        let out = fg.with_opacity(f64::from(a) / 1000.0).over(bg);
        for (o, f, b) in [(out.r, fg.r, bg.r), (out.g, fg.g, bg.g), (out.b, fg.b, bg.b)] {
            prop_assert!(o >= f.min(b) && o <= f.max(b));
        }
    }
}
