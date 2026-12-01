//! Shapes of the values JS host methods return, converted to core types.

use glance_a11y::host::{
    HostError, InlineDeclaration, MediaState, MediaStyleRule, Rect, ScrollBox, StyleSheets,
    Viewport,
};
use glance_a11y::snapshot::NodeId;
use glance_a11y::style::{GroupStyle, StyleGroup};
use serde::Deserialize;

/// Style values arrive joined by U+001F, in the order of their group's properties.
pub const STYLE_SEPARATOR: char = '\u{1f}';

pub fn style_group(group: StyleGroup, joined: &str) -> Result<GroupStyle, HostError> {
    let values: Vec<&str> = joined.split(STYLE_SEPARATOR).collect();
    GroupStyle::parse(group, &values).map_err(|e| HostError::new("styles", e.to_string()))
}

/// `duration`, `paused` (0 or 1) and `currentSrc`, joined by U+001F (`duration` may be `NaN`
/// or `Infinity`).
pub fn media_state(joined: &str) -> Result<MediaState, HostError> {
    let bad = |why: &str| HostError::new("media", why.to_string());
    let mut parts = joined.splitn(3, STYLE_SEPARATOR);
    let duration = parts
        .next()
        .and_then(|d| d.parse::<f64>().ok())
        .ok_or_else(|| bad("duration is not a number"))?;
    let paused = match parts.next() {
        Some("1") => true,
        Some("0") => false,
        _ => return Err(bad("paused is not 0 or 1")),
    };
    let current_src = parts
        .next()
        .ok_or_else(|| bad("no currentSrc"))?
        .to_string();
    Ok(MediaState {
        duration,
        paused,
        current_src,
    })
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SheetsJson {
    readable: u32,
    unreadable: u32,
    media_rules: Vec<(i64, Vec<String>, String, String)>,
}

/// `{readable, unreadable, mediaRules: [[scope, context[], selector, cssText], …]}` as JSON,
/// `scope` -1 for the document.
pub fn style_sheets(json: &str) -> Result<StyleSheets, HostError> {
    let s: SheetsJson =
        serde_json::from_str(json).map_err(|e| HostError::new("styleSheets", e.to_string()))?;
    let media_rules = s
        .media_rules
        .into_iter()
        .map(|(scope, context, selector, style)| {
            let scope = match scope {
                -1 => None,
                r => Some(NodeId(u32::try_from(r).map_err(|_| {
                    HostError::new("styleSheets", format!("bad scope row {r}"))
                })?)),
            };
            Ok(MediaStyleRule {
                scope,
                context,
                selector,
                style,
            })
        })
        .collect::<Result<_, HostError>>()?;
    Ok(StyleSheets {
        readable: s.readable,
        unreadable: s.unreadable,
        media_rules,
    })
}
