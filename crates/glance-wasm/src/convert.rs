//! Shapes of the values JS host methods return, converted to core types.

use glance_a11y::host::{HostError, InlineDeclaration, Rect, ScrollBox, Viewport};
use glance_a11y::style::StyleRow;

/// Style values arrive joined by U+001F, in STYLE_PROPERTIES order.
pub const STYLE_SEPARATOR: char = '\u{1f}';

pub fn style_row(joined: &str) -> Result<StyleRow, HostError> {
    let values: Vec<&str> = joined.split(STYLE_SEPARATOR).collect();
    StyleRow::parse(&values).map_err(|e| HostError::new("styles", e.to_string()))
}

fn fixed<const N: usize>(method: &'static str, v: &[f64]) -> Result<[f64; N], HostError> {
    v.try_into()
        .map_err(|_| HostError::new(method, format!("expected {N} numbers, got {}", v.len())))
}

pub fn one_rect(method: &'static str, v: &[f64]) -> Result<Rect, HostError> {
    let [x, y, width, height] = fixed::<4>(method, v)?;
    Ok(Rect {
        x,
        y,
        width,
        height,
    })
}

/// Flat `[x, y, w, h, x, y, w, h, …]`.
pub fn rects(method: &'static str, v: &[f64], out: &mut Vec<Rect>) -> Result<(), HostError> {
    if !v.len().is_multiple_of(4) {
        return Err(HostError::new(
            method,
            format!("{} numbers is not a list of rects", v.len()),
        ));
    }
    out.extend(
        v.as_chunks::<4>()
            .0
            .iter()
            .map(|&[x, y, width, height]| Rect {
                x,
                y,
                width,
                height,
            }),
    );
    Ok(())
}

pub fn scroll_box(v: &[f64]) -> Result<ScrollBox, HostError> {
    let [
        client_width,
        client_height,
        scroll_width,
        scroll_height,
        scroll_left,
        scroll_top,
    ] = fixed::<6>("scroll", v)?;
    Ok(ScrollBox {
        client_width,
        client_height,
        scroll_width,
        scroll_height,
        scroll_left,
        scroll_top,
    })
}

pub fn viewport(v: &[f64]) -> Result<Viewport, HostError> {
    let [width, height, scroll_x, scroll_y] = fixed::<4>("viewport", v)?;
    Ok(Viewport {
        width,
        height,
        scroll_x,
        scroll_y,
    })
}

/// `name, value, priority` triples joined by U+001F (empty string: no declarations).
pub fn inline_style(joined: &str, out: &mut Vec<InlineDeclaration>) -> Result<(), HostError> {
    if joined.is_empty() {
        return Ok(());
    }
    let parts: Vec<&str> = joined.split(STYLE_SEPARATOR).collect();
    if !parts.len().is_multiple_of(3) {
        return Err(HostError::new(
            "inlineStyle",
            format!("{} values is not a list of declarations", parts.len()),
        ));
    }
    out.extend(parts.chunks(3).map(|d| InlineDeclaration {
        name: d[0].to_string(),
        value: d[1].to_string(),
        important: d[2] == "important",
    }));
    Ok(())
}
