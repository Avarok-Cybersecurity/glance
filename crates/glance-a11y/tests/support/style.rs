//! Hand-made computed styles and rects for the replay host: every property the schema lists,
//! at the value an unstyled element computes to, unless overridden.

use glance_a11y::host::Rect;
use glance_a11y::style::{STYLE_PROPERTIES, StyleRow};

pub fn style(pairs: &[(&str, &str)]) -> StyleRow {
    let base = [
        ("display", "block"),
        ("visibility", "visible"),
        ("opacity", "1"),
        ("content-visibility", "visible"),
        ("position", "static"),
        ("overflow-x", "visible"),
        ("overflow-y", "visible"),
        ("clip", "auto"),
        ("clip-path", "none"),
        ("color", "rgb(0, 0, 0)"),
        ("background-color", "rgba(0, 0, 0, 0)"),
        ("background-image", "none"),
        ("font-size", "16px"),
        ("font-weight", "400"),
        ("letter-spacing", "normal"),
        ("word-spacing", "0px"),
        ("line-height", "normal"),
        ("text-decoration-line", "none"),
        ("border-top-width", "0px"),
        ("border-bottom-width", "0px"),
        ("border-top-color", "rgb(0, 0, 0)"),
        ("border-bottom-color", "rgb(0, 0, 0)"),
        ("outline-style", "none"),
        ("outline-width", "0px"),
        ("outline-color", "rgb(0, 0, 0)"),
        ("font-style", "normal"),
        ("font-family", "Arial"),
        ("text-shadow", "none"),
        ("-webkit-text-stroke-width", "0px"),
        ("-webkit-text-stroke-color", "rgb(0, 0, 0)"),
        ("z-index", "auto"),
        ("float", "none"),
        ("pointer-events", "auto"),
        ("content", "normal"),
        ("width", "100px"),
        ("height", "20px"),
    ];
    let values: Vec<&str> = STYLE_PROPERTIES
        .iter()
        .map(|p| {
            pairs
                .iter()
                .chain(base.iter())
                .find(|(k, _)| k == p)
                .map(|(_, v)| *v)
                .unwrap()
        })
        .collect();
    StyleRow::parse(&values).unwrap()
}

pub fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}
