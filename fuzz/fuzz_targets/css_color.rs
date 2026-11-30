//! Any string: colour parsing never panics, a parsed colour is in range (channels 0-255, alpha
//! 0-1, no NaN), and glance's serialisation of it parses back to the same colour.
#![no_main]

use glance_a11y::css::parse_color;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(s) = core::str::from_utf8(data) else {
        return;
    };
    let Ok(c) = parse_color(s) else {
        return;
    };
    for ch in [c.r, c.g, c.b] {
        assert!((0.0..=255.0).contains(&ch), "{s:?} -> {c:?}");
    }
    assert!((0.0..=1.0).contains(&c.a), "{s:?} -> {c:?}");
    assert_eq!(parse_color(&c.to_css()), Ok(c), "{s:?} -> {}", c.to_css());
});
